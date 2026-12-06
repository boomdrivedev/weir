//! The crate against the cloud's Worker, served in its local stage from a
//! checkout of the cloud by `cloud.sh`, which `attach:cloud` runs: its
//! calls, and the host's socket, opened on weir's upgrade by the test's
//! own WebSocket client, since weir opens none. Each
//! test is ignored unless named, and reads the Worker's origin
//! from `WEIR_ATTACH_ORIGIN` and the calls' word and scheme from
//! `WEIR_ATTACH_WORD` and `WEIR_ATTACH_SCHEME`, so the test names no tool.
//! The stage's stand-in member makes a drive and takes an attach code
//! through the Worker's own routes, and the host's key is kept in a store
//! in memory, so the run needs no credential and touches no keychain.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io;
use std::net::{TcpStream, ToSocketAddrs};
use std::path::PathBuf;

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

/// A store in memory: each key by its name's account.
#[derive(Default)]
struct MemoryStore(RefCell<BTreeMap<String, HostKey>>);

impl KeyStore for MemoryStore {
    fn keep(&self, name: &KeyName, key: &HostKey) -> Result<(), KeyError> {
        self.0
            .borrow_mut()
            .insert(name.account().to_string(), key.clone());
        Ok(())
    }

    fn read(&self, name: &KeyName) -> Result<Option<HostKey>, KeyError> {
        Ok(self.0.borrow().get(name.account()).cloned())
    }
}

/// The value of the environment's `name`, which `cloud.sh` sets.
fn given(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set: cloud.sh sets it"))
}

/// The Worker's origin.
fn origin() -> String {
    given("WEIR_ATTACH_ORIGIN")
}

/// The calls' word and scheme.
fn labels() -> CallLabels {
    CallLabels::new(&given("WEIR_ATTACH_WORD"), &given("WEIR_ATTACH_SCHEME")).unwrap()
}

/// A random UUID of version 4, for a message's id and a drive no account
/// holds.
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

/// A request of the stand-in member's page to the Worker's own route
/// `path`, from its origin, which must answer 201.
fn as_member(path: &str, body: Value) -> Value {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .proxy(None)
        .build()
        .into();
    let origin = origin();
    let mut response = agent
        .post(&format!("{origin}{path}"))
        .header("content-type", "application/json")
        .header("origin", &origin)
        .send(body.to_string().as_bytes())
        .unwrap();
    let status = response.status().as_u16();
    let text = response.body_mut().read_to_string().unwrap();
    assert_eq!(status, 201, "{path} answered {status}");
    serde_json::from_str(&text).unwrap()
}

/// A drive the member makes, by its id, and an attach code the member
/// takes.
fn drive_and_code() -> (String, String) {
    let made = as_member(
        "/api/account/drives",
        json!({"messageId": uuid(), "name": "atlas"}),
    );
    let issued = as_member("/api/account/attach-codes", json!({"messageId": uuid()}));
    let drive = made["drive"].as_str().unwrap().to_string();
    let code = issued["code"].as_str().unwrap().to_string();
    (drive, code)
}

/// A host attached by a code the member took, its `host.toml` written in
/// a scratch folder and its key kept in memory.
struct Host {
    _scratch: tempfile::TempDir,
    path: PathBuf,
    store: MemoryStore,
    key: HostKey,
    code: String,
    drive: String,
    attachment: Attachment,
}

fn attached_host() -> Host {
    let (drive, code) = drive_and_code();
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("host.toml");
    let store = MemoryStore::default();
    let key = key_for_attach(&path, &store, false).unwrap();
    let attachment = attach(
        &labels(),
        &origin(),
        &code,
        &key,
        "studio",
        &Halt::default(),
    )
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

/// Asks for a sync token of `store_id` for `host`, holding `held`.
fn token(host: &Host, store_id: &str, held: Option<SyncToken>) -> Result<SyncToken, CallError> {
    sync_token(
        &labels(),
        &host.path,
        &host.store,
        store_id,
        held,
        OffsetDateTime::now_utc(),
        &Halt::default(),
    )
}

/// The check that refused a call, which must have been refused.
fn refused(error: &CallError) -> &str {
    match error.failure() {
        Some(Failure::Refused { refused, .. }) => refused,
        _ => panic!("not refused: {error}"),
    }
}

/// Opens a socket at `address` with the header `authorization`, by the
/// test's WebSocket client, over a TCP stream whose connect, reads and
/// writes each stop at the family's limit, `TRY_FOR`.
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

#[test]
#[ignore = "needs the cloud in its local stage: cloud.sh runs it"]
fn a_socket_opened_on_the_upgrade() {
    let host = attached_host();
    let upgrade = socket_upgrade(
        &labels(),
        &host.path,
        &host.store,
        OffsetDateTime::now_utc(),
    )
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

#[test]
#[ignore = "needs the cloud in its local stage: cloud.sh runs it"]
fn attached_given_and_renewed() {
    let host = attached_host();
    assert_eq!(host.attachment.host_id, host.key.id());
    assert!(
        host.attachment
            .drives
            .iter()
            .any(|drive| drive.id == host.drive),
        "the attach does not name the member's drive"
    );
    let store_id = format!("test_{}", host.drive);
    let first = token(&host, &store_id, None).unwrap();
    assert_eq!(first.store(), store_id);
    let left = first.ends() - OffsetDateTime::now_utc();
    assert!(
        left > time::Duration::minutes(14) && left <= time::Duration::minutes(16),
        "{left}"
    );
    let second = token(&host, &store_id, Some(first.clone())).unwrap();
    assert_eq!(second, first, "the held token was not given back");
    let due = SyncToken::new(
        first.token(),
        first.store(),
        OffsetDateTime::now_utc() + time::Duration::minutes(4),
    );
    let third = token(&host, &store_id, Some(due)).unwrap();
    assert_eq!(third.store(), store_id);
    assert_ne!(third.token(), first.token(), "no new token was given");
}

#[test]
#[ignore = "needs the cloud in its local stage: cloud.sh runs it"]
fn an_attach_resent() {
    let host = attached_host();
    let again = attach(
        &labels(),
        &origin(),
        &host.code,
        &host.key,
        "studio",
        &Halt::default(),
    )
    .unwrap();
    assert_eq!(again.host_id, host.attachment.host_id);
}

#[test]
#[ignore = "needs the cloud in its local stage: cloud.sh runs it"]
fn a_store_of_no_drive_of_the_account() {
    let host = attached_host();
    let error = token(&host, &format!("test_{}", uuid()), None).unwrap_err();
    assert_eq!(refused(&error), "store", "{error}");
}

#[test]
#[ignore = "needs the cloud in its local stage: cloud.sh runs it"]
fn a_forge_tokens_statement_taken() {
    let host = attached_host();
    let error = forge_token(
        &labels(),
        &host.path,
        &host.store,
        "example/app",
        OffsetDateTime::now_utc(),
        &Halt::default(),
    )
    .unwrap_err();
    assert_eq!(refused(&error), "unregistered", "{error}");
}
