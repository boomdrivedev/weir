//! A store syncs at the cloud's sync route; each upgrade carries the
//! store's sync token; a store that cannot get a token stays open on the
//! host; the cloud's refusal of the token stops further requests for an
//! hour, and no other failure stops them; a failed pull is tried again; a
//! leader that stops fails each commit with its cause; the store's shut
//! ends a token request in flight; opening a store does not wait for the
//! network; opening a connection times out at `TRY_FOR`; and the store's
//! sync health names its token refusal and holds no part of a token
//! (a-store-syncs-with-its-object-while-host-toml-names-its-drive,
//! a-host-has-no-runner,
//! an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff,
//! no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit,
//! a-halt-can-be-awaited-on-tokios-notify,
//! a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend,
//! no-record-of-weirs-holds-a-secret).
//!
//! The sync is served on 127.0.0.1 by a fake sync server, which records
//! each upgrade and takes it and closes the socket, takes it and holds the
//! socket, or refuses it, as the test directs, by a silent server, which
//! accepts each connection and never answers, or by a server that fails
//! the first pull.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures::{SinkExt, StreamExt};
use livestore_schema::SchemaBuilder;
use livestore_sync_cf::transport::UpgradeHeaders;
use serde_json::json;
use time::OffsetDateTime;
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tokio_tungstenite::tungstenite::http::StatusCode;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::WebSocketStream;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::{write_attachment, CallError, Failure, KeyError, Origin, SyncToken};
use weir_bounded::{Halt, TRY_FOR};

use super::backend::{attachment, failed, refused_key, Refusing};
use super::commit::failing_on_the_leader;
use super::health::once;
use super::{build, folders, note, runtime, schema, spoken, Asked, HOST};
use crate::health::Memory;
use crate::store::{open, CommitError, OpenStore, Opening, HELD_WITHIN};
use crate::sync::{
    headers, url_of, Attached, Backend, Given, GivenTokens, Tokens, REFUSAL_KEPT_FOR,
};

/// The drive of the tests' stores.
const DRIVE: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";

/// The id of the tests' store.
pub(crate) const STORE: &str = "notes_7c9e6679-7425-40de-944b-e07fc1f90ae7";

/// The id of the ledger's copy of the tests' account, `acct-1`.
const LEDGER_COPY: &str = "ledger_acct-1";

/// One upgrade that the fake sync server received: its path, its query
/// and its `authorization` header.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Upgrade {
    path: String,
    query: Option<String>,
    authorization: Option<String>,
}

/// What the fake sync server does with each upgrade it receives.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Answer {
    /// Takes the upgrade and holds the socket open.
    Holds,
    /// Takes the upgrade and closes the socket with the code.
    Closes(u16),
    /// Refuses the upgrade with the HTTP status.
    Refuses(u16),
}

/// A fake sync server on 127.0.0.1: its origin, each upgrade it received,
/// and the number of connections it accepted.
pub(crate) struct FakeSync {
    pub(crate) origin: String,
    upgrades: Arc<Mutex<Vec<Upgrade>>>,
    connections: Arc<AtomicUsize>,
}

impl FakeSync {
    /// Serves on a free port on 127.0.0.1, answering each upgrade with
    /// `answer`.
    pub(crate) async fn serve(answer: Answer) -> FakeSync {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let upgrades: Arc<Mutex<Vec<Upgrade>>> = Arc::default();
        let connections: Arc<AtomicUsize> = Arc::default();
        let held: Arc<Mutex<Vec<WebSocketStream<tokio::net::TcpStream>>>> = Arc::default();
        let (taken, counted) = (upgrades.clone(), connections.clone());
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                counted.fetch_add(1, Ordering::SeqCst);
                let (taken, held) = (taken.clone(), held.clone());
                tokio::spawn(async move {
                    // tungstenite defines the callback's type, and its
                    // error is a whole HTTP response, hence the large
                    // error type.
                    #[allow(clippy::result_large_err)]
                    let record = move |request: &Request,
                                       response: Response|
                          -> Result<Response, ErrorResponse> {
                        let header = request.headers().get("authorization");
                        taken.lock().unwrap().push(Upgrade {
                            path: request.uri().path().to_string(),
                            query: request.uri().query().map(str::to_string),
                            authorization: header.map(|value| value.to_str().unwrap().to_string()),
                        });
                        let Answer::Refuses(status) = answer else {
                            return Ok(response);
                        };
                        let mut refusal =
                            ErrorResponse::new(Some("the test refuses the upgrade".to_string()));
                        *refusal.status_mut() = StatusCode::from_u16(status).unwrap();
                        Err(refusal)
                    };
                    let Ok(mut socket) = tokio_tungstenite::accept_hdr_async(stream, record).await
                    else {
                        return;
                    };
                    match answer {
                        Answer::Closes(code) => {
                            let frame = CloseFrame {
                                code: CloseCode::from(code),
                                reason: "the test ends the socket".into(),
                            };
                            let _ = socket.close(Some(frame)).await;
                        }
                        Answer::Holds | Answer::Refuses(_) => held.lock().unwrap().push(socket),
                    }
                });
            }
        });
        FakeSync {
            origin,
            upgrades,
            connections,
        }
    }

    /// The upgrades received so far.
    fn upgrades(&self) -> Vec<Upgrade> {
        self.upgrades.lock().unwrap().clone()
    }

    /// The upgrades, once `count` of them have arrived, waiting at most ten
    /// seconds.
    pub(crate) async fn upgrades_once(&self, count: usize) -> Vec<Upgrade> {
        within(|| self.upgrades().len() >= count, "the upgrades").await;
        self.upgrades()
    }
}

/// One TCP connection that a silent server accepted: when it was accepted
/// and when the client closed it, both on tokio's clock.
#[derive(Clone, Copy, Debug)]
struct Held {
    taken: tokio::time::Instant,
    ended: Option<tokio::time::Instant>,
}

/// A silent server on 127.0.0.1: its origin, and each TCP connection it
/// accepted. It reads each connection's upgrade request, never answers it,
/// and holds the connection open until the client closes it.
struct Silent {
    origin: String,
    held: Arc<Mutex<Vec<Held>>>,
}

impl Silent {
    /// Serves on a free port on 127.0.0.1.
    async fn serve() -> Silent {
        use tokio::io::AsyncReadExt;

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let held: Arc<Mutex<Vec<Held>>> = Arc::default();
        let kept = held.clone();
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let at = {
                    let mut kept = kept.lock().unwrap();
                    kept.push(Held {
                        taken: tokio::time::Instant::now(),
                        ended: None,
                    });
                    kept.len() - 1
                };
                let kept = kept.clone();
                tokio::spawn(async move {
                    let mut read = [0u8; 1024];
                    while let Ok(1..) = stream.read(&mut read).await {}
                    kept.lock().unwrap()[at].ended = Some(tokio::time::Instant::now());
                });
            }
        });
        Silent { origin, held }
    }

    /// The connections accepted so far.
    fn held(&self) -> Vec<Held> {
        self.held.lock().unwrap().clone()
    }
}

/// A token source that returns `token-<n>` for its n-th request, each
/// valid for fifteen minutes, and records the time of each request on
/// tokio's clock. The sync awaits its ask just before opening each
/// connection, on the store's runtime, and the ask is ready at once, so a
/// request's time is when that connection's timeout started.
#[derive(Default)]
struct Timed(Mutex<Vec<tokio::time::Instant>>);

impl Timed {
    fn asks(&self) -> Vec<tokio::time::Instant> {
        self.0.lock().unwrap().clone()
    }
}

impl Tokens for Timed {
    fn token<'a>(&'a self, store_id: &'a str, _: Option<SyncToken>, _: &'a Halt) -> Asked<'a> {
        let mut asks = self.0.lock().unwrap();
        asks.push(tokio::time::Instant::now());
        let ends = OffsetDateTime::now_utc() + time::Duration::minutes(15);
        Box::pin(std::future::ready(Ok(SyncToken::new(
            &format!("token-{}", asks.len()),
            store_id,
            ends,
        ))))
    }
}

/// A single-threaded runtime with a paused clock. When the runtime has
/// nothing to do, its clock jumps to the next timer, so a test can wait
/// out `TRY_FOR` in no real time. Only tests that wait on no real
/// handshake use it.
pub(crate) fn paused() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .start_paused(true)
        .build()
        .expect("a runtime")
}

/// Waits up to ten seconds for `done` to hold, and otherwise fails naming
/// `what`.
pub(crate) async fn within(done: impl Fn() -> bool, what: &str) {
    tokio::time::timeout(Duration::from_secs(10), async {
        while !done() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("{what} did not come within ten seconds"));
}

/// A token source that returns each of `tokens` in turn and then keeps
/// returning the last one, each valid for fifteen minutes. It records the
/// store and the held token of each request.
struct Giving {
    tokens: Vec<&'static str>,
    asks: Mutex<Vec<(String, Option<String>)>>,
}

impl Giving {
    fn new(tokens: &[&'static str]) -> Arc<Giving> {
        Arc::new(Giving {
            tokens: tokens.to_vec(),
            asks: Mutex::default(),
        })
    }

    fn asks(&self) -> Vec<(String, Option<String>)> {
        self.asks.lock().unwrap().clone()
    }
}

impl Tokens for Giving {
    fn token<'a>(&'a self, store_id: &'a str, held: Option<SyncToken>, _: &'a Halt) -> Asked<'a> {
        let mut asks = self.asks.lock().unwrap();
        let given = self.tokens[asks.len().min(self.tokens.len() - 1)];
        asks.push((
            store_id.to_string(),
            held.map(|held| held.token().to_string()),
        ));
        let ends = OffsetDateTime::now_utc() + time::Duration::minutes(15);
        Box::pin(std::future::ready(Ok(SyncToken::new(
            given, store_id, ends,
        ))))
    }
}

/// Opens `notes_<drive>` with the folders of `root`, with `tokens` as the
/// token source and a `host.toml` in `scratch` that names the drive at
/// `origin`.
pub(crate) async fn synced(
    root: &Path,
    scratch: &Path,
    origin: &str,
    tokens: Arc<dyn Tokens>,
    tasks: &TaskTracker,
) -> OpenStore {
    synced_with(schema(), root, scratch, origin, tokens, tasks).await
}

/// Opens `notes_<drive>` with `schema` as [`synced`] opens it.
async fn synced_with(
    schema: SchemaBuilder,
    root: &Path,
    scratch: &Path,
    origin: &str,
    tokens: Arc<dyn Tokens>,
    tasks: &TaskTracker,
) -> OpenStore {
    let host_toml = scratch.join("host.toml");
    write_attachment(&host_toml, &attachment(origin, &[DRIVE])).unwrap();
    let mut opening = Opening::new(&folders(root), "notes", DRIVE, schema, spoken(), build());
    opening.attached = Some(Attached { host_toml, tokens });
    open(opening, tasks, CancellationToken::new())
        .await
        .expect("the store opens")
}

/// A token source that gives `token-<n>` for its n-th ask, which ends the
/// minutes on that `ends` gives for it, the last of them for each later
/// ask, and records the held token of each ask.
struct Ending {
    ends: Vec<i64>,
    asks: Mutex<Vec<Option<String>>>,
}

impl Ending {
    fn new(ends: &[i64]) -> Arc<Ending> {
        Arc::new(Ending {
            ends: ends.to_vec(),
            asks: Mutex::default(),
        })
    }

    fn asks(&self) -> Vec<Option<String>> {
        self.asks.lock().unwrap().clone()
    }
}

impl Tokens for Ending {
    fn token<'a>(&'a self, store_id: &'a str, held: Option<SyncToken>, _: &'a Halt) -> Asked<'a> {
        let mut asks = self.asks.lock().unwrap();
        let minutes = self.ends[asks.len().min(self.ends.len() - 1)];
        asks.push(held.map(|held| held.token().to_string()));
        let ends = OffsetDateTime::now_utc() + time::Duration::minutes(minutes);
        Box::pin(std::future::ready(Ok(SyncToken::new(
            &format!("token-{}", asks.len()),
            store_id,
            ends,
        ))))
    }
}

/// A token source that gives the token `secret-token-of-another`, of
/// `notes_other`, valid for fifteen minutes, at each ask, whatever store it
/// is asked for, and counts its asks.
#[derive(Default)]
pub(crate) struct OfAnother(AtomicUsize);

impl OfAnother {
    /// The token it gives.
    pub(crate) const TOKEN: &'static str = "secret-token-of-another";

    fn asks(&self) -> usize {
        self.0.load(Ordering::SeqCst)
    }
}

impl Tokens for OfAnother {
    fn token<'a>(&'a self, _: &'a str, _: Option<SyncToken>, _: &'a Halt) -> Asked<'a> {
        self.0.fetch_add(1, Ordering::SeqCst);
        let ends = OffsetDateTime::now_utc() + time::Duration::minutes(15);
        Box::pin(std::future::ready(Ok(SyncToken::new(
            OfAnother::TOKEN,
            "notes_other",
            ends,
        ))))
    }
}

/// Opens `notes_<drive>` with the folders of `root` and a sync of the
/// test's own at `origin`, as `principal-1`, with `tokens` as the tool's
/// source of tokens, and with no `host.toml`.
pub(crate) async fn given_synced(
    root: &Path,
    origin: &str,
    tokens: Arc<dyn Tokens>,
    tasks: &TaskTracker,
) -> OpenStore {
    let mut opening = Opening::new(&folders(root), "notes", DRIVE, schema(), spoken(), build());
    opening.given = Some(Given {
        origin: Origin::of_address(origin).unwrap(),
        principal: "principal-1".to_string(),
        tokens,
    });
    open(opening, tasks, CancellationToken::new())
        .await
        .expect("the store opens")
}

/// A token source that fails every request with the error that `error`
/// builds, and counts the requests.
struct Failing {
    error: fn() -> CallError,
    asks: AtomicUsize,
}

impl Failing {
    fn new(error: fn() -> CallError) -> Arc<Failing> {
        Arc::new(Failing {
            error,
            asks: AtomicUsize::new(0),
        })
    }

    fn asks(&self) -> usize {
        self.asks.load(Ordering::SeqCst)
    }
}

impl Tokens for Failing {
    fn token<'a>(&'a self, _: &'a str, _: Option<SyncToken>, _: &'a Halt) -> Asked<'a> {
        self.asks.fetch_add(1, Ordering::SeqCst);
        Box::pin(std::future::ready(Err((self.error)())))
    }
}

/// A token source whose first ask the cloud refuses with `key`, and which
/// gives a token, valid for fifteen minutes, for each later ask.
#[derive(Default)]
struct RefusingFirst(AtomicUsize);

impl Tokens for RefusingFirst {
    fn token<'a>(&'a self, store_id: &'a str, _: Option<SyncToken>, _: &'a Halt) -> Asked<'a> {
        if self.0.fetch_add(1, Ordering::SeqCst) == 0 {
            return Box::pin(std::future::ready(Err(failed(refused_key()))));
        }
        let ends = OffsetDateTime::now_utc() + time::Duration::minutes(15);
        Box::pin(std::future::ready(Ok(SyncToken::new(
            "token-1", store_id, ends,
        ))))
    }
}

/// A token source that holds each ask until the halt it is given is set,
/// as a sync token call does when the store shuts during a try or a wait,
/// and records when each ask began and when it ended.
#[derive(Default)]
struct Holding {
    begun: AtomicUsize,
    ended: Mutex<Vec<std::time::Instant>>,
}

impl Holding {
    fn begun(&self) -> usize {
        self.begun.load(Ordering::SeqCst)
    }

    fn ended(&self) -> Vec<std::time::Instant> {
        self.ended.lock().unwrap().clone()
    }
}

impl Tokens for Holding {
    fn token<'a>(&'a self, _: &'a str, _: Option<SyncToken>, halt: &'a Halt) -> Asked<'a> {
        self.begun.fetch_add(1, Ordering::SeqCst);
        Box::pin(async move {
            halt.wait().await;
            self.ended.lock().unwrap().push(std::time::Instant::now());
            Err(failed(Failure::Halted))
        })
    }
}

/// The header provider of the store's connections, which asks `tokens`,
/// with a halt that is never set and a memory of its own.
fn provider_of(tokens: Arc<Failing>) -> UpgradeHeaders {
    let halt = Halt::default();
    headers(STORE, tokens, &halt, Memory::new(&halt))
}

/// Asks `provider` for the headers of `count` connections of the store,
/// each of which fails, and returns the message of each failure.
async fn failed_connections(provider: &UpgradeHeaders, count: usize) -> Vec<String> {
    let mut words = vec![];
    for _ in 0..count {
        let failure = provider().await.expect_err("no headers");
        words.push(failure.to_string());
    }
    words
}

#[test]
fn a_cloud_that_refuses_the_ask() {
    paused().block_on(async {
        let tokens = Failing::new(|| failed(refused_key()));
        let provider = provider_of(tokens.clone());
        let words = failed_connections(&provider, 3).await;
        assert_eq!(tokens.asks(), 1, "the cloud was asked again at once");
        for words in &words {
            assert!(words.contains(STORE), "{words}");
            assert!(words.contains("`key`"), "{words}");
        }
        assert!(words[1].contains("for an hour"), "{}", words[1]);
        tokio::time::advance(REFUSAL_KEPT_FOR - Duration::from_secs(1)).await;
        failed_connections(&provider, 1).await;
        assert_eq!(
            tokens.asks(),
            1,
            "the cloud was asked again within the hour"
        );
        tokio::time::advance(Duration::from_secs(1)).await;
        failed_connections(&provider, 1).await;
        assert_eq!(
            tokens.asks(),
            2,
            "the cloud was not asked again after an hour"
        );
    });
}

#[test]
fn a_refusal_an_hour_old() {
    paused().block_on(async {
        let halt = Halt::default();
        let memory = Memory::new(&halt);
        let provider = headers(
            STORE,
            Arc::new(RefusingFirst::default()),
            &halt,
            memory.clone(),
        );
        let refusal = || memory.cloud(false, 0, 0).token_refusal;
        provider()
            .await
            .expect_err("the cloud refuses the first ask");
        let named = refusal().expect("no refusal after the cloud's refusal");
        assert!(named.contains(STORE), "{named}");
        assert!(named.contains("`key`"), "{named}");
        tokio::time::advance(REFUSAL_KEPT_FOR - Duration::from_secs(1)).await;
        provider().await.expect_err("an ask within the hour");
        assert_eq!(
            refusal(),
            Some(named),
            "the refusal changed within the hour"
        );
        tokio::time::advance(Duration::from_secs(1)).await;
        provider().await.expect("no token after the hour");
        let health = memory.cloud(false, 0, 0);
        assert_eq!(
            health.token_refusal, None,
            "the ask after the hour kept the refusal"
        );
        let failure = health.last_error.expect("no last error");
        assert!(failure.words.contains("`key`"), "{failure:?}");
    });
}

#[test]
fn a_failure_that_is_not_the_clouds_refusal() {
    let failures: [fn() -> CallError; 7] = [
        || failed(Failure::Unreached("no connection was made".into())),
        || {
            failed(Failure::Stopped {
                limit: Duration::from_secs(30),
            })
        },
        || {
            failed(Failure::Busy {
                status: 503,
                wait: None,
            })
        },
        || {
            failed(Failure::Unreadable(
                "it answered 500 with no refusal".into(),
            ))
        },
        || {
            failed(Failure::Refused {
                status: 500,
                refused: "body".into(),
                words: "The Worker failed.".into(),
            })
        },
        || CallError::NotAttached(PathBuf::from("/state/host.toml")),
        || CallError::Key(KeyError::NoneKept(PathBuf::from("/state/host.toml"))),
    ];
    runtime().block_on(async {
        for failure in failures {
            let tokens = Failing::new(failure);
            let provider = provider_of(tokens.clone());
            failed_connections(&provider, 3).await;
            assert_eq!(tokens.asks(), 3, "{}", failure());
        }
    });
}

/// A sync server on 127.0.0.1 that answers each ping, fails the first pull
/// that reaches it with LiveStore's unknown error, holds each later pull
/// open with no answer, and records when each pull arrived, on tokio's
/// clock.
struct FailingPull {
    origin: String,
    pulls: Arc<Mutex<Vec<tokio::time::Instant>>>,
}

impl FailingPull {
    /// Serves on a free port on 127.0.0.1.
    async fn serve() -> FailingPull {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let pulls: Arc<Mutex<Vec<tokio::time::Instant>>> = Arc::default();
        let kept = pulls.clone();
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let kept = kept.clone();
                tokio::spawn(async move {
                    let Ok(mut socket) = tokio_tungstenite::accept_async(stream).await else {
                        return;
                    };
                    while let Some(Ok(message)) = socket.next().await {
                        let Message::Text(text) = message else {
                            continue;
                        };
                        let frame: serde_json::Value =
                            serde_json::from_str(text.as_str()).unwrap_or_default();
                        let answer = match (frame["_tag"].as_str(), frame["tag"].as_str()) {
                            (Some("Ping"), _) => Some(json!({"_tag": "Pong"})),
                            (Some("Request"), Some("SyncWsRpc.Pull")) => {
                                let first = {
                                    let mut kept = kept.lock().unwrap();
                                    kept.push(tokio::time::Instant::now());
                                    kept.len() == 1
                                };
                                first.then(|| {
                                    json!({
                                        "_tag": "Exit",
                                        "requestId": frame["id"],
                                        "exit": {
                                            "_tag": "Failure",
                                            "cause": [{
                                                "_tag": "Fail",
                                                "error": {
                                                    "_tag": "UnknownError",
                                                    "cause": "the test fails the pull",
                                                },
                                            }],
                                        },
                                    })
                                })
                            }
                            _ => None,
                        };
                        if let Some(answer) = answer {
                            if socket
                                .send(Message::text(answer.to_string()))
                                .await
                                .is_err()
                            {
                                return;
                            }
                        }
                    }
                });
            }
        });
        FailingPull { origin, pulls }
    }

    /// When each pull arrived, so far.
    fn pulls(&self) -> Vec<tokio::time::Instant> {
        self.pulls.lock().unwrap().clone()
    }
}

#[test]
fn a_pull_the_object_fails() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let server = FailingPull::serve().await;
        let tasks = TaskTracker::new();
        let tokens = Giving::new(&["token-1"]);
        let store = synced(state.path(), scratch.path(), &server.origin, tokens, &tasks).await;
        within(|| server.pulls().len() >= 2, "a second pull").await;
        let pulls = server.pulls();
        // LiveStore waits about a second, give or take a fifth, before its
        // first pull again.
        let again = pulls[1] - pulls[0];
        assert!(
            again >= Duration::from_millis(500),
            "the sync pulled again after {again:?}, not on its backoff"
        );
        assert!(store.store().is_some(), "the store did not stay open");
        store.shut().await.unwrap();
    });
}

#[test]
fn a_commit_to_a_synced_store_whose_leader_stops() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let server = FakeSync::serve(Answer::Holds).await;
        let tasks = TaskTracker::new();
        let tokens = Giving::new(&["token-1"]);
        let store = synced_with(
            failing_on_the_leader(),
            state.path(),
            scratch.path(),
            &server.origin,
            tokens,
            &tasks,
        )
        .await;
        for (id, when) in [("note-1", "the stopping"), ("note-2", "the stop")] {
            let refusal = tokio::time::timeout(
                HELD_WITHIN / 6,
                store.commit(vec![note(id, "Milk.").into()]),
            )
            .await
            .unwrap_or_else(|_| panic!("the commit after {when} did not fail within 5 seconds"))
            .expect_err("the leader stops");
            assert!(
                matches!(&refusal, CommitError::Stopped { store, cause }
                    if store == STORE && cause.contains("the leader's materializer fails")),
                "{refusal:?}"
            );
            let words = refusal.to_string();
            assert!(words.contains(STORE), "{words}");
            assert!(words.contains("the leader's materializer fails"), "{words}");
        }
        store.shut().await.unwrap();
    });
}

#[test]
fn a_store_shut_during_its_tokens_ask() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let server = FakeSync::serve(Answer::Holds).await;
        let tasks = TaskTracker::new();
        let tokens = Arc::new(Holding::default());
        let store = synced(
            state.path(),
            scratch.path(),
            &server.origin,
            tokens.clone(),
            &tasks,
        )
        .await;
        within(|| tokens.begun() >= 1, "the first ask").await;
        assert!(tokens.ended().is_empty(), "the ask ended before the shut");
        let shut = std::time::Instant::now();
        store.shut().await.unwrap();
        within(|| !tokens.ended().is_empty(), "the ask's end").await;
        let ended = tokens.ended()[0].saturating_duration_since(shut);
        assert!(
            ended < Duration::from_secs(1),
            "the ask ended {ended:?} after the shut"
        );
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert_eq!(server.upgrades(), vec![], "an upgrade reached the server");
    });
}

#[test]
fn the_address_of_a_stores_sync() {
    let url = |origin: &str| {
        url_of(&Origin::of_address(origin).unwrap())
            .unwrap()
            .to_string()
    };
    assert_eq!(url("https://cloud.example"), "wss://cloud.example/sync");
    assert_eq!(
        url("https://cloud.example:8443"),
        "wss://cloud.example:8443/sync"
    );
    assert_eq!(url("http://localhost:8787"), "ws://localhost:8787/sync");
    assert_eq!(url("http://127.0.0.1:8787"), "ws://127.0.0.1:8787/sync");
}

#[test]
fn a_cloud_served_on_this_machine() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let server = FakeSync::serve(Answer::Holds).await;
        let tasks = TaskTracker::new();
        let tokens = Giving::new(&["token-1"]);
        let store = synced(state.path(), scratch.path(), &server.origin, tokens, &tasks).await;
        assert_eq!(
            store.backend(),
            &Backend::Cloud {
                origin: Origin::of_address(&server.origin).unwrap(),
                host: HOST.to_string(),
            }
        );
        let upgrade = server.upgrades_once(1).await.remove(0);
        assert_eq!(upgrade.path, "/sync");
        assert_eq!(
            upgrade.query.as_deref(),
            Some(format!("storeId={STORE}&transport=ws").as_str())
        );
        store.shut().await.unwrap();
    });
}

#[test]
fn the_first_connection() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let server = FakeSync::serve(Answer::Holds).await;
        let tasks = TaskTracker::new();
        let tokens = Giving::new(&["token-1"]);
        let store = synced(
            state.path(),
            scratch.path(),
            &server.origin,
            tokens.clone(),
            &tasks,
        )
        .await;
        let upgrades = server.upgrades_once(1).await;
        assert_eq!(tokens.asks()[0], (STORE.to_string(), None));
        assert_eq!(upgrades[0].authorization.as_deref(), Some("Bearer token-1"));
        assert!(!format!("{store:?}").contains("token-1"), "{store:?}");
        store.shut().await.unwrap();
    });
}

#[test]
fn the_ledgers_copys_first_connection() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let server = FakeSync::serve(Answer::Holds).await;
        let tasks = TaskTracker::new();
        let tokens = Giving::new(&["token-1"]);
        let host_toml = scratch.path().join("host.toml");
        write_attachment(&host_toml, &attachment(&server.origin, &[])).unwrap();
        let mut opening = Opening::ledger(
            &folders(state.path()),
            "acct-1",
            schema(),
            spoken(),
            build(),
        );
        opening.attached = Some(Attached {
            host_toml,
            tokens: tokens.clone(),
        });
        let store = open(opening, &tasks, CancellationToken::new())
            .await
            .expect("the store opens");
        assert_eq!(store.id(), LEDGER_COPY);
        let upgrades = server.upgrades_once(1).await;
        assert_eq!(tokens.asks()[0], (LEDGER_COPY.to_string(), None));
        assert_eq!(upgrades[0].path, "/sync");
        assert_eq!(
            upgrades[0].query.as_deref(),
            Some(format!("storeId={LEDGER_COPY}&transport=ws").as_str())
        );
        assert_eq!(upgrades[0].authorization.as_deref(), Some("Bearer token-1"));
        store.shut().await.unwrap();
    });
}

#[test]
fn a_reconnection_after_the_cloud_ends_the_socket() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let server = FakeSync::serve(Answer::Closes(4401)).await;
        let tasks = TaskTracker::new();
        let tokens = Giving::new(&["token-1", "token-2"]);
        let store = synced(
            state.path(),
            scratch.path(),
            &server.origin,
            tokens.clone(),
            &tasks,
        )
        .await;
        let upgrades = server.upgrades_once(2).await;
        let asks = tokens.asks();
        assert_eq!(asks[0], (STORE.to_string(), None));
        assert_eq!(asks[1], (STORE.to_string(), Some("token-1".to_string())));
        assert_eq!(upgrades[0].authorization.as_deref(), Some("Bearer token-1"));
        assert_eq!(upgrades[1].authorization.as_deref(), Some("Bearer token-2"));
        store.shut().await.unwrap();
    });
}

#[test]
fn a_worker_that_refuses_the_ask() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let server = FakeSync::serve(Answer::Holds).await;
        let tasks = TaskTracker::new();
        let tokens = Arc::new(Refusing::default());
        let store = synced(
            state.path(),
            scratch.path(),
            &server.origin,
            tokens.clone(),
            &tasks,
        )
        .await;
        within(|| tokens.0.load(Ordering::SeqCst) >= 1, "the first ask").await;
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        // LiveStore's backoff retries the connection after about one
        // second, and again two seconds later.
        tokio::time::sleep(Duration::from_secs(4)).await;
        assert_eq!(
            tokens.0.load(Ordering::SeqCst),
            1,
            "the cloud was asked again"
        );
        assert!(store.store().is_some(), "the store did not stay open");
        assert_eq!(
            server.connections.load(Ordering::SeqCst),
            0,
            "a connection reached the server"
        );
        assert_eq!(server.upgrades(), vec![]);
        store.shut().await.unwrap();
    });
}

#[test]
fn an_object_that_cannot_be_reached() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let origin = {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            format!("http://{}", listener.local_addr().unwrap())
        };
        let tasks = TaskTracker::new();
        let tokens = Giving::new(&["token-1"]);
        let store = synced(
            state.path(),
            scratch.path(),
            &origin,
            tokens.clone(),
            &tasks,
        )
        .await;
        assert_eq!(
            store.backend(),
            &Backend::Cloud {
                origin: Origin::of_address(&origin).unwrap(),
                host: HOST.to_string(),
            }
        );
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        within(|| !tokens.asks().is_empty(), "the first ask").await;
        assert!(store.store().is_some(), "the store did not stay open");
        store.shut().await.unwrap();
    });
}

#[test]
fn a_server_that_never_answers_the_upgrade() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    paused().block_on(async {
        let server = Silent::serve().await;
        let tasks = TaskTracker::new();
        let tokens = Arc::new(Timed::default());
        let store = synced(
            state.path(),
            scratch.path(),
            &server.origin,
            tokens.clone(),
            &tasks,
        )
        .await;
        let tried_again = || {
            let held = server.held();
            held.len() >= 2 && held[0].ended.is_some() && tokens.asks().len() >= 2
        };
        tokio::time::timeout(TRY_FOR * 3, async {
            while !tried_again() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .expect("the sync did not end its first connection and try again within three limits");
        let (asks, first) = (tokens.asks(), server.held()[0]);
        assert!(
            first.taken < asks[0] + TRY_FOR,
            "the first connection did not reach the server within its limit"
        );
        let ended = first.ended.unwrap() - asks[0];
        assert!(
            ended >= TRY_FOR,
            "the sync ended its first connection after {ended:?}, within the limit"
        );
        assert!(
            ended < TRY_FOR + Duration::from_secs(1),
            "the sync ended its first connection after {ended:?}, past the limit"
        );
        // LiveStore retries at once, or on its backoff, whose first delay
        // is about one second.
        let again = asks[1] - asks[0];
        assert!(
            again >= TRY_FOR,
            "the sync tried again after {again:?}, within the limit"
        );
        assert!(
            again < TRY_FOR + Duration::from_secs(5),
            "the sync tried again after {again:?}, not on its backoff"
        );
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        assert!(store.store().is_some(), "the store did not stay open");
        store.shut().await.unwrap();
    });
}

#[test]
fn a_sync_over_tls() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio_tungstenite::tungstenite::error::{Error, UrlError};

    runtime().block_on(async {
        crate::sync::install_tls();
        assert!(rustls::crypto::CryptoProvider::get_default().is_some());
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut hello = [0u8; 512];
            let _ = stream.read(&mut hello).await;
            let _ = stream.write_all(b"HTTP/1.1 400 Bad Request\r\n\r\n").await;
            tokio::time::sleep(Duration::from_secs(2)).await;
        });
        let failed = tokio_tungstenite::connect_async(format!("wss://{address}/sync"))
            .await
            .expect_err("a server that speaks no TLS");
        assert!(
            !matches!(failed, Error::Url(UrlError::TlsFeatureNotEnabled)),
            "the client holds no TLS: {failed}"
        );
        match &failed {
            Error::Io(error) => assert!(
                error
                    .get_ref()
                    .is_some_and(|inner| inner.downcast_ref::<rustls::Error>().is_some()),
                "not in the TLS handshake: {error:?}"
            ),
            other => panic!("not in the TLS handshake: {other:?}"),
        }
    });
}

#[test]
fn a_token_given_and_its_upgrade_refused() {
    const TOKEN: &str = "secret-token-1";
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let server = FakeSync::serve(Answer::Refuses(401)).await;
        let tasks = TaskTracker::new();
        let tokens = Giving::new(&[TOKEN]);
        let store = synced(state.path(), scratch.path(), &server.origin, tokens, &tasks).await;
        let upgrade = server.upgrades_once(1).await.remove(0);
        assert_eq!(
            upgrade.authorization,
            Some(format!("Bearer {TOKEN}")),
            "the upgrade carried no token"
        );
        let sync = once(&store, "the refused upgrade", |sync| {
            sync.last_error
                .as_ref()
                .is_some_and(|failure| failure.words.contains("401"))
        })
        .await;
        let failure = sync.last_error.clone().unwrap();
        assert!(!failure.words.contains(TOKEN), "{failure:?}");
        if let Some(refusal) = &sync.token_refusal {
            assert!(!refusal.contains(TOKEN), "{refusal}");
        }
        let shown = format!("{:?}", store.health());
        assert!(!shown.contains(TOKEN), "{shown}");
        store.shut().await.unwrap();
    });
}

#[test]
fn a_cloud_that_refuses_the_hosts_key() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let server = FakeSync::serve(Answer::Holds).await;
        let tasks = TaskTracker::new();
        let tokens = Arc::new(Refusing::default());
        let store = synced(state.path(), scratch.path(), &server.origin, tokens, &tasks).await;
        let sync = once(&store, "the token refusal", |sync| {
            sync.token_refusal.is_some() && sync.last_error.is_some()
        })
        .await;
        let refusal = sync.token_refusal.unwrap();
        assert!(refusal.contains(STORE), "{refusal}");
        assert!(refusal.contains("`key`"), "{refusal}");
        let failure = sync.last_error.unwrap();
        assert!(failure.words.contains("`key`"), "{failure:?}");
        assert!(!sync.connected, "connected with no token");
        store.shut().await.unwrap();
    });
}

#[test]
fn a_token_ask_that_reaches_no_cloud() {
    const UNREACHED: &str = "no connection was made";
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let server = FakeSync::serve(Answer::Holds).await;
        let tasks = TaskTracker::new();
        let tokens = Failing::new(|| failed(Failure::Unreached(UNREACHED.into())));
        let store = synced(
            state.path(),
            scratch.path(),
            &server.origin,
            tokens.clone(),
            &tasks,
        )
        .await;
        // Each connection that the sync tries again asks again.
        within(|| tokens.asks() >= 2, "the second ask").await;
        let sync = once(&store, "the failed ask", |sync| sync.last_error.is_some()).await;
        assert_eq!(sync.token_refusal, None);
        let failure = sync.last_error.unwrap();
        assert!(failure.words.contains(UNREACHED), "{failure:?}");
        store.shut().await.unwrap();
    });
}

#[test]
fn a_given_token_not_due() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let server = FakeSync::serve(Answer::Closes(4401)).await;
        let tasks = TaskTracker::new();
        let tokens = Giving::new(&["token-1", "token-2"]);
        let store = given_synced(state.path(), &server.origin, tokens.clone(), &tasks).await;
        let upgrades = server.upgrades_once(2).await;
        assert_eq!(tokens.asks(), vec![(STORE.to_string(), None)]);
        assert_eq!(upgrades[0].authorization.as_deref(), Some("Bearer token-1"));
        assert_eq!(upgrades[1].authorization.as_deref(), Some("Bearer token-1"));
        store.shut().await.unwrap();
    });
}

#[test]
fn a_given_token_due() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let server = FakeSync::serve(Answer::Closes(4401)).await;
        let tasks = TaskTracker::new();
        let tokens = Ending::new(&[4, 15]);
        let store = given_synced(state.path(), &server.origin, tokens.clone(), &tasks).await;
        let upgrades = server.upgrades_once(3).await;
        assert_eq!(tokens.asks(), vec![None, Some("token-1".to_string())]);
        assert_eq!(upgrades[0].authorization.as_deref(), Some("Bearer token-1"));
        assert_eq!(upgrades[1].authorization.as_deref(), Some("Bearer token-2"));
        assert_eq!(upgrades[2].authorization.as_deref(), Some("Bearer token-2"));
        store.shut().await.unwrap();
    });
}

#[test]
fn a_given_token_of_another_store() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let server = FakeSync::serve(Answer::Holds).await;
        let tasks = TaskTracker::new();
        let tokens = Arc::new(OfAnother::default());
        let store = given_synced(state.path(), &server.origin, tokens.clone(), &tasks).await;
        within(|| tokens.asks() >= 2, "the ask of the next connection").await;
        let sync = once(&store, "the failed ask", |sync| sync.last_error.is_some()).await;
        let failure = sync.last_error.unwrap();
        assert!(failure.words.contains("notes_other"), "{failure:?}");
        assert!(failure.words.contains(STORE), "{failure:?}");
        assert!(!failure.words.contains(OfAnother::TOKEN), "{failure:?}");
        assert_eq!(sync.token_refusal, None);
        let shown = format!("{:?}", store.health());
        assert!(!shown.contains(OfAnother::TOKEN), "{shown}");
        assert_eq!(server.upgrades(), vec![], "an upgrade reached the server");
        assert!(store.store().is_some(), "the store did not stay open");
        store.shut().await.unwrap();
    });
}

#[test]
fn a_tools_source_whose_ask_the_cloud_refuses() {
    paused().block_on(async {
        let tokens = Failing::new(|| {
            failed(Failure::Refused {
                status: 401,
                refused: "unregistered".into(),
                words: "The principal is not registered.".into(),
            })
        });
        let halt = Halt::default();
        let provider = headers(
            STORE,
            Arc::new(GivenTokens::new(tokens.clone())),
            &halt,
            Memory::new(&halt),
        );
        let words = failed_connections(&provider, 3).await;
        assert_eq!(
            tokens.asks(),
            1,
            "the tool's source was asked again at once"
        );
        for words in &words {
            assert!(words.contains(STORE), "{words}");
            assert!(words.contains("`unregistered`"), "{words}");
        }
    });
}
