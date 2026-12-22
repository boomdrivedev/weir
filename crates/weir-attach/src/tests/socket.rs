//! The upgrade for a host's socket: its address at the cloud's origin, and
//! the signed statement, which weir builds but never sends.

use std::path::PathBuf;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use time::OffsetDateTime;
use weir_bounded::Halt;

use super::attachment::{host_toml, ATTACHED};
use super::calls::TIME;
use super::key::{rfc_8032_key, MemoryStore};
use super::runs::awaited;
use super::statement::{example, verifies};
use super::worker::Worker;
use crate::{socket_upgrade, CallError, HostKey, KeyName, KeyStore, SocketUpgrade};

/// A host attached to the cloud at `origin`, with its `host.toml` in a
/// scratch folder and RFC 8032's first test key stored for it in memory.
struct Host {
    _scratch: tempfile::TempDir,
    path: PathBuf,
    store: MemoryStore,
}

fn host(origin: &str) -> Host {
    let scratch = tempfile::tempdir().unwrap();
    let path = host_toml(
        scratch.path(),
        &ATTACHED.replace("https://cloud.example", origin),
    );
    let store = MemoryStore::default();
    store
        .keep(&KeyName::of(&path).unwrap(), &rfc_8032_key())
        .unwrap();
    Host {
        _scratch: scratch,
        path,
        store,
    }
}

/// The upgrade for `host` at the tests' fixed time.
fn upgrade(host: &Host) -> Result<SocketUpgrade, CallError> {
    awaited(socket_upgrade(
        &example(),
        &host.path,
        &host.store,
        OffsetDateTime::from_unix_timestamp(TIME).unwrap(),
        &Halt::default(),
    ))
}

/// The four dot-separated parts of a header's statement, after the auth
/// scheme `ExampleHost`.
fn parts(authorization: &str) -> Vec<String> {
    let statement = authorization.strip_prefix("ExampleHost ").unwrap();
    let parts: Vec<String> = statement.split('.').map(str::to_string).collect();
    assert_eq!(parts.len(), 4, "{statement}");
    parts
}

#[test]
fn the_upgrade_of_an_attached_host() {
    let host = host("https://cloud.example");
    let upgrade = upgrade(&host).unwrap();
    assert_eq!(upgrade.address(), "wss://cloud.example/host/v1/connect");
    let parts = parts(upgrade.authorization());
    assert_eq!(parts[0], URL_SAFE_NO_PAD.encode(rfc_8032_key().public()));
    assert_eq!(parts[1], "1796000000");
    let nonce = URL_SAFE_NO_PAD.decode(&parts[2]).unwrap();
    assert_eq!(nonce.len(), 16);
    let mut context = b"example.v1 connect".to_vec();
    for field in [
        "https://cloud.example".as_bytes(),
        &rfc_8032_key().public(),
        b"1796000000",
        &nonce,
    ] {
        context.push(0);
        context.extend_from_slice(field);
    }
    assert!(
        verifies(&parts[3], &context),
        "the signature does not verify over the connect's context"
    );
}

#[test]
fn the_upgrade_of_a_cloud_on_this_machine() {
    let host = host("http://localhost:8787");
    let upgrade = upgrade(&host).unwrap();
    assert_eq!(upgrade.address(), "ws://localhost:8787/host/v1/connect");
}

#[test]
fn two_upgrades() {
    let host = host("https://cloud.example");
    let (one, two) = (upgrade(&host).unwrap(), upgrade(&host).unwrap());
    let (one, two) = (parts(one.authorization()), parts(two.authorization()));
    assert_eq!(one[1], two[1]);
    assert_ne!(one[2], two[2]);
}

#[test]
fn an_upgrade_given_sends_nothing() {
    let worker = Worker::start(Vec::new());
    let host = host(&worker.origin);
    let upgrade = upgrade(&host).unwrap();
    assert_eq!(
        upgrade.address(),
        format!(
            "ws://{}/host/v1/connect",
            worker.origin.strip_prefix("http://").unwrap()
        )
    );
    std::thread::sleep(std::time::Duration::from_millis(50));
    assert_eq!(worker.connections(), 0, "a connection reached the server");
}

#[test]
fn an_upgrade_of_a_host_not_attached() {
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("host.toml");
    let error = awaited(socket_upgrade(
        &example(),
        &path,
        &MemoryStore::default(),
        OffsetDateTime::from_unix_timestamp(TIME).unwrap(),
        &Halt::default(),
    ))
    .unwrap_err();
    assert!(matches!(error, CallError::NotAttached(_)), "{error:?}");
    assert!(
        error.to_string().contains("the host is not attached"),
        "{error}"
    );
}

#[test]
fn an_upgrades_debug_form() {
    let host = host("https://cloud.example");
    let upgrade = upgrade(&host).unwrap();
    let debug = format!("{upgrade:?}");
    assert!(
        debug.contains("wss://cloud.example/host/v1/connect"),
        "{debug}"
    );
    assert!(!debug.contains(upgrade.authorization()), "{debug}");
    assert!(!debug.contains("ExampleHost"), "{debug}");
    for part in parts(upgrade.authorization()) {
        assert!(!debug.contains(&part), "{debug} holds {part}");
    }
}

#[test]
fn a_refused_upgrades_error() {
    let host = host("https://cloud.example");
    let other = HostKey::make().unwrap();
    host.store
        .keep(&KeyName::of(&host.path).unwrap(), &other)
        .unwrap();
    let error = upgrade(&host).unwrap_err();
    assert!(matches!(error, CallError::Key(_)), "{error:?}");
    for words in [error.to_string(), format!("{error:?}")] {
        for secret in [other.secret_hex(), rfc_8032_key().secret_hex()] {
            assert!(!words.contains(secret.as_str()), "{words}");
            assert!(!words.contains(&secret[..16]), "{words}");
        }
        assert!(!words.contains("ExampleHost"), "{words}");
    }
}
