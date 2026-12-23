//! The crate against the real Worker, run in the cloud's local stage from
//! a checkout of the cloud by `cloud.sh`, which the task `attach:cloud`
//! runs. It covers the calls, and the host's socket, which the test opens
//! with its own WebSocket client using weir's upgrade, since weir opens
//! no socket. Every test is ignored unless run by name. Each reads the
//! Worker's origin from `WEIR_ATTACH_ORIGIN`, and the statement prefix and
//! auth scheme from `WEIR_ATTACH_WORD` and `WEIR_ATTACH_SCHEME`, so the
//! test names no tool. Each test takes a drive of its own from
//! `WEIR_ATTACH_DRIVES`, those that `cloud.sh` had made on the stage, and
//! the local stage's stand-in member creates each attach code through the
//! Worker's own routes. The host's key
//! is kept in an in-memory store, so the run needs no credential and
//! touches no keychain. Each test awaits the calls on a tokio runtime of
//! its own, as a tool does.

use std::collections::BTreeMap;
use std::future::Future;
use std::io;
use std::net::{TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use serde_json::{json, Value};
use time::OffsetDateTime;
use tungstenite::client::IntoClientRequest;
use tungstenite::handshake::client::Response;
use tungstenite::http::header::{AUTHORIZATION, SEC_WEBSOCKET_PROTOCOL};
use tungstenite::http::HeaderValue;
use tungstenite::{HandshakeError, WebSocket};
use weir_attach::{
    attach, forge_token, key_for_attach, socket_upgrade, sync_token, write_attachment, Attachment,
    CallError, CallLabels, Failure, HostKey, KeyError, KeyName, KeyStore, SyncToken,
};
use weir_bounded::{Halt, TRY_FOR};

/// An in-memory key store, keyed by each name's account, its keys behind
/// a `Mutex`, as a key store is `Send` and `Sync`.
#[derive(Default)]
struct MemoryStore(Mutex<BTreeMap<String, HostKey>>);

impl KeyStore for MemoryStore {
    fn keep(&self, name: &KeyName, key: &HostKey) -> Result<(), KeyError> {
        self.0
            .lock()
            .unwrap()
            .insert(name.account().to_string(), key.clone());
        Ok(())
    }

    fn read<'a>(
        &'a self,
        name: &'a KeyName,
        _: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<Option<HostKey>, KeyError>> + Send + 'a>> {
        Box::pin(std::future::ready(Ok(self
            .0
            .lock()
            .unwrap()
            .get(name.account())
            .cloned())))
    }
}

/// The value of the environment variable `name`, which `cloud.sh` sets.
fn given(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set: cloud.sh sets it"))
}

/// The Worker's origin.
fn origin() -> String {
    given("WEIR_ATTACH_ORIGIN")
}

/// The call labels: the statement prefix and the auth scheme.
fn labels() -> CallLabels {
    CallLabels::new(&given("WEIR_ATTACH_WORD"), &given("WEIR_ATTACH_SCHEME")).unwrap()
}

/// A random version 4 UUID, used as a message id and as a drive that no
/// account has.
fn uuid() -> String {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).unwrap();
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    format!(
        "{}-{}-{}-{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..]
    )
}

/// The next drive of those that `cloud.sh` had made on the stage, by its
/// id, so no two tests share a drive.
fn drive() -> String {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let made = given("WEIR_ATTACH_DRIVES");
    let next = NEXT.fetch_add(1, Ordering::Relaxed);
    made.split_whitespace()
        .nth(next)
        .unwrap_or_else(|| panic!("the stage has no drive {} for this test", next + 1))
        .to_string()
}

/// The body of `response`, which must have the status `status`.
async fn body_of(response: reqwest::Response, status: u16) -> Value {
    assert_eq!(response.status().as_u16(), status, "{}", response.url());
    serde_json::from_slice(&response.bytes().await.unwrap()).unwrap()
}

/// An attach code that the stand-in member takes for their first account,
/// through the Worker's own routes, as their page would.
async fn code() -> String {
    // The test's own client, with no proxy, over rustls on ring, which it
    // installs as the process's provider where none is.
    let _ = rustls::crypto::ring::default_provider().install_default();
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    let origin = origin();
    let listed = client
        .get(format!("{origin}/session/accounts"))
        .header("origin", &origin)
        .send()
        .await
        .unwrap();
    let listed = body_of(listed, 200).await;
    let account = listed["accounts"][0]["id"].as_str().unwrap();
    let issued = client
        .post(format!("{origin}/api/accounts/{account}/attach-codes"))
        .header("content-type", "application/json")
        .header("origin", &origin)
        .body(json!({"messageId": uuid()}).to_string())
        .send()
        .await
        .unwrap();
    let issued = body_of(issued, 201).await;
    issued["code"].as_str().unwrap().to_string()
}

/// A host attached with a code from the member, with its `host.toml`
/// written in a scratch folder and its key stored in memory.
struct Host {
    _scratch: tempfile::TempDir,
    path: PathBuf,
    store: MemoryStore,
    key: HostKey,
    code: String,
    drive: String,
    attachment: Attachment,
}

async fn attached_host() -> Host {
    let (drive, code) = (drive(), code().await);
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("host.toml");
    let store = MemoryStore::default();
    let key = key_for_attach(&path, &store, false, &Halt::default())
        .await
        .unwrap();
    let attachment = attach(
        &labels(),
        &origin(),
        &code,
        &key,
        "studio",
        &Halt::default(),
    )
    .await
    .unwrap();
    write_attachment(&path, &attachment).unwrap();
    Host {
        _scratch: scratch,
        path,
        store,
        key,
        code,
        drive,
        attachment,
    }
}

/// Asks for a sync token for `store_id` for `host`, passing `held` as the
/// token already held.
async fn token(
    host: &Host,
    store_id: &str,
    held: Option<SyncToken>,
) -> Result<SyncToken, CallError> {
    sync_token(
        &labels(),
        &host.path,
        &host.store,
        store_id,
        held,
        OffsetDateTime::now_utc(),
        &Halt::default(),
    )
    .await
}

/// The name of the check that refused the call. The call must have been
/// refused.
fn refused(error: &CallError) -> &str {
    match error.failure() {
        Some(Failure::Refused { refused, .. }) => refused,
        _ => panic!("not refused: {error}"),
    }
}

/// Opens a socket at `address` with the header `authorization`, using the
/// test's WebSocket client over a TCP stream whose connect, reads and
/// writes each time out at `TRY_FOR`.
fn open(
    address: &str,
    authorization: &str,
) -> Result<(WebSocket<TcpStream>, Response), tungstenite::Error> {
    let mut request = address.into_client_request()?;
    request.headers_mut().insert(
        AUTHORIZATION,
        HeaderValue::from_str(authorization).expect("a header's value"),
    );
    let host = request.uri().host().expect("a host").to_string();
    let port = request.uri().port_u16().unwrap_or(80);
    let host = host.trim_start_matches('[').trim_end_matches(']');
    let mut refused = io::Error::new(io::ErrorKind::NotFound, format!("{host} names no address"));
    let mut connected = None;
    for at in (host, port).to_socket_addrs()? {
        match TcpStream::connect_timeout(&at, TRY_FOR) {
            Ok(stream) => {
                connected = Some(stream);
                break;
            }
            Err(error) => refused = error,
        }
    }
    let stream = connected.ok_or(refused)?;
    stream.set_read_timeout(Some(TRY_FOR))?;
    stream.set_write_timeout(Some(TRY_FOR))?;
    tungstenite::client::client(request, stream).map_err(|error| match error {
        HandshakeError::Failure(error) => error,
        HandshakeError::Interrupted(_) => tungstenite::Error::Io(io::Error::new(
            io::ErrorKind::TimedOut,
            format!("the upgrade passed the family's limit, {TRY_FOR:?}"),
        )),
    })
}

#[tokio::test]
#[ignore = "needs the cloud in its local stage: cloud.sh runs it"]
async fn a_socket_opened_on_the_upgrade() {
    let host = attached_host().await;
    let upgrade = socket_upgrade(
        &labels(),
        &host.path,
        &host.store,
        OffsetDateTime::now_utc(),
        &Halt::default(),
    )
    .await
    .unwrap();
    assert_eq!(
        upgrade.address(),
        format!("{}/host/v1/connect", origin().replacen("http", "ws", 1))
    );
    let (mut socket, answer) = open(upgrade.address(), upgrade.authorization()).unwrap();
    assert_eq!(answer.status(), 101);
    assert!(
        answer.headers().get(SEC_WEBSOCKET_PROTOCOL).is_none(),
        "the socket opened with a subprotocol: {:?}",
        answer.headers()
    );
    match open(upgrade.address(), upgrade.authorization()) {
        Err(tungstenite::Error::Http(answer)) => {
            assert_eq!(answer.status(), 401);
            let body: Value =
                serde_json::from_slice(answer.body().as_deref().unwrap_or_default()).unwrap();
            assert_eq!(body["refused"], "statement", "{body}");
        }
        Err(error) => panic!("the statement sent again was not refused 401: {error}"),
        Ok(_) => panic!("a socket opened on the statement sent again"),
    }
    socket.close(None).unwrap();
    while socket.read().is_ok() {}
}

#[tokio::test]
#[ignore = "needs the cloud in its local stage: cloud.sh runs it"]
async fn attached_given_and_renewed() {
    let host = attached_host().await;
    assert_eq!(host.attachment.host_id, host.key.id());
    assert!(
        host.attachment
            .drives
            .iter()
            .any(|drive| drive.id == host.drive),
        "the attach does not name the member's drive"
    );
    let store_id = format!("test_{}", host.drive);
    let first = token(&host, &store_id, None).await.unwrap();
    assert_eq!(first.store(), store_id);
    let left = first.ends() - OffsetDateTime::now_utc();
    assert!(
        left > time::Duration::minutes(14) && left <= time::Duration::minutes(16),
        "{left}"
    );
    let second = token(&host, &store_id, Some(first.clone())).await.unwrap();
    assert_eq!(second, first, "the held token was not given back");
    let due = SyncToken::new(
        first.token(),
        first.store(),
        OffsetDateTime::now_utc() + time::Duration::minutes(4),
    );
    let third = token(&host, &store_id, Some(due)).await.unwrap();
    assert_eq!(third.store(), store_id);
    assert_ne!(third.token(), first.token(), "no new token was given");
}

#[tokio::test]
#[ignore = "needs the cloud in its local stage: cloud.sh runs it"]
async fn an_attach_resent() {
    let host = attached_host().await;
    let again = attach(
        &labels(),
        &origin(),
        &host.code,
        &host.key,
        "studio",
        &Halt::default(),
    )
    .await
    .unwrap();
    assert_eq!(again.host_id, host.attachment.host_id);
}

#[tokio::test]
#[ignore = "needs the cloud in its local stage: cloud.sh runs it"]
async fn a_store_of_no_drive_of_the_account() {
    let host = attached_host().await;
    let error = token(&host, &format!("test_{}", uuid()), None)
        .await
        .unwrap_err();
    assert_eq!(refused(&error), "store", "{error}");
}

#[tokio::test]
#[ignore = "needs the cloud in its local stage: cloud.sh runs it"]
async fn a_forge_tokens_statement_taken() {
    let host = attached_host().await;
    let error = forge_token(
        &labels(),
        &host.path,
        &host.store,
        "example/app",
        OffsetDateTime::now_utc(),
        &Halt::default(),
    )
    .await
    .unwrap_err();
    assert_eq!(refused(&error), "unregistered", "{error}");
}
