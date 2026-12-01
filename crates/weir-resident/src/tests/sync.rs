//! A store syncs at the Worker's sync route, each upgrade carries the
//! store's sync token, a store whose token cannot be had stays on the
//! host, and an opening waits on no network (store-sync). The sync is
//! served on 127.0.0.1 by a fake sync server, which records each upgrade
//! and closes the socket as its test says.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use time::OffsetDateTime;
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::WebSocketStream;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::{write_attachment, Origin, SyncToken};
use weir_bounded::Halt;

use super::backend::{attachment, Refusing};
use super::{note, runtime, schema};
use crate::store::{open, OpenStore, Opening};
use crate::sync::{url_of, Attached, Backend, Tokens};

/// The drive of the tests' stores.
const DRIVE: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";

/// The id of the tests' store.
const STORE: &str = "notes_7c9e6679-7425-40de-944b-e07fc1f90ae7";

/// One upgrade that the fake sync server took: its path, its query and
/// its `authorization` header.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Upgrade {
    path: String,
    query: Option<String>,
    authorization: Option<String>,
}

/// A fake sync server on 127.0.0.1: its origin, each upgrade it took, and
/// the connections it accepted.
struct FakeSync {
    origin: String,
    upgrades: Arc<Mutex<Vec<Upgrade>>>,
    connections: Arc<AtomicUsize>,
}

impl FakeSync {
    /// Serves on a free port of 127.0.0.1. Each socket it takes is closed
    /// with the code `close_with`, or held open where it is none.
    async fn serve(close_with: Option<u16>) -> FakeSync {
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
                    // The callback's type is tungstenite's, its refusal a
                    // whole HTTP answer.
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
                        Ok(response)
                    };
                    let Ok(mut socket) = tokio_tungstenite::accept_hdr_async(stream, record).await
                    else {
                        return;
                    };
                    match close_with {
                        Some(code) => {
                            let frame = CloseFrame {
                                code: CloseCode::from(code),
                                reason: "the test ends the socket".into(),
                            };
                            let _ = socket.close(Some(frame)).await;
                        }
                        None => held.lock().unwrap().push(socket),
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

    /// The upgrades taken so far.
    fn upgrades(&self) -> Vec<Upgrade> {
        self.upgrades.lock().unwrap().clone()
    }

    /// The upgrades, once it took `count` of them, within ten seconds.
    async fn upgrades_once(&self, count: usize) -> Vec<Upgrade> {
        within(|| self.upgrades().len() >= count, "the upgrades").await;
        self.upgrades()
    }
}

/// Waits until `done`, within ten seconds, else fails naming `what`.
async fn within(done: impl Fn() -> bool, what: &str) {
    tokio::time::timeout(Duration::from_secs(10), async {
        while !done() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("{what} did not come within ten seconds"));
}

/// A source of tokens that gives each of `tokens` in turn, then its last,
/// each for fifteen minutes, and records each ask's store and the token
/// it held.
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
    fn token(
        &self,
        store_id: &str,
        held: Option<SyncToken>,
        _: &Halt,
    ) -> Result<SyncToken, String> {
        let mut asks = self.asks.lock().unwrap();
        let given = self.tokens[asks.len().min(self.tokens.len() - 1)];
        asks.push((
            store_id.to_string(),
            held.map(|held| held.token().to_string()),
        ));
        let ends = OffsetDateTime::now_utc() + time::Duration::minutes(15);
        Ok(SyncToken::new(given, store_id, ends))
    }
}

/// Opens `notes_<drive>` in `state`, with a `host.toml` in `scratch` that
/// names the drive at `origin`, and `tokens`.
async fn synced(
    state: &Path,
    scratch: &Path,
    origin: &str,
    tokens: Arc<dyn Tokens>,
    tasks: &TaskTracker,
) -> OpenStore {
    let host_toml = scratch.join("host.toml");
    write_attachment(&host_toml, &attachment(origin, &[DRIVE])).unwrap();
    let mut opening = Opening::new(state, "notes", DRIVE, schema());
    opening.attached = Some(Attached { host_toml, tokens });
    open(opening, tasks, CancellationToken::new())
        .await
        .expect("the store opens")
}

#[test]
fn the_address_of_a_stores_sync() {
    let url = |origin: &str| url_of(&Origin::of_address(origin).unwrap());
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
        let server = FakeSync::serve(None).await;
        let tasks = TaskTracker::new();
        let tokens = Giving::new(&["token-1"]);
        let store = synced(state.path(), scratch.path(), &server.origin, tokens, &tasks).await;
        assert_eq!(
            store.backend(),
            &Backend::Cloud {
                origin: Origin::of_address(&server.origin).unwrap()
            }
        );
        let upgrade = server.upgrades_once(1).await.remove(0);
        assert_eq!(upgrade.path, "/sync");
        assert_eq!(
            upgrade.query.as_deref(),
            Some(format!("storeId={STORE}&transport=ws").as_str())
        );
        store.shut().await;
    });
}

#[test]
fn the_first_connection() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let server = FakeSync::serve(None).await;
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
        store.shut().await;
    });
}

#[test]
fn a_reconnection_after_the_cloud_ends_the_socket() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let server = FakeSync::serve(Some(4401)).await;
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
        store.shut().await;
    });
}

#[test]
fn a_worker_that_refuses_the_ask() {
    let (state, scratch) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    runtime().block_on(async {
        let server = FakeSync::serve(None).await;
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
        within(
            || tokens.0.load(Ordering::SeqCst) >= 2,
            "a second ask, on LiveStore's backoff",
        )
        .await;
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        assert!(store.store().is_some(), "the store did not stay open");
        assert_eq!(
            server.connections.load(Ordering::SeqCst),
            0,
            "a connection reached the server"
        );
        assert_eq!(server.upgrades(), vec![]);
        store.shut().await;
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
                origin: Origin::of_address(&origin).unwrap()
            }
        );
        store
            .commit(vec![note("note-1", "Milk.").into()])
            .await
            .unwrap();
        within(|| !tokens.asks().is_empty(), "the first ask").await;
        assert!(store.store().is_some(), "the store did not stay open");
        store.shut().await;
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
