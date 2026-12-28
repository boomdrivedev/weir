//! A host's registry statement: the key and the origin that it is for, how
//! an ask for one is refused, and what its words hold.

use std::path::{Path, PathBuf};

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
use crate::{
    registry_statement, CallError, HostKey, KeyError, KeyName, KeyStore, Origin, RegistryStatement,
};

/// The origin that the tests ask a statement for, which no `host.toml` of
/// theirs names.
const PACKAGES: &str = "https://packages.example";

/// Asks for the statement of the `host.toml` at `path` for [`PACKAGES`] at
/// the tests' fixed time.
fn ask(path: &Path, store: &MemoryStore) -> Result<RegistryStatement, CallError> {
    awaited(registry_statement(
        &example(),
        path,
        store,
        &Origin::read(PACKAGES).unwrap(),
        OffsetDateTime::from_unix_timestamp(TIME).unwrap(),
        &Halt::default(),
    ))
}

/// Writes a `host.toml` in the new folder `name` of `scratch` that attaches
/// the host of `key` to the cloud at `origin`, and gives its path.
pub(super) fn attached(scratch: &Path, name: &str, key: &HostKey, origin: &str) -> PathBuf {
    let folder = scratch.join(name);
    std::fs::create_dir(&folder).unwrap();
    let text = ATTACHED
        .replace(&rfc_8032_key().id(), &key.id())
        .replace("https://cloud.example", origin);
    host_toml(&folder, &text)
}

/// Keeps `key` in `store` for the `host.toml` at `path`.
pub(super) fn keep(store: &MemoryStore, path: &Path, key: &HostKey) {
    store.keep(&KeyName::of(path).unwrap(), key).unwrap();
}

/// The four dot-separated parts of a statement: `host`, the key, the time
/// and the signature.
fn parts(statement: &RegistryStatement) -> Vec<String> {
    let parts: Vec<String> = statement.as_str().split('.').map(str::to_string).collect();
    assert_eq!(parts.len(), 4, "{statement:?}");
    assert_eq!(parts[0], "host");
    parts
}

#[test]
fn an_origin_that_is_not_the_files() {
    let worker = Worker::start(Vec::new());
    let scratch = tempfile::tempdir().unwrap();
    let path = attached(scratch.path(), "one", &rfc_8032_key(), &worker.origin);
    let store = MemoryStore::default();
    keep(&store, &path, &rfc_8032_key());
    let statement = ask(&path, &store).unwrap();
    assert_eq!(statement.origin().as_str(), PACKAGES);
    assert_eq!(statement.time(), TIME);
    let parts = parts(&statement);
    assert_eq!(parts[1], URL_SAFE_NO_PAD.encode(rfc_8032_key().public()));
    assert_eq!(parts[2], "1796000000");
    let mut context = b"example.v1 registry".to_vec();
    for field in [PACKAGES.as_bytes(), &rfc_8032_key().public(), b"1796000000"] {
        context.push(0);
        context.extend_from_slice(field);
    }
    assert!(
        verifies(&parts[3], &context),
        "the signature does not verify over the context of the origin given"
    );
    std::thread::sleep(std::time::Duration::from_millis(50));
    assert_eq!(worker.connections(), 0, "a connection reached the server");
}

#[test]
fn a_host_attached_to_two_accounts() {
    let scratch = tempfile::tempdir().unwrap();
    let store = MemoryStore::default();
    let keys = [HostKey::make().unwrap(), HostKey::make().unwrap()];
    let paths: Vec<PathBuf> = ["one", "two"]
        .into_iter()
        .zip(&keys)
        .map(|(name, key)| {
            let path = attached(scratch.path(), name, key, "https://cloud.example");
            keep(&store, &path, key);
            path
        })
        .collect();
    for (path, key) in paths.iter().zip(&keys) {
        let statement = ask(path, &store).unwrap();
        assert_eq!(
            parts(&statement)[1],
            URL_SAFE_NO_PAD.encode(key.public()),
            "the statement of {} holds another file's key",
            path.display()
        );
    }
}

#[test]
fn a_host_that_is_not_attached() {
    let scratch = tempfile::tempdir().unwrap();
    let error = ask(&scratch.path().join("host.toml"), &MemoryStore::default()).unwrap_err();
    assert!(matches!(error, CallError::NotAttached(_)), "{error:?}");
    assert!(
        error.to_string().contains("the host is not attached"),
        "{error}"
    );
}

#[test]
fn no_key_kept_and_another_hosts_key() {
    let scratch = tempfile::tempdir().unwrap();
    let store = MemoryStore::default();
    let none = attached(
        scratch.path(),
        "none",
        &rfc_8032_key(),
        "https://cloud.example",
    );
    let other = attached(
        scratch.path(),
        "other",
        &rfc_8032_key(),
        "https://cloud.example",
    );
    keep(&store, &other, &HostKey::make().unwrap());
    let error = ask(&none, &store).unwrap_err();
    assert!(
        matches!(error, CallError::Key(KeyError::NoneKept(_))),
        "{error:?}"
    );
    assert!(
        error.to_string().contains(&none.display().to_string()),
        "{error}"
    );
    let error = ask(&other, &store).unwrap_err();
    assert!(
        matches!(error, CallError::Key(KeyError::AnotherHost { .. })),
        "{error:?}"
    );
    assert!(
        error.to_string().contains(&other.display().to_string()),
        "{error}"
    );
}

#[test]
fn a_registry_statements_debug_form() {
    let scratch = tempfile::tempdir().unwrap();
    let store = MemoryStore::default();
    let path = attached(
        scratch.path(),
        "one",
        &rfc_8032_key(),
        "https://cloud.example",
    );
    keep(&store, &path, &rfc_8032_key());
    let statement = ask(&path, &store).unwrap();
    let debug = format!("{statement:?}");
    assert!(debug.contains(PACKAGES), "{debug}");
    assert!(debug.contains("1796000000"), "{debug}");
    let parts = parts(&statement);
    for credential in [&parts[1], &parts[3]] {
        for part in credential.as_bytes().chunks(8) {
            let part = std::str::from_utf8(part).unwrap();
            if part.len() == 8 {
                assert!(!debug.contains(part), "{debug} holds {part}");
            }
        }
    }
}

#[test]
fn a_refused_asks_error() {
    let scratch = tempfile::tempdir().unwrap();
    let store = MemoryStore::default();
    let path = attached(
        scratch.path(),
        "one",
        &rfc_8032_key(),
        "https://cloud.example",
    );
    let other = HostKey::make().unwrap();
    keep(&store, &path, &other);
    let error = ask(&path, &store).unwrap_err();
    for words in [error.to_string(), format!("{error:?}")] {
        for key in [&other, &rfc_8032_key()] {
            assert!(!words.contains(&key.secret_hex()[..16]), "{words}");
            let public = URL_SAFE_NO_PAD.encode(key.public());
            assert!(!words.contains(&public), "{words}");
        }
        assert!(!words.contains("1796000000"), "{words}");
    }
}
