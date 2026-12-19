//! A store's object on 127.0.0.1, for the tests of a sync that more than
//! one client of the store shares: LiveStore's sync protocol over a
//! WebSocket, as the cloud's object speaks it. It keeps one log, answers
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
//! no answer until the test lets them go, and answer a client's next pull
//! with its first events and the count that remains, and nothing after.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard};

use futures::{SinkExt, StreamExt};
use livestore_sync_cf::transport::{
    ClientMessage, GlobalEvent, PullCursor, PullRequest, PushRequest, RequestId,
};
use serde_json::{json, Value};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tokio_tungstenite::tungstenite::Message;

/// The object's backend id, which each pull's answer carries.
const BACKEND_ID: &str = "object-1";

/// The object, served on 127.0.0.1: its origin and what it holds.
pub(crate) struct Object {
    pub(crate) origin: String,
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

impl Object {
    /// Serves on a free port on 127.0.0.1.
    pub(crate) async fn serve() -> Object {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let state: Arc<Mutex<State>> = Arc::default();
        let served = state.clone();
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                tokio::spawn(serve(served.clone(), stream));
            }
        });
        Object { origin, state }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap()
    }

    /// Leaves the first live pull of the client of `token` off the list.
    pub(crate) fn unlist_first_pull_of(&self, token: &str) {
        self.state().unlisted.insert(token.to_string());
    }

    /// Lists the next live pull of the client of `token` only after the
    /// next push that the object takes, and sends that pull none of the
    /// push's page.
    pub(crate) fn list_late(&self, token: &str) {
        self.state().late.insert(token.to_string());
    }

    /// Closes the socket of the client of `token` once the object answers
    /// a push of theirs that it is ahead.
    pub(crate) fn drop_after_ahead(&self, token: &str) {
        self.state().dropped.insert(token.to_string());
    }

    /// Closes the socket of the client of `token` right after the object
    /// sends it the page of the next push it takes.
    pub(crate) fn close_after_page_to(&self, token: &str) {
        self.state().closed_after_page.insert(token.to_string());
    }

    /// Holds each pull of the client of `token` with no answer, until
    /// [`Object::let_pulls_go`].
    pub(crate) fn hold_pulls_of(&self, token: &str) {
        self.state().held.insert(token.to_string());
    }

    /// Answers each pull of the client of `token` that the object holds,
    /// and each later one, as it answers any pull.
    pub(crate) fn let_pulls_go(&self, token: &str) {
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
    pub(crate) fn stall_after(&self, token: &str, count: usize) {
        self.state().stalled.insert(token.to_string(), count);
    }

    /// The log: each event's number, its parent's, and its note's id.
    pub(crate) fn log(&self) -> Vec<(i64, i64, String)> {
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
    pub(crate) fn pulls_of(&self, token: &str) -> Vec<Option<i64>> {
        self.state()
            .pulls
            .iter()
            .filter(|(of, _)| of == token)
            .map(|(_, cursor)| *cursor)
            .collect()
    }

    /// How many sockets of the client of `token` the object took.
    pub(crate) fn sockets_of(&self, token: &str) -> usize {
        self.state()
            .sockets
            .iter()
            .filter(|(of, _)| of == token)
            .count()
    }

    /// How many pushes of the client of `token` the object answered that
    /// it is ahead.
    pub(crate) fn aheads_of(&self, token: &str) -> usize {
        self.state().aheads.iter().filter(|of| *of == token).count()
    }
}

/// Serves one socket: takes its upgrade, keeps its token, and answers each
/// frame.
async fn serve(state: Arc<Mutex<State>>, stream: TcpStream) {
    let token: Arc<Mutex<String>> = Arc::default();
    let kept = token.clone();
    // tungstenite defines the callback's type, and its error is a whole
    // HTTP response, hence the large error type.
    #[allow(clippy::result_large_err)]
    let upgrade = move |request: &Request, response: Response| -> Result<Response, ErrorResponse> {
        *kept.lock().unwrap() = token_of(request);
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
                pushed(&mut state, &token, &out, &request.id, push);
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
    if let Some(count) = state.stalled.remove(token) {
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

/// Takes a push whose first event follows the head, sends its events to
/// each live pull, then lists each pull that waited on a push, closes each
/// socket that the test has it close after a
/// page, and then answers the push; otherwise answers that the object is
/// ahead, and closes the socket where the test has it do so.
fn pushed(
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
