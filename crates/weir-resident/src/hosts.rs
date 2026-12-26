//! What a host says of itself on the connection of a store's sync, who else
//! is connected to the store, and which connection stands
//! (an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff,
//! no-record-of-weirs-holds-a-secret).
//!
//! A tool gives its host's facts when it opens a store that syncs through
//! `host.toml` ([`Opening::facts`](crate::store::Opening::facts)) and
//! changes them at any time
//! ([`OpenStore::change_facts`](crate::store::OpenStore::change_facts)).
//! Each connect carries them as they stand when its upgrade is written. The
//! module keeps which facts the cloud holds of the host: those that the last
//! upgrade carried, or those of a call that went through since. Where the
//! tool's are others while a connection stands, one call at a time gives the
//! cloud the newest. After a call whose end is not known, or one that a new
//! connect overtook, the cloud may hold either, so the newest go again.
//!
//! The cloud checks the facts at a connect and at a call alike, and refuses
//! them 400 with its words. The socket's client drops the body of the
//! connect's answer, so a refused connect asks for the words by the call,
//! with the same facts. A refusal is kept in the store's sync health, and
//! the same facts go again only after a wait that grows up to
//! [`REFUSED_AT_MOST`]. Facts that change go at once, and where the cloud
//! refuses them too, the wait goes on growing.
//!
//! A store that is opened with no facts has none of this: its connects carry
//! no header, and it makes no call. Nothing here is an event, a row or a
//! file: a host's facts live as long as its connection.

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::Duration;

use futures::future::BoxFuture;
use futures::{FutureExt, StreamExt};
use livestore_core::GlobalEvent;
use livestore_sync::{
    constructor, BackendMetadata, Backoff, ConnectError, IsOfflineError, PingError, PullCursor,
    PullError, PullOptions, PullStream, PushError, Random, StdRandom, Supports, SyncBackend,
    SyncBackendConstructor,
};
use tokio::sync::{watch, Notify};
use tokio::time::{sleep, sleep_until, Instant};
use weir_attach::{
    change_host_facts, connected_hosts, CallLabels, ConnectedHost, FactsRefusal, Failure,
    HostFacts, Origin,
};
use weir_bounded::{grouped, Halt, Stopped};

use crate::closed::Closed;
use crate::health::Memory;
use crate::sync::{token_of, Hold, TokenSource};

/// The longest that the same facts wait after the cloud refused them.
pub const REFUSED_AT_MOST: Duration = Duration::from_secs(10 * 60);

/// How LiveStore's socket client says that a server answered an upgrade 400,
/// the status of each refusal of a host's facts.
const REFUSED_UPGRADE: &str = "Upgrade: HTTP error: 400";

/// What a tool says of its host when it opens a store.
#[derive(Debug, Clone)]
pub struct OpeningFacts {
    /// The labels of the host's calls, whose first word begins the name of
    /// the header that carries the facts.
    pub labels: CallLabels,
    /// What the host says of itself. A later change takes their place.
    pub facts: HostFacts,
}

/// The connection of a store's sync that stands now. Two connections of one
/// opening never have the same number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Connection {
    /// The connection's number, from 1 at the store's opening.
    pub number: u64,
    /// Since when it stands without a break, on a clock that never jumps.
    pub since: Instant,
}

/// The hosts connected to a store, as the cloud listed them.
#[derive(Debug, Clone, PartialEq)]
pub struct ConnectedHosts {
    /// When weir asked, on a clock that never jumps: the moment before the
    /// call went, so the list is never older than it says.
    pub asked: Instant,
    /// Each host connected, once, ordered by its name, this one among them.
    pub hosts: Vec<ConnectedHost>,
}

/// Why an open store gave no list of the hosts connected to it. Each variant
/// names the store, and none holds a part of a token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostsError {
    /// The store has no backend, so no cloud knows who is connected, and
    /// nothing was asked.
    NoBackend {
        /// The store's id.
        store: String,
    },
    /// No sync token of the store could be had, so nothing was asked.
    Token {
        /// The store's id.
        store: String,
        /// The failure's words, as the store's health gives them.
        why: String,
    },
    /// The ask failed. A later ask may pass.
    Failed {
        /// The store's id.
        store: String,
        /// The call's own words.
        why: String,
    },
    /// The ask was still going at the tool's bound, and was stopped.
    AtLimit {
        /// The store's id.
        store: String,
        /// The tool's bound.
        limit: Duration,
    },
    /// The store is shut, or shut while the ask waited.
    Shut {
        /// The store's id.
        store: String,
    },
    /// LiveStore shut the store by itself, before the ask or while it waited.
    Closed(Closed),
}

impl fmt::Display for HostsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HostsError::NoBackend { store } => write!(
                f,
                "the store {store} has no backend, so no cloud knows who is connected to it, and nothing was asked"
            ),
            HostsError::Token { store, why } | HostsError::Failed { store, why } => {
                write!(f, "the store {store} cannot say who is connected to it: {why}")
            }
            HostsError::AtLimit { store, limit } => write!(
                f,
                "the ask who is connected to the store {store} was still going after {}, and was stopped",
                weir_bounded::span(*limit)
            ),
            HostsError::Shut { store } => write!(
                f,
                "the store {store} is shut, so it does not say who is connected to it"
            ),
            HostsError::Closed(closed) => closed.fmt(f),
        }
    }
}

impl std::error::Error for HostsError {}

/// The hosts connected to the store `store_id`, asked of the cloud at
/// `origin` on the store's sync token by the rule of [`token_of`]. The ask
/// ends at `within`, and at once at `halt`, the store's.
pub(crate) async fn ask(
    store_id: &str,
    origin: &Origin,
    source: &TokenSource,
    memory: &Memory,
    halt: &Halt,
    within: Duration,
) -> Result<ConnectedHosts, HostsError> {
    let store = store_id.to_string();
    let asks = async {
        let token = token_of(store_id, source, memory, halt)
            .await
            .map_err(|why| HostsError::Token {
                store: store.clone(),
                why,
            })?;
        let asked = Instant::now();
        let answer = connected_hosts(origin, &token, halt)
            .await
            .map_err(|error| HostsError::Failed {
                store: store.clone(),
                why: error.to_string(),
            })?;
        Ok(ConnectedHosts {
            asked,
            hosts: answer.hosts,
        })
    };
    match grouped(asks, sleep(within), halt).await {
        // The halt ends the calls too, whose failure can come first.
        Ok(Err(_)) if halt.halted() => Err(HostsError::Shut { store }),
        Ok(ended) => ended,
        Err(Stopped::AtLimit) => Err(HostsError::AtLimit {
            store,
            limit: within,
        }),
        Err(Stopped::Halted) => Err(HostsError::Shut { store }),
    }
}

/// Gives `stands` the connection that stands, as `connected` tells of the
/// sync's socket, until `halt`. LiveStore's client tells of each opening and
/// each close, so a change that leaves the socket open is a break that ended
/// before it was seen, and another connection stands.
pub(crate) async fn follow(
    mut connected: watch::Receiver<bool>,
    stands: watch::Sender<Option<Connection>>,
    halt: Halt,
) {
    let mut number = 0;
    loop {
        if *connected.borrow_and_update() {
            number += 1;
            stands.send_replace(Some(Connection {
                number,
                since: Instant::now(),
            }));
        } else {
            stands.send_if_modified(|stands| stands.take().is_some());
        }
        let told = tokio::select! {
            () = halt.wait() => false,
            told = connected.changed() => told.is_ok(),
        };
        if !told {
            stands.send_if_modified(|stands| stands.take().is_some());
            return;
        }
    }
}

/// Whether `one` and `other` are the same facts to the cloud, which reads
/// their JSON.
fn same(one: &HostFacts, other: &HostFacts) -> bool {
    one.json() == other.json()
}

/// How long the same facts wait after the cloud refused them `tries` times
/// in a row: from a second, twice as long each time, to [`REFUSED_AT_MOST`],
/// less a jitter of a fifth at most.
pub(crate) fn refused_wait(tries: u32) -> Duration {
    let backoff = Backoff {
        base: Duration::from_secs(1),
        max: REFUSED_AT_MOST,
    };
    backoff
        .delay(tries)
        .mul_f64(StdRandom.next_between(0.8, 1.0))
}

/// What a store's sync tells the cloud of its host.
pub(crate) struct Telling {
    store: String,
    origin: Origin,
    labels: CallLabels,
    source: Arc<TokenSource>,
    memory: Arc<Memory>,
    halt: Halt,
    /// The hold on the store's sync, under which no change of facts connects.
    hold: watch::Receiver<Hold>,
    /// The facts as the tool last gave them.
    now: watch::Sender<HostFacts>,
    cloud: Mutex<CloudSide>,
    /// Held by the one call that is out.
    call: tokio::sync::Mutex<()>,
    /// Wakes [`tell_changes`] to connect at once, after a change of facts that
    /// the cloud had refused.
    connect: Notify,
}

/// What the cloud holds of the host, as far as weir knows it, and the rules
/// of what goes to it and when. Each rule is a function of this state and
/// the values it is given.
#[derive(Default)]
pub(crate) struct CloudSide {
    /// The facts that the cloud holds for the connection that stands, or
    /// none where weir can not tell.
    holds: Option<HostFacts>,
    /// How many upgrades carried facts.
    upgrades: u64,
    refused: Option<Refused>,
}

/// Facts that the cloud refused.
struct Refused {
    facts: HostFacts,
    /// How many times in a row it refused facts, these or others before.
    tries: u32,
    /// When they go again.
    until: Instant,
}

impl CloudSide {
    /// An upgrade carries `facts`.
    fn carried(&mut self, facts: HostFacts) {
        self.upgrades += 1;
        self.holds = Some(facts);
    }

    /// The tool's facts changed from `before` to `facts`. Answers whether the
    /// cloud had refused `before`, so that a connect with `facts` goes at
    /// once. Facts that the cloud holds end the row of its refusals.
    fn changed(&mut self, before: &HostFacts, facts: &HostFacts) -> bool {
        let refused = self.waits(before).is_some() && self.waits(facts).is_none();
        if refused && self.holds.as_ref().is_some_and(|holds| same(holds, facts)) {
            self.refused = None;
        }
        refused
    }

    /// Until when `facts` wait before they go again, where the cloud refused
    /// them.
    pub(crate) fn waits(&self, facts: &HostFacts) -> Option<Instant> {
        let refused = self.refused.as_ref();
        refused
            .filter(|refused| same(&refused.facts, facts))
            .map(|refused| refused.until)
    }

    /// When `facts` go by the call, while a connection stands: never where
    /// the cloud holds them, and otherwise at `next`, but not before their
    /// wait has ended where it refused them.
    pub(crate) fn due(&self, facts: &HostFacts, next: Instant) -> Option<Instant> {
        if self.holds.as_ref().is_some_and(|holds| same(holds, facts)) {
            return None;
        }
        Some(self.waits(facts).map_or(next, |until| until.max(next)))
    }

    /// The cloud refused `facts` at `at`.
    pub(crate) fn refuses(&mut self, facts: &HostFacts, at: Instant) {
        let before = self.refused.as_ref().map_or(0, |refused| refused.tries);
        let tries = before.saturating_add(1);
        self.refused = Some(Refused {
            facts: facts.clone(),
            tries,
            until: at + refused_wait(tries),
        });
    }

    /// A call that gave `facts` ended with no refusal, and `went` through or
    /// not. `before` counts the upgrades at its start: where another carried
    /// other facts since, the cloud may have written the call's after them.
    fn told(&mut self, facts: &HostFacts, went: bool, before: u64) {
        if !self.holds.as_ref().is_some_and(|holds| same(holds, facts)) {
            let sure = went && self.upgrades == before;
            self.holds = sure.then(|| facts.clone());
        }
    }
}

/// How a call that gives the cloud the facts ended.
enum Told {
    Taken,
    Refused(FactsRefusal),
    Failed,
}

impl Telling {
    /// What the sync of the store `store` tells the cloud at `origin`, first
    /// `opening`, on `source`'s tokens, keeping a refusal in `memory`, with
    /// `hold` on the store's sync.
    pub(crate) fn new(
        store: &str,
        origin: &Origin,
        opening: OpeningFacts,
        source: Arc<TokenSource>,
        memory: Arc<Memory>,
        halt: &Halt,
        hold: watch::Receiver<Hold>,
    ) -> Arc<Telling> {
        Arc::new(Telling {
            store: store.to_string(),
            origin: origin.clone(),
            labels: opening.labels,
            source,
            memory,
            halt: halt.clone(),
            hold,
            now: watch::channel(opening.facts).0,
            cloud: Mutex::default(),
            call: tokio::sync::Mutex::default(),
            connect: Notify::new(),
        })
    }

    fn cloud(&self) -> MutexGuard<'_, CloudSide> {
        self.cloud.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Takes `facts` as the host's from now on. The same facts change
    /// nothing. Where the cloud refused those before them, these connect at
    /// once.
    pub(crate) fn change(&self, facts: HostFacts) {
        let before = self.now.send_replace(facts.clone());
        if self.cloud().changed(&before, &facts) {
            self.memory.facts_taken();
            self.connect.notify_one();
        }
    }

    /// The header of an upgrade that is about to go, with the facts as they
    /// stand now, which the cloud then holds for its connection.
    pub(crate) fn carry(&self) -> (String, String) {
        let mut cloud = self.cloud();
        let facts = self.now.borrow().clone();
        let header = facts.header(&self.labels);
        cloud.carried(facts);
        header
    }

    /// Gives the cloud `facts` by the call, once no other call is out.
    async fn tell(&self, facts: &HostFacts) -> Told {
        let _one = self.call.lock().await;
        let before = self.cloud().upgrades;
        let token = match token_of(&self.store, &self.source, &self.memory, &self.halt).await {
            Ok(token) => token,
            Err(_) => return Told::Failed,
        };
        let ended = change_host_facts(&self.origin, &token, facts, &self.halt).await;
        if let Err(error) = &ended {
            if let Some(Failure::Refused { refused, words, .. }) = error.failure() {
                let refusal = FactsRefusal {
                    refused: refused.clone(),
                    words: words.clone(),
                };
                self.refuse(facts, Some(&refusal));
                return Told::Refused(refusal);
            }
        }
        self.cloud().told(facts, ended.is_ok(), before);
        match ended {
            Ok(()) => {
                self.taken();
                Told::Taken
            }
            Err(error) => {
                self.memory.failed(error.to_string());
                Told::Failed
            }
        }
    }

    /// Keeps the cloud's refusal of `facts`, with its words where they are
    /// known, unless the tool changed the facts since, where the newer go at
    /// once.
    fn refuse(&self, facts: &HostFacts, refusal: Option<&FactsRefusal>) {
        let mut cloud = self.cloud();
        if !same(&self.now.borrow(), facts) {
            self.connect.notify_one();
            return;
        }
        cloud.refuses(facts, Instant::now());
        if let Some(refusal) = refusal {
            self.memory.facts_refused(refusal);
        }
    }

    /// Drops the refusal, once the cloud took the host's facts.
    fn taken(&self) {
        self.cloud().refused = None;
        self.memory.facts_taken();
    }

    /// Waits while the facts as they stand are ones that the cloud refused
    /// and their wait has not ended. Answers false where the store shut.
    async fn may_connect(&self) -> bool {
        let mut now = self.now.subscribe();
        loop {
            let facts = now.borrow_and_update().clone();
            let Some(until) = self.cloud().waits(&facts) else {
                return true;
            };
            tokio::select! {
                () = self.halt.wait() => return false,
                () = sleep_until(until) => return true,
                _ = now.changed() => {}
            }
        }
    }
}

/// The constructor of the backend that `make` constructs, each backend it
/// makes behind one door, through which each of its connects goes in turn,
/// and with a task that gives the cloud each change of the host's facts.
pub(crate) fn telling(
    telling: Arc<Telling>,
    make: SyncBackendConstructor,
) -> SyncBackendConstructor {
    constructor(move |args| {
        let (made, telling) = (make(args), telling.clone());
        async move {
            let door = Arc::new(Door {
                inner: made.await?,
                turn: Arc::default(),
                telling,
            });
            tokio::spawn(tell_changes(
                Arc::downgrade(&door),
                door.telling.clone(),
                door.inner.is_connected(),
            ));
            Ok(door as Arc<dyn SyncBackend>)
        }
    })
}

/// Gives the cloud each change of the host's facts while a connection
/// stands, one call at a time and always the newest, and connects at once
/// after a change of facts that it refused. A call that fails goes again on
/// LiveStore's backoff, until one goes through or a new connect has carried
/// the facts.
/// Ends at the store's shut, or once the backend is gone.
async fn tell_changes(
    door: Weak<Door>,
    telling: Arc<Telling>,
    mut connected: watch::Receiver<bool>,
) {
    let mut now = telling.now.subscribe();
    let mut failures: u32 = 0;
    let mut again: Option<Instant> = None;
    loop {
        let stands = *connected.borrow_and_update();
        // Cloned, since no lock on the facts is held where the cloud's side
        // is locked after it.
        let facts = now.borrow_and_update().clone();
        let due = stands
            .then(|| {
                let next = again.unwrap_or_else(Instant::now);
                telling.cloud().due(&facts, next)
            })
            .flatten();
        let goes = async {
            match due {
                Some(at) => sleep_until(at).await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            biased;
            () = telling.halt.wait() => return,
            told = connected.changed() => {
                if told.is_err() {
                    return;
                }
                (failures, again) = (0, None);
            }
            // While the sync is held, the proof alone connects, on tries of
            // its own.
            () = telling.connect.notified() => {
                if *telling.hold.borrow() != Hold::Gone {
                    continue;
                }
                let Some(door) = door.upgrade() else { return };
                let opened = tokio::select! {
                    () = telling.halt.wait() => return,
                    opened = door.open() => opened,
                };
                if let Err(error) = opened {
                    telling.memory.failed(error.to_string());
                }
            }
            () = goes => {
                let facts = now.borrow_and_update().clone();
                match telling.tell(&facts).await {
                    Told::Taken | Told::Refused(_) => (failures, again) = (0, None),
                    Told::Failed => {
                        failures = failures.saturating_add(1);
                        let wait = Backoff::default()
                            .delay(failures)
                            .mul_f64(StdRandom.next_between(0.8, 1.2));
                        again = Some(Instant::now() + wait);
                    }
                }
            }
            _ = now.changed() => {}
        }
    }
}

/// LiveStore's backend of a store whose host says its facts. Each call opens
/// the connection first where none stands, one at a time, so that a connect
/// that the cloud refused for its facts is known before another goes. The
/// client tells of a closed socket a moment late, and a call in that moment
/// connects on its own; the next one goes through the door again.
#[derive(Clone)]
struct Door {
    inner: Arc<dyn SyncBackend>,
    turn: Arc<tokio::sync::Mutex<()>>,
    telling: Arc<Telling>,
}

impl Door {
    /// Opens the connection where none stands. Where the cloud answers 400,
    /// the same facts by the call bring its words; a cloud that takes them
    /// there did not refuse the connect for them. Where that call fails, the
    /// facts wait as refused ones do, with no words to show.
    async fn open(&self) -> Result<(), ConnectError> {
        let _turn = self.turn.lock().await;
        if *self.inner.is_connected().borrow() {
            return Ok(());
        }
        if !self.telling.may_connect().await {
            return Err(offline("the store shut while its connect waited").into());
        }
        let opened = self.inner.connect().await;
        match &opened {
            Ok(()) => self.telling.taken(),
            Err(ConnectError::IsOffline(why)) if why.cause.starts_with(REFUSED_UPGRADE) => {
                let carried = self.telling.cloud().holds.clone();
                if let Some(facts) = carried {
                    match self.telling.tell(&facts).await {
                        Told::Refused(refusal) => {
                            return Err(offline(&format!(
                                "the cloud refused the connect for what the host says of itself, `{}`: {}",
                                refusal.refused, refusal.words
                            ))
                            .into());
                        }
                        Told::Failed => self.telling.refuse(&facts, None),
                        Told::Taken => {}
                    }
                }
            }
            Err(_) => {}
        }
        opened
    }
}

/// The failure of a call that did not reach the store's object, for `why`.
fn offline(why: &str) -> IsOfflineError {
    IsOfflineError {
        cause: why.to_string(),
    }
}

impl SyncBackend for Door {
    fn connect(&self) -> BoxFuture<'static, Result<(), ConnectError>> {
        let door = self.clone();
        async move { door.open().await }.boxed()
    }

    fn pull(&self, cursor: Option<PullCursor>, options: PullOptions) -> PullStream {
        let door = self.clone();
        futures::stream::once(async move {
            match door.open().await {
                Ok(()) => door.inner.pull(cursor, options),
                Err(error) => {
                    let error = match error {
                        ConnectError::IsOffline(error) => PullError::from(error),
                        ConnectError::Unknown(error) => PullError::from(error),
                    };
                    futures::stream::iter([Err(error)]).boxed()
                }
            }
        })
        .flatten()
        .boxed()
    }

    fn push(&self, batch: Vec<GlobalEvent>) -> BoxFuture<'static, Result<(), PushError>> {
        let door = self.clone();
        async move {
            door.open().await.map_err(|error| match error {
                ConnectError::IsOffline(error) => PushError::from(error),
                ConnectError::Unknown(error) => PushError::from(error),
            })?;
            door.inner.push(batch).await
        }
        .boxed()
    }

    fn ping(&self) -> BoxFuture<'static, Result<(), PingError>> {
        let door = self.clone();
        async move {
            door.open().await.map_err(|error| match error {
                ConnectError::IsOffline(error) => PingError::from(error),
                ConnectError::Unknown(error) => PingError::from(error),
            })?;
            door.inner.ping().await
        }
        .boxed()
    }

    fn is_connected(&self) -> watch::Receiver<bool> {
        self.inner.is_connected()
    }

    fn metadata(&self) -> BackendMetadata {
        self.inner.metadata()
    }

    fn supports(&self) -> Supports {
        self.inner.supports()
    }
}
