//! A fake cloud of one store on 127.0.0.1, for a test of a sync, of a
//! ledger copy's head or of a read of a copy: LiveStore's sync protocol
//! over a WebSocket, as the cloud's object speaks it, which reaches no
//! other network (weir-residents-kit-makes-a-unit-test-the-easy-test). It
//! keeps one log, answers
//! each pull with the events after its cursor and then lists it as live,
//! takes a push whose first event follows its head and sends the pushed
//! events to each live pull, the pusher's own among them, before it answers
//! the push, and answers a push that does not follow its head that it is
//! ahead. It answers each ping.
//!
//! The test directs the order. It names each client by the sync token on
//! its upgrade, and it can have the object leave a client's first live pull
//! off its list, as an object that loses a pull or lists it after a push it
//! never sends it, list a client's next live pull only after the next push
//! that the object takes, whose page that pull never gets, as an object
//! does where a push lands between a live pull's read and its listing,
//! close a client's socket right after the object answers that client's
//! push that it is ahead, close a client's socket right after the object
//! sends it the page of another client's push, hold a client's pulls with
//! no answer until the test lets them go, answer a client's next pull with
//! its first events and the count that remains, and nothing after, answer
//! each pull of a client with no more than a number of its first events
//! and the count that remains, hold each push of a client with no
//! answer until the test lets them go, so its events wait on the client,
//! refuse a number of a
//! client's upgrades with a status, and take an event in place of one of
//! its log, as a log that another history wrote. It records each upgrade,
//! and each pull and each push that it takes, in their order.
//!
//! It also answers plain `GET`s at its origin, as the cloud answers them
//! (a-hosts-snapshot-ask-cuts-its-account-ledger, the cloud's): the head
//! key's address, `/.well-known/<word>/tree-head-key`, with the served line
//! of a test seed's key, or of several, and the snapshot ask, `/sync/snapshot?storeId=<id>`,
//! with a snapshot at its log's size whose checkpoint is a head that the
//! seed signs over its log under `example.dev/Ledger/<store id>`, through
//! the tree's crate. The test can have it serve another seed's key, sign
//! with another seed, sign under another store's origin, sign a head at an
//! older size, answer a snapshot whose event is not its head's size, sign
//! over its log with one event changed, keep no snapshot, take the snapshot
//! ask and never answer it, or answer the key's address with a status and
//! no body. It records each `GET`. Its
//! seeds sign no real head (no-credential-in-the-repository).
//!
//! It takes what a host says of itself as the cloud does: in the header of
//! an upgrade whose name ends in `-host-facts`, and by
//! `POST /sync/hosts?storeId=<id>`, which it answers 204. It records both,
//! by the token of each. It refuses facts that do not read, and those past
//! 2,048 bytes, 400 with the cloud's kind of refusal, and any facts of a
//! client where the test has it do so, in the test's words. It can fail a
//! number of a client's changes with a status. It answers
//! `GET /sync/hosts?storeId=<id>` with the hosts that the test says are
//! connected, none at first, and counts the asks.
//!
//! It writes events of its own, which no client pushed, after its head,
//! and sends each to every live pull, as the cloud's object writes the
//! events of its methods
//! (an-event-a-method-writes-comes-from-no-client-push), and it gives the
//! attachment that syncs a store of an account with it: a `host.toml` that
//! attaches a host to the account at its origin, and a source of the
//! token that it takes.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use futures::{SinkExt, StreamExt};
use livestore_schema::EventInput;
use livestore_sync_cf::transport::{
    ClientMessage, GlobalEvent, PullCursor, PullRequest, PushRequest, RequestId,
};
use percent_encoding::percent_decode_str;
use serde_json::{json, Value};
use time::OffsetDateTime;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tokio_tungstenite::tungstenite::http::StatusCode;
use tokio_tungstenite::tungstenite::Message;
use weir_attach::{
    write_attachment, Attachment, ConnectedHost, ConnectedHostsAnswer, Drive, FactsRefusal,
    HostFacts, Origin, SyncToken, HOST_FACTS_BYTES,
};
use weir_bounded::Halt;
use weir_tree::{chain_of, Document, TreeHash};

use crate::store::OpenStore;
use crate::sync::{Attached, Tokens};

/// The seed of the key that the object serves and signs its heads with,
/// unless the test names another: a fixed test seed that signs no real
/// head (no-credential-in-the-repository).
pub const SEED: [u8; 32] = [7; 32];

/// A seed other than [`SEED`].
pub const OTHER_SEED: [u8; 32] = [9; 32];

/// The domain of each head's origin
/// (weirs-test-code-names-no-tool-either).
pub const DOMAIN: &str = "example.dev";

/// The class of an account's ledger's object.
const LEDGER_CLASS: &str = "Ledger";

/// The client id of each event that the fake cloud writes of its own.
pub const CLIENT: &str = "cloud-client";

/// The session id of each event that the fake cloud writes of its own.
pub const SESSION: &str = "cloud-session";

/// The sync token that the source of [`Cloud::attached`] gives at each
/// ask, which names its client to the fake cloud.
pub const TOKEN: &str = "token-host";

/// The host that the `host.toml` of [`Cloud::attached`] attaches.
pub const HOST: &str = "hst-21fe31dfa154a261626bf854046fd227";

/// The object's backend id, which each pull's answer carries.
const BACKEND_ID: &str = "object-1";

/// The fake cloud, served on 127.0.0.1: its origin and what it holds.
pub struct Cloud {
    /// The fake cloud's origin, `http://127.0.0.1:<port>`.
    pub origin: String,
    state: Arc<Mutex<State>>,
}

/// What the object holds and what the test directs.
#[derive(Default)]
struct State {
    /// The log, in its order.
    events: Vec<GlobalEvent>,
    /// Each live pull that the object lists: its socket and its id.
    live: Vec<(mpsc::UnboundedSender<String>, RequestId)>,
    /// Each socket the object took: the token on its upgrade, and its
    /// sender, which closes it on an empty frame.
    sockets: Vec<(String, mpsc::UnboundedSender<String>)>,
    /// Each pull: the token of its socket and its cursor's number.
    pulls: Vec<(String, Option<i64>)>,
    /// The token of each push that the object answered that it is ahead.
    aheads: Vec<String>,
    /// The tokens whose first live pull the object leaves off its list.
    unlisted: HashSet<String>,
    /// The tokens whose next live pull the object lists only after the
    /// next push it takes.
    late: HashSet<String>,
    /// Each live pull that the object lists after the next push it takes.
    listed_after_push: Vec<(mpsc::UnboundedSender<String>, RequestId)>,
    /// The tokens whose socket the object closes once it answers a push of
    /// theirs that it is ahead.
    dropped: HashSet<String>,
    /// The tokens whose socket the object closes once it sends them the
    /// page of a push.
    closed_after_page: HashSet<String>,
    /// The tokens whose pulls the object holds with no answer.
    held: HashSet<String>,
    /// Each pull that the object holds: its token, its socket, its id and
    /// the pull.
    holding: Vec<(
        String,
        mpsc::UnboundedSender<String>,
        RequestId,
        PullRequest,
    )>,
    /// The tokens whose next pull the object answers with only as many of
    /// its first events as each names, and the count that remains after
    /// them, and then nothing.
    stalled: HashMap<String, usize>,
    /// The tokens each of whose pulls the object answers with no more than
    /// as many of the log's first events as each names, and the count that
    /// remains, and then nothing.
    past: HashMap<String, usize>,
    /// The tokens whose pushes the object holds with no answer.
    unpushed: HashSet<String>,
    /// Each push that the object holds: its token, its socket, its id and
    /// the push.
    pushing: Vec<(
        String,
        mpsc::UnboundedSender<String>,
        RequestId,
        PushRequest,
    )>,
    /// The tokens whose next upgrades the object refuses: how many more,
    /// and the status of each refusal.
    refusing: HashMap<String, (usize, u16)>,
    /// The token of each upgrade, refused or taken.
    upgrades: Vec<String>,
    /// Each pull and each push that the object took, in their order, with
    /// the token of its socket.
    asks: Vec<(String, Asked)>,
    /// What the object answers at its key's address and to a snapshot ask.
    heads: Heads,
    /// Each plain `GET`: its path and query, and its `Authorization`.
    gets: Vec<(String, Option<String>)>,
    /// What each upgrade said of its host, by the token on it: none where it
    /// carried no facts that read.
    carried: Vec<(String, Option<HostFacts>)>,
    /// The facts of each change that read, by its token, whatever its answer.
    changes: Vec<(String, HostFacts)>,
    /// The tokens whose facts the object refuses, and how.
    refusing_facts: HashMap<String, FactsRefusal>,
    /// The tokens whose next changes of facts the object fails: how many
    /// more, and the status of each.
    failing_changes: HashMap<String, (usize, u16)>,
    /// The hosts that the object answers as connected.
    connected: Vec<ConnectedHost>,
    /// The tokens whose next upgrade runs a call of the test's, once the
    /// object has read it and before it answers.
    at_upgrade: HashMap<String, Box<dyn FnOnce() + Send>>,
}

/// A pull or a push that the object took.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asked {
    /// A pull: its cursor's number, and whether it is live.
    Pull {
        /// The number of the event at the pull's cursor, or none for a
        /// pull from the log's start.
        from: Option<i64>,
        /// Whether the pull is live.
        live: bool,
    },
    /// A push: the number of each of its events.
    Push {
        /// The number of each of the push's events, in its order.
        numbers: Vec<i64>,
    },
}

/// What the object answers at its key's address and to a snapshot ask.
struct Heads {
    /// The seeds whose keys the key's address serves, a line each, in
    /// order.
    served: Vec<[u8; 32]>,
    /// The seed that signs each head.
    signer: [u8; 32],
    /// The store whose origin each head names, where it is not the store
    /// asked.
    store: Option<String>,
    /// The size of each head, where it is not the log's.
    size: Option<u64>,
    /// The snapshot's event, where it is not its head's size.
    event: Option<u64>,
    /// The event whose arguments the log that each head is signed over
    /// changes.
    changed: Option<i64>,
    /// Whether the object keeps no snapshot.
    none: bool,
    /// Whether the object never answers a snapshot ask.
    held: bool,
    /// The status with which the key's address answers, with no body,
    /// where it does not serve the key.
    key: Option<u16>,
}

impl Default for Heads {
    fn default() -> Heads {
        Heads {
            served: vec![SEED],
            signer: SEED,
            store: None,
            size: None,
            event: None,
            changed: None,
            none: false,
            held: false,
            key: None,
        }
    }
}

/// The source of an attachment that the fake cloud gives: its one token at
/// each ask, valid for fifteen minutes on the system's clock.
struct Token(String);

impl Tokens for Token {
    fn token<'a>(
        &'a self,
        store_id: &'a str,
        _: Option<SyncToken>,
        _: &'a Halt,
    ) -> std::pin::Pin<
        Box<
            dyn std::future::Future<Output = Result<SyncToken, weir_attach::CallError>> + Send + 'a,
        >,
    > {
        let ends = OffsetDateTime::now_utc() + time::Duration::minutes(15);
        Box::pin(std::future::ready(Ok(SyncToken::new(
            &self.0, store_id, ends,
        ))))
    }
}

/// Writes `events` into `store` as its sync writes what the cloud sends: with
/// no check, since the cloud took each from its writer. A test without a
/// [`Cloud`] stands in for one with it. The events have the store's own
/// client, so they count as the host's own. A test that needs another writer
/// uses [`Cloud::write`]. Gives the words of why where the store is shut or
/// refuses them.
pub fn brought(store: &OpenStore, events: Vec<EventInput>) -> Result<(), String> {
    let open = store
        .store()
        .ok_or_else(|| format!("the store {} is shut", store.id()))?;
    open.commit(events).map_err(|error| error.to_string())
}

/// The token of an upgrade's `authorization: Bearer <token>`, or none.
fn token_of(request: &Request) -> String {
    request
        .headers()
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .unwrap_or_default()
        .to_string()
}

impl Cloud {
    /// Serves on a free port on 127.0.0.1.
    pub async fn serve() -> Cloud {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let state: Arc<Mutex<State>> = Arc::default();
        let served = state.clone();
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                tokio::spawn(serve(served.clone(), stream));
            }
        });
        Cloud { origin, state }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap()
    }

    /// Writes the event `name` with `args` of the fake cloud's own, its
    /// client [`CLIENT`] and its session [`SESSION`], after its head, and
    /// sends it to each live pull, as the cloud's object writes an event
    /// that no client pushes. Gives the event's number.
    pub fn write(&self, name: &str, args: Value) -> i64 {
        let mut state = self.state();
        let head = state.events.last().map_or(0, |event| event.seq_num);
        let event = GlobalEvent {
            name: name.to_string(),
            args,
            seq_num: head + 1,
            parent_seq_num: head,
            client_id: CLIENT.to_string(),
            session_id: SESSION.to_string(),
        };
        state.events.push(event.clone());
        let batch = [event];
        state
            .live
            .retain(|(live, id)| live.send(chunk(id, &batch)).is_ok());
        head + 1
    }

    /// Writes `host.toml` in `folder`, which attaches the host [`HOST`] to
    /// `account` at the fake cloud's origin and serves no drive, and gives
    /// the attachment that opens a store with it: that file, and a source
    /// that gives the token [`TOKEN`] at each ask, which the fake cloud
    /// takes.
    pub fn attached(&self, folder: &Path, account: &str) -> Attached {
        let host_toml = folder.join("host.toml");
        let attachment = Attachment {
            host_id: HOST.to_string(),
            account_id: account.to_string(),
            cloud_origin: Origin::of_address(&self.origin).expect("the fake cloud's origin"),
            drives: Vec::new(),
            tools: Default::default(),
        };
        write_attachment(&host_toml, &attachment).expect("the fake cloud's host.toml");
        Attached {
            host_toml,
            tokens: Arc::new(Token(TOKEN.to_string())),
        }
    }

    /// Writes `host.toml` in `folder`, which attaches `host` at the fake
    /// cloud's origin and lists `stores` as the stores of `drive`, and gives
    /// the attachment that opens each of them with it, on the token `token`,
    /// by which the test names this client.
    pub fn attached_drive(
        &self,
        folder: &Path,
        host: &str,
        drive: &str,
        stores: &[&str],
        token: &str,
    ) -> Attached {
        let host_toml = folder.join("host.toml");
        let attachment = Attachment {
            host_id: host.to_string(),
            account_id: "acct-1".to_string(),
            cloud_origin: Origin::of_address(&self.origin).expect("the fake cloud's origin"),
            drives: vec![Drive {
                id: drive.to_string(),
                name: None,
                stores: stores.iter().map(ToString::to_string).collect(),
            }],
            tools: Default::default(),
        };
        write_attachment(&host_toml, &attachment).expect("the fake cloud's host.toml");
        Attached {
            host_toml,
            tokens: Arc::new(Token(token.to_string())),
        }
    }

    /// Says that `hosts` are connected, in place of those said before.
    pub fn say_connected(&self, hosts: Vec<ConnectedHost>) {
        self.state().connected = hosts;
    }

    /// Refuses the facts of the client of `token`, at a connect and at a
    /// change, with `refusal`, or takes them again where none.
    pub fn refuse_facts_of(&self, token: &str, refusal: Option<FactsRefusal>) {
        let mut state = self.state();
        match refusal {
            Some(refusal) => state.refusing_facts.insert(token.to_string(), refusal),
            None => state.refusing_facts.remove(token),
        };
    }

    /// Fails the next `count` changes of the facts of the client of `token`
    /// with `status` and no body, and takes each after them.
    pub fn fail_changes_of(&self, token: &str, count: usize, status: u16) {
        self.state()
            .failing_changes
            .insert(token.to_string(), (count, status));
    }

    /// Runs `call` at the next upgrade of the client of `token`, once its
    /// headers are read and before it is answered, so that what `call` does
    /// happens while a connect is on its way.
    pub fn at_next_upgrade_of(&self, token: &str, call: impl FnOnce() + Send + 'static) {
        self.state()
            .at_upgrade
            .insert(token.to_string(), Box::new(call));
    }

    /// Closes each open socket of the client of `token`.
    pub fn close_sockets_of(&self, token: &str) {
        for (of, socket) in &self.state().sockets {
            if of == token {
                let _ = socket.send(String::new());
            }
        }
    }

    /// What each upgrade of the client of `token` said of its host, in their
    /// order, refused or taken: none where it carried no facts.
    pub fn facts_carried_by(&self, token: &str) -> Vec<Option<HostFacts>> {
        let state = self.state();
        let theirs = state.carried.iter().filter(|(of, _)| of == token);
        theirs.map(|(_, facts)| facts.clone()).collect()
    }

    /// The facts of each change of the client of `token`, in their order,
    /// whatever the object answered.
    pub fn changes_of(&self, token: &str) -> Vec<HostFacts> {
        let state = self.state();
        let theirs = state.changes.iter().filter(|(of, _)| of == token);
        theirs.map(|(_, facts)| facts.clone()).collect()
    }

    /// How many times the client of `token` asked who is connected.
    pub fn asks_who_is_connected(&self, token: &str) -> usize {
        let bearer = format!("Bearer {token}");
        self.state()
            .gets
            .iter()
            .filter(|(path, by)| {
                path.starts_with("/sync/hosts") && by.as_deref() == Some(bearer.as_str())
            })
            .count()
    }

    /// Leaves the first live pull of the client of `token` off the list.
    pub fn unlist_first_pull_of(&self, token: &str) {
        self.state().unlisted.insert(token.to_string());
    }

    /// Lists the next live pull of the client of `token` only after the
    /// next push that the object takes, and sends that pull none of the
    /// push's page.
    pub fn list_late(&self, token: &str) {
        self.state().late.insert(token.to_string());
    }

    /// Closes the socket of the client of `token` once the object answers
    /// a push of theirs that it is ahead.
    pub fn drop_after_ahead(&self, token: &str) {
        self.state().dropped.insert(token.to_string());
    }

    /// Closes the socket of the client of `token` right after the object
    /// sends it the page of the next push it takes.
    pub fn close_after_page_to(&self, token: &str) {
        self.state().closed_after_page.insert(token.to_string());
    }

    /// Holds each pull of the client of `token` with no answer, until
    /// [`Cloud::let_pulls_go`].
    pub fn hold_pulls_of(&self, token: &str) {
        self.state().held.insert(token.to_string());
    }

    /// Answers each pull of the client of `token` that the object holds,
    /// and each later one, as it answers any pull.
    pub fn let_pulls_go(&self, token: &str) {
        let mut state = self.state();
        state.held.remove(token);
        let (theirs, others) = std::mem::take(&mut state.holding)
            .into_iter()
            .partition(|(of, ..)| of == token);
        state.holding = others;
        for (_, out, id, pull) in theirs {
            answer(&mut state, token, &out, id, pull);
        }
    }

    /// Answers the next pull of the client of `token` with its first
    /// `count` events and the count of the events that remain after them,
    /// and sends that pull nothing more.
    pub fn stall_after(&self, token: &str, count: usize) {
        self.state().stalled.insert(token.to_string(), count);
    }

    /// Answers each pull of the client of `token` with no more than the
    /// first `count` events of the log, and the count that remains, and
    /// sends that pull nothing more.
    pub fn hold_past(&self, token: &str, count: usize) {
        self.state().past.insert(token.to_string(), count);
    }

    /// Holds each push of the client of `token` with no answer, and takes
    /// none of its events, so they wait on the client, until
    /// [`Cloud::let_pushes_go`].
    pub fn hold_pushes_of(&self, token: &str) {
        self.state().unpushed.insert(token.to_string());
    }

    /// Answers each push of the client of `token` that the object holds, in
    /// their order, and each later one, as it answers any push. A push
    /// whose events the client numbered again since then no longer follows
    /// the object's head, so the object answers that it is ahead.
    pub fn let_pushes_go(&self, token: &str) {
        let mut state = self.state();
        state.unpushed.remove(token);
        let (theirs, others) = std::mem::take(&mut state.pushing)
            .into_iter()
            .partition(|(of, ..)| of == token);
        state.pushing = others;
        for (_, out, id, push) in theirs {
            taken(&mut state, token, &out, &id, push);
        }
    }

    /// Refuses the next `count` upgrades of the client of `token` with
    /// `status`, and takes each after them.
    pub fn refuse_upgrades_of(&self, token: &str, count: usize, status: u16) {
        self.state()
            .refusing
            .insert(token.to_string(), (count, status));
    }

    /// Takes the arguments `args` in place of those of its event `number`,
    /// as a log that another history wrote, so each later pull and each
    /// head over the log has it.
    pub fn take_in_place(&self, number: i64, args: Value) {
        let mut state = self.state();
        let event = state
            .events
            .iter_mut()
            .find(|event| event.seq_num == number)
            .expect("the log holds the event");
        event.args = args;
    }

    /// How many upgrades of the client of `token` the object had, refused
    /// or taken.
    pub fn upgrades_of(&self, token: &str) -> usize {
        self.state()
            .upgrades
            .iter()
            .filter(|of| *of == token)
            .count()
    }

    /// Each pull and each push of the client of `token` that the object
    /// took, in their order.
    pub fn asks_of(&self, token: &str) -> Vec<Asked> {
        self.state()
            .asks
            .iter()
            .filter(|(of, _)| of == token)
            .map(|(_, asked)| asked.clone())
            .collect()
    }

    /// The numbers of the events of each push of the client of `token` that
    /// the object took, whether it answered it or not.
    pub fn pushes_of(&self, token: &str) -> Vec<Vec<i64>> {
        self.asks_of(token)
            .into_iter()
            .filter_map(|asked| match asked {
                Asked::Push { numbers } => Some(numbers),
                Asked::Pull { .. } => None,
            })
            .collect()
    }

    /// Serves the key of `seed` at the key's address.
    pub fn serve_key_of(&self, seed: [u8; 32]) {
        self.serve_keys_of(&[seed]);
    }

    /// Serves the key of each of `seeds` at the key's address, a line each,
    /// the current one first.
    pub fn serve_keys_of(&self, seeds: &[[u8; 32]]) {
        self.state().heads.served = seeds.to_vec();
    }

    /// Signs each head with `seed`.
    pub fn sign_with(&self, seed: [u8; 32]) {
        self.state().heads.signer = seed;
    }

    /// Signs each head under the origin of the store `store`, or of the
    /// store asked where none.
    pub fn sign_as_store(&self, store: Option<&str>) {
        self.state().heads.store = store.map(str::to_string);
    }

    /// Signs each head at `size`, or at the log's size where none.
    pub fn head_at(&self, size: Option<u64>) {
        self.state().heads.size = size;
    }

    /// Answers each snapshot at the event `event`, or at its head's size
    /// where none.
    pub fn snapshot_at(&self, event: Option<u64>) {
        self.state().heads.event = event;
    }

    /// Signs each head over the log with the arguments of its event
    /// `number` changed, or over the log as it holds it where none.
    pub fn change_event(&self, number: Option<i64>) {
        self.state().heads.changed = number;
    }

    /// Keeps no snapshot of the store.
    pub fn keep_no_snapshot(&self) {
        self.state().heads.none = true;
    }

    /// Takes each snapshot ask, which it records, and never answers it.
    pub fn hold_snapshot_ask(&self) {
        self.state().heads.held = true;
    }

    /// Answers the key's address with `status` and no body, or with the
    /// key where none.
    pub fn answer_key(&self, status: Option<u16>) {
        self.state().heads.key = status;
    }

    /// Each plain `GET` the object took: its path and query, and its
    /// `Authorization`.
    pub fn gets(&self) -> Vec<(String, Option<String>)> {
        self.state().gets.clone()
    }

    /// The root of the tree over the first `size` events of the log, with
    /// the event that the object's heads change changed.
    pub fn root_at(&self, size: u64) -> TreeHash {
        let state = self.state();
        signed_log(&state)
            .get(&size)
            .copied()
            .expect("the log gives the size")
    }

    /// The log: each event's number, its parent's, and its note's id.
    pub fn log(&self) -> Vec<(i64, i64, String)> {
        self.state()
            .events
            .iter()
            .map(|event| {
                let id = event.args["id"].as_str().unwrap_or_default().to_string();
                (event.seq_num, event.parent_seq_num, id)
            })
            .collect()
    }

    /// Each pull of the client of `token`, by its cursor's number.
    pub fn pulls_of(&self, token: &str) -> Vec<Option<i64>> {
        self.state()
            .pulls
            .iter()
            .filter(|(of, _)| of == token)
            .map(|(_, cursor)| *cursor)
            .collect()
    }

    /// How many sockets of the client of `token` the object took.
    pub fn sockets_of(&self, token: &str) -> usize {
        self.state()
            .sockets
            .iter()
            .filter(|(of, _)| of == token)
            .count()
    }

    /// How many pushes of the client of `token` the object answered that
    /// it is ahead.
    pub fn aheads_of(&self, token: &str) -> usize {
        self.state().aheads.iter().filter(|of| *of == token).count()
    }
}

/// The served line of the key of `seed`: the base64 of the byte 1 and the
/// key's 32 bytes.
fn served_line(seed: [u8; 32]) -> String {
    let signing = ed25519_dalek::SigningKey::from_bytes(&seed);
    STANDARD.encode([&[1u8][..], signing.verifying_key().as_bytes()].concat())
}

/// `text` signed as a C2SP signed note by `seed` under `origin`.
pub fn signed(text: &str, seed: [u8; 32], origin: &str) -> String {
    let signing = ed25519_dalek::SigningKey::from_bytes(&seed);
    let public = [&[1u8][..], signing.verifying_key().as_bytes()].concat();
    let private = [&[1u8][..], &seed[..]].concat();
    let skey = format!(
        "PRIVATE+KEY+{origin}+{:08x}+{}",
        signed_note::key_id(origin, &public),
        STANDARD.encode(private)
    );
    let signer = signed_note::StandardSigner::new(&skey).expect("a signer");
    let mut note = signed_note::Note::new(text.as_bytes(), &[]).expect("a note");
    note.add_sigs(&[&signer]).expect("a signature");
    String::from_utf8(note.to_bytes()).expect("a note's text")
}

/// The head at `size` with `root` under `origin`, signed by `seed`, as the
/// cloud's object writes one.
pub fn head_note(origin: &str, size: u64, root: TreeHash, seed: [u8; 32]) -> String {
    let root = STANDARD.encode(root.0);
    signed(&format!("{origin}\n{size}\n{root}\n"), seed, origin)
}

/// The root of the tree over the log's first events at each size, through
/// the tree's crate, with the event that the heads change changed.
fn signed_log(state: &State) -> BTreeMap<u64, TreeHash> {
    let events = state
        .events
        .iter()
        .map(|event| weir_tree::Event {
            number: u64::try_from(event.seq_num).expect("a number from 1"),
            parent: u64::try_from(event.parent_seq_num).expect("a number from 0"),
            name: event.name.clone(),
            args: if state.heads.changed == Some(event.seq_num) {
                json!({"changed": true})
            } else {
                event.args.clone()
            },
            client: event.client_id.clone(),
            session: event.session_id.clone(),
        })
        .collect();
    let document = Document {
        store: String::new(),
        class: String::new(),
        events,
        heads: Vec::new(),
        before: Vec::new(),
        consistency: Vec::new(),
        included: Vec::new(),
    };
    chain_of(&document).roots
}

/// The first line of the request on `stream`, peeked and left in it, or
/// none where it holds no line in its first KiB.
async fn first_line(stream: &TcpStream) -> Option<String> {
    let mut bytes = [0u8; 1024];
    for _ in 0..1000 {
        let read = stream.peek(&mut bytes).await.ok()?;
        if read == 0 {
            return None;
        }
        if let Some(end) = bytes[..read].windows(2).position(|pair| pair == b"\r\n") {
            return Some(String::from_utf8_lossy(&bytes[..end]).into_owned());
        }
        if read == bytes.len() {
            return None;
        }
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    None
}

/// The facts in `json`, or how the cloud refuses them.
fn facts_of(json: &str) -> Result<HostFacts, FactsRefusal> {
    let refusal = |refused: &str, words: String| FactsRefusal {
        refused: refused.to_string(),
        words,
    };
    if json.len() > HOST_FACTS_BYTES {
        let words = format!(
            "a host's facts are at most {HOST_FACTS_BYTES} bytes of JSON, and these are {}",
            json.len()
        );
        return Err(refusal("size", words));
    }
    serde_json::from_str(json).map_err(|error| refusal("facts", error.to_string()))
}

/// The refusal of what an upgrade of the client of `token` says of its host,
/// which the object records, or none where it says nothing or is taken.
fn refused_facts(state: &mut State, token: &str, request: &Request) -> Option<FactsRefusal> {
    let header = request
        .headers()
        .iter()
        .find(|(name, _)| name.as_str().ends_with("-host-facts"));
    let read = header.map(|(_, value)| {
        let json = percent_decode_str(value.to_str().unwrap_or_default()).decode_utf8_lossy();
        facts_of(&json)
    });
    let facts = read.as_ref().and_then(|read| read.as_ref().ok()).cloned();
    state.carried.push((token.to_string(), facts));
    match read? {
        Ok(_) => state.refusing_facts.get(token).cloned(),
        Err(refusal) => Some(refusal),
    }
}

/// The status and the body of the object's answer to a change of the facts
/// of the client of `token` to those in `body`, which it records.
fn change_answered(state: &mut State, token: &str, body: &str) -> (u16, String) {
    let read = facts_of(body);
    if let Ok(facts) = &read {
        state.changes.push((token.to_string(), facts.clone()));
    }
    if let Some((left, status)) = state.failing_changes.get_mut(token) {
        if *left > 0 {
            *left -= 1;
            return (*status, String::new());
        }
    }
    let refusal = match read {
        Ok(_) => state.refusing_facts.get(token).cloned(),
        Err(refusal) => Some(refusal),
    };
    match refusal {
        Some(refusal) => (400, json!(refusal).to_string()),
        None => (204, String::new()),
    }
}

/// Answers one plain call on `stream`: a `GET` at the key's address, of a
/// snapshot or of the connected hosts, which it records, or a change of a
/// host's facts. A snapshot ask that the test has the
/// object hold waits here until its client leaves.
async fn answer_plain(state: &Mutex<State>, stream: TcpStream) {
    let (read, mut write) = stream.into_split();
    let mut lines = BufReader::new(read).lines();
    let Ok(Some(line)) = lines.next_line().await else {
        return;
    };
    let mut words = line.split_whitespace().map(str::to_string);
    let posts = words.next().as_deref() == Some("POST");
    let path = words.next().unwrap_or_default();
    let mut authorization = None;
    let mut length = 0;
    while let Ok(Some(header)) = lines.next_line().await {
        if header.is_empty() {
            break;
        }
        if let Some((name, value)) = header.split_once(':') {
            if name.trim().eq_ignore_ascii_case("authorization") {
                authorization = Some(value.trim().to_string());
            }
            if name.trim().eq_ignore_ascii_case("content-length") {
                length = value.trim().parse().unwrap_or(0);
            }
        }
    }
    let mut body = vec![0; length];
    if lines.get_mut().read_exact(&mut body).await.is_err() {
        return;
    }
    let answer = if posts {
        let token = authorization.as_deref().unwrap_or_default();
        let token = token.strip_prefix("Bearer ").unwrap_or_default();
        let body = String::from_utf8_lossy(&body);
        let (status, body) = change_answered(&mut state.lock().unwrap(), token, &body);
        Some((status, "application/json", body))
    } else {
        let mut state = state.lock().unwrap();
        state.gets.push((path.clone(), authorization));
        let held = state.heads.held && path.starts_with("/sync/snapshot");
        (!held).then(|| answered(&state, &path))
    };
    let Some((status, kind, body)) = answer else {
        while let Ok(Some(_)) = lines.next_line().await {}
        return;
    };
    let head = format!(
        "HTTP/1.1 {status} Answer\r\ncontent-type: {kind}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        body.len()
    );
    let _ = write.write_all(head.as_bytes()).await;
    let _ = write.write_all(body.as_bytes()).await;
    let _ = write.shutdown().await;
}

/// The status, the type and the body of the object's answer to a `GET` of
/// `path`.
fn answered(state: &State, path: &str) -> (u16, &'static str, String) {
    let none = |status| (status, "text/plain", String::new());
    if path.starts_with("/.well-known/") {
        return match state.heads.key {
            Some(status) => none(status),
            None => (
                200,
                "text/plain",
                state
                    .heads
                    .served
                    .iter()
                    .map(|seed| format!("{}\n", served_line(*seed)))
                    .collect(),
            ),
        };
    }
    if let Some(store) = path.strip_prefix("/sync/hosts?storeId=") {
        let answer = ConnectedHostsAnswer {
            store: store.to_string(),
            hosts: state.connected.clone(),
        };
        return (200, "application/json", json!(answer).to_string());
    }
    let Some(store) = path.strip_prefix("/sync/snapshot?storeId=") else {
        return none(404);
    };
    if state.heads.none {
        let answer = json!({"store": store, "snapshot": null});
        return (200, "application/json", answer.to_string());
    }
    let roots = signed_log(state);
    let size = state.heads.size.unwrap_or(state.events.len() as u64);
    let root = roots.get(&size).copied().expect("the log gives the size");
    let named = state.heads.store.as_deref().unwrap_or(store);
    let origin = format!("{DOMAIN}/{LEDGER_CLASS}/{named}");
    let checkpoint = head_note(&origin, size, root, state.heads.signer);
    let answer = json!({
        "store": store,
        "snapshot": {
            "event": state.heads.event.unwrap_or(size),
            "checkpoint": checkpoint,
            "sha256": "e59112e7e7f0085c60ee4c71e1769975424f828d9a29b0c1d7ee0a535f8580cf",
            "size": 4096,
            "tables": null
        }
    });
    (200, "application/json", answer.to_string())
}

/// Serves one connection: a plain call at the key's address, of a snapshot
/// or of the connected hosts, or a socket, whose upgrade it takes, keeping its token, and
/// each of whose frames it answers.
async fn serve(state: Arc<Mutex<State>>, stream: TcpStream) {
    let line = first_line(&stream).await.unwrap_or_default();
    let path = line.split_whitespace().nth(1).unwrap_or_default();
    let plain = ["/.well-known/", "/sync/snapshot", "/sync/hosts"];
    if plain.iter().any(|start| path.starts_with(start)) {
        answer_plain(&state, stream).await;
        return;
    }
    let token: Arc<Mutex<String>> = Arc::default();
    let kept = token.clone();
    let directed = state.clone();
    // tungstenite defines the callback's type, and its error is a whole
    // HTTP response, hence the large error type.
    #[allow(clippy::result_large_err)]
    let upgrade = move |request: &Request, response: Response| -> Result<Response, ErrorResponse> {
        let token = token_of(request);
        *kept.lock().unwrap() = token.clone();
        let mut state = directed.lock().unwrap();
        state.upgrades.push(token.clone());
        let refusal = refused_facts(&mut state, &token, request);
        if let Some(call) = state.at_upgrade.remove(&token) {
            drop(state);
            call();
            state = directed.lock().unwrap();
        }
        if let Some(refusal) = refusal {
            let mut answer = ErrorResponse::new(Some(json!(refusal).to_string()));
            *answer.status_mut() = StatusCode::BAD_REQUEST;
            return Err(answer);
        }
        if let Some((left, status)) = state.refusing.get_mut(&token) {
            if *left > 0 {
                *left -= 1;
                let mut refusal =
                    ErrorResponse::new(Some("the object refuses the upgrade".to_string()));
                *refusal.status_mut() = StatusCode::from_u16(*status).unwrap();
                return Err(refusal);
            }
        }
        Ok(response)
    };
    let Ok(socket) = tokio_tungstenite::accept_hdr_async(stream, upgrade).await else {
        return;
    };
    let token = token.lock().unwrap().clone();
    let (mut sink, mut source) = socket.split();
    let (out, mut frames) = mpsc::unbounded_channel::<String>();
    state
        .lock()
        .unwrap()
        .sockets
        .push((token.clone(), out.clone()));
    tokio::spawn(async move {
        while let Some(frame) = frames.recv().await {
            if frame.is_empty() || sink.send(Message::text(frame)).await.is_err() {
                break;
            }
        }
        let _ = sink.close().await;
    });
    while let Some(Ok(message)) = source.next().await {
        let Message::Text(text) = message else {
            continue;
        };
        if text.as_str() == r#"{"_tag":"Ping"}"# {
            let _ = out.send(r#"{"_tag":"Pong"}"#.to_string());
            continue;
        }
        let Ok(ClientMessage::Request(request)) = serde_json::from_str(text.as_str()) else {
            continue;
        };
        let mut state = state.lock().unwrap();
        match request.tag.as_str() {
            "SyncWsRpc.Pull" => {
                let pull: PullRequest = serde_json::from_value(request.payload).unwrap();
                pulled(&mut state, &token, &out, request.id, pull);
            }
            "SyncWsRpc.Push" => {
                let push: PushRequest = serde_json::from_value(request.payload).unwrap();
                pushed(&mut state, &token, &out, request.id, push);
            }
            _ => {}
        }
    }
}

/// Takes a pull of the client of `token`: holds it where the test has the
/// object hold this client's pulls, and otherwise answers it.
fn pulled(
    state: &mut State,
    token: &str,
    out: &mpsc::UnboundedSender<String>,
    id: RequestId,
    pull: PullRequest,
) {
    let cursor: Option<PullCursor> = pull.cursor.clone().into();
    let from = cursor.as_ref().map(|cursor| cursor.event_sequence_number);
    state.pulls.push((token.to_string(), from));
    state.asks.push((
        token.to_string(),
        Asked::Pull {
            from,
            live: pull.live,
        },
    ));
    if state.held.contains(token) {
        state
            .holding
            .push((token.to_string(), out.clone(), id, pull));
        return;
    }
    answer(state, token, out, id, pull);
}

/// Answers a pull of the client of `token` with the events after its
/// cursor, in one page, and then lists it as live, but where the test has
/// the object leave this client's first live pull off its list, list its
/// next one only after the next push, or stall it after its first events.
fn answer(
    state: &mut State,
    token: &str,
    out: &mpsc::UnboundedSender<String>,
    id: RequestId,
    pull: PullRequest,
) {
    let cursor: Option<PullCursor> = pull.cursor.into();
    let from = cursor.as_ref().map(|cursor| cursor.event_sequence_number);
    let after: Vec<GlobalEvent> = state
        .events
        .iter()
        .filter(|event| event.seq_num > from.unwrap_or(0))
        .cloned()
        .collect();
    let past = state.past.get(token).map(|past| {
        let from = usize::try_from(from.unwrap_or(0)).unwrap_or_default();
        past.saturating_sub(from)
    });
    if let Some(count) = state.stalled.remove(token).or(past) {
        let (first, rest) = after.split_at(count.min(after.len()));
        let info = json!({"_tag": "MoreKnown", "remaining": rest.len()});
        let _ = out.send(page(&id, first, &info));
        return;
    }
    let _ = out.send(chunk(&id, &after));
    if !pull.live || state.unlisted.remove(token) {
        return;
    }
    if state.late.remove(token) {
        state.listed_after_push.push((out.clone(), id));
    } else {
        state.live.push((out.clone(), id));
    }
}

/// Takes a push of the client of `token`: holds it where the test has the
/// object hold this client's pushes, and otherwise answers it.
fn pushed(
    state: &mut State,
    token: &str,
    out: &mpsc::UnboundedSender<String>,
    id: RequestId,
    push: PushRequest,
) {
    let numbers = push.batch.iter().map(|event| event.seq_num).collect();
    state
        .asks
        .push((token.to_string(), Asked::Push { numbers }));
    if state.unpushed.contains(token) {
        state
            .pushing
            .push((token.to_string(), out.clone(), id, push));
        return;
    }
    taken(state, token, out, &id, push);
}

/// Takes a push whose first event follows the head, sends its events to
/// each live pull, then lists each pull that waited on a push, closes each
/// socket that the test has it close after a
/// page, and then answers the push; otherwise answers that the object is
/// ahead, and closes the socket where the test has it do so.
fn taken(
    state: &mut State,
    token: &str,
    out: &mpsc::UnboundedSender<String>,
    id: &RequestId,
    push: PushRequest,
) {
    let head = state.events.last().map_or(0, |event| event.seq_num);
    let parent = push
        .batch
        .first()
        .map_or(head, |event| event.parent_seq_num);
    if parent != head {
        state.aheads.push(token.to_string());
        let error = json!({
            "_tag": "ServerAheadError",
            "minimumExpectedNum": head,
            "providedNum": parent,
        });
        let _ = out.send(failure(id, &error));
        if state.dropped.remove(token) {
            let _ = out.send(String::new());
        }
        return;
    }
    state.events.extend(push.batch.iter().cloned());
    let page = |id: &RequestId| chunk(id, &push.batch);
    state.live.retain(|(live, id)| live.send(page(id)).is_ok());
    let listed = std::mem::take(&mut state.listed_after_push);
    state.live.extend(listed);
    let closing: Vec<String> = state.closed_after_page.drain().collect();
    for (of, socket) in &state.sockets {
        if closing.contains(of) {
            let _ = socket.send(String::new());
        }
    }
    let _ = out.send(
        json!({"_tag": "Exit", "requestId": id, "exit": {"_tag": "Success", "value": {}}})
            .to_string(),
    );
}

/// The page of a pull that carries `events`, the last page there is.
fn chunk(id: &RequestId, events: &[GlobalEvent]) -> String {
    page(id, events, &json!({"_tag": "NoMore"}))
}

/// The page of a pull that carries `events`, with `info`, which says how
/// many remain.
fn page(id: &RequestId, events: &[GlobalEvent], info: &Value) -> String {
    let batch: Vec<Value> = events
        .iter()
        .map(|event| json!({"eventEncoded": event, "metadata": {"_tag": "None"}}))
        .collect();
    let page = json!({"batch": batch, "pageInfo": info, "backendId": BACKEND_ID});
    json!({"_tag": "Chunk", "requestId": id, "values": [page]}).to_string()
}

/// The answer that fails the request `id` with `error`.
fn failure(id: &RequestId, error: &Value) -> String {
    json!({
        "_tag": "Exit",
        "requestId": id,
        "exit": {"_tag": "Failure", "cause": [{"_tag": "Fail", "error": error}]},
    })
    .to_string()
}
