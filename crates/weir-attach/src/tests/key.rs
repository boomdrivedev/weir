//! The host's key, its id, the name it is stored under, and which key an
//! attach and a call use.

use std::collections::BTreeMap;
use std::future::Future;
use std::path::Path;
use std::pin::Pin;
use std::sync::Mutex;

use weir_bounded::Halt;

use super::attachment::attached;
use super::runs::{awaited, read};
use crate::{key_for_attach, key_of, HostKey, KeyError, KeyName, KeyStore};

/// The private half of RFC 8032's first test key: a published test vector
/// that belongs to no real host.
pub(crate) const RFC_8032_SECRET: [u8; 32] = [
    0x9d, 0x61, 0xb1, 0x9d, 0xef, 0xfd, 0x5a, 0x60, 0xba, 0x84, 0x4a, 0xf4, 0x92, 0xec, 0x2c, 0xc4,
    0x44, 0x49, 0xc5, 0x69, 0x7b, 0x32, 0x69, 0x19, 0x70, 0x3b, 0xac, 0x03, 0x1c, 0xae, 0x7f, 0x60,
];

/// RFC 8032's first test key.
pub(crate) fn rfc_8032_key() -> HostKey {
    HostKey::from_bytes(&RFC_8032_SECRET)
}

#[test]
fn the_id_of_a_known_key() {
    let key = rfc_8032_key();
    assert_eq!(
        key.public()[..4],
        [0xd7, 0x5a, 0x98, 0x01],
        "the public half of RFC 8032's first test key"
    );
    assert_eq!(key.id(), "hst-21fe31dfa154a261626bf854046fd227");
}

#[test]
fn two_keys_made() {
    let (one, two) = (HostKey::make().unwrap(), HostKey::make().unwrap());
    assert_ne!(one.public(), two.public());
    assert_ne!(one.id(), two.id());
}

#[test]
fn a_keys_debug_form() {
    use base64::Engine;
    let key = rfc_8032_key();
    let debug = format!("{key:?}");
    assert!(
        debug.contains("hst-21fe31dfa154a261626bf854046fd227"),
        "{debug}"
    );
    let hex: String = RFC_8032_SECRET.iter().map(|b| format!("{b:02x}")).collect();
    let encodings = [
        hex.clone(),
        hex.to_uppercase(),
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(RFC_8032_SECRET),
        base64::engine::general_purpose::STANDARD.encode(RFC_8032_SECRET),
        format!("{:?}", RFC_8032_SECRET),
        RFC_8032_SECRET[..8]
            .iter()
            .map(u8::to_string)
            .collect::<Vec<_>>()
            .join(", "),
    ];
    for encoding in encodings {
        assert!(!debug.contains(&encoding), "{debug} holds {encoding}");
    }
    assert!(!debug.contains(&hex[..16]), "{debug}");
}

#[test]
fn the_account_of_a_path() {
    let name = KeyName::of(Path::new("/Users/example/.config/attach/host.toml")).unwrap();
    assert_eq!(
        name.account(),
        "453ff9fd258fac04eb4e39410d954cb68ffc7ad7b168eb9f941e2a32aacdb405"
    );
    assert_eq!(name.service(), "weir-attach");
}

#[test]
fn a_relative_path() {
    let error = KeyName::of(Path::new("host.toml")).unwrap_err();
    assert_eq!(error, KeyError::RelativePath("host.toml".into()));
    assert!(error.to_string().contains("host.toml"), "{error}");
}

/// An in-memory key store, keyed by each name's account, its keys behind
/// a `Mutex`, as a key store is `Send` and `Sync`.
#[derive(Default)]
pub(crate) struct MemoryStore(Mutex<BTreeMap<String, HostKey>>);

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

/// A store that accepts a key without error but then returns whatever it
/// was set up to return.
struct LyingStore(Option<HostKey>);

impl KeyStore for LyingStore {
    fn keep(&self, _: &KeyName, _: &HostKey) -> Result<(), KeyError> {
        Ok(())
    }

    fn read<'a>(
        &'a self,
        _: &'a KeyName,
        _: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<Option<HostKey>, KeyError>> + Send + 'a>> {
        Box::pin(std::future::ready(Ok(self.0.clone())))
    }
}

/// The path of a `host.toml` in a scratch folder.
fn path_in(scratch: &tempfile::TempDir) -> std::path::PathBuf {
    scratch.path().join("host.toml")
}

#[test]
fn a_host_whose_host_toml_was_lost() {
    let scratch = tempfile::tempdir().unwrap();
    let path = path_in(&scratch);
    let store = MemoryStore::default();
    let first = awaited(key_for_attach(&path, &store, false, &Halt::default())).unwrap();
    assert!(!path.exists());
    let again = awaited(key_for_attach(&path, &store, false, &Halt::default())).unwrap();
    assert_eq!(again.id(), first.id());
}

#[test]
fn a_new_key_asked_for() {
    let scratch = tempfile::tempdir().unwrap();
    let path = path_in(&scratch);
    let store = MemoryStore::default();
    let old = awaited(key_for_attach(&path, &store, false, &Halt::default())).unwrap();
    let new = awaited(key_for_attach(&path, &store, true, &Halt::default())).unwrap();
    assert_ne!(new.id(), old.id());
    let name = KeyName::of(&path).unwrap();
    assert_eq!(read(&store, &name).unwrap(), Some(new));
}

#[test]
fn a_store_that_does_not_give_the_key_back() {
    let scratch = tempfile::tempdir().unwrap();
    let path = path_in(&scratch);
    for store in [LyingStore(None), LyingStore(Some(rfc_8032_key()))] {
        let new = store.0.is_some();
        let error = awaited(key_for_attach(&path, &store, new, &Halt::default())).unwrap_err();
        assert_eq!(error, KeyError::NotGivenBack(path.clone()));
        assert!(error.to_string().contains("credential store"), "{error}");
    }
}

#[test]
fn a_key_of_another_host() {
    let scratch = tempfile::tempdir().unwrap();
    let path = path_in(&scratch);
    let store = MemoryStore::default();
    let attachment = attached();
    assert_eq!(
        awaited(key_of(&path, &attachment, &store, &Halt::default())).unwrap_err(),
        KeyError::NoneKept(path.clone())
    );
    let other = HostKey::make().unwrap();
    store.keep(&KeyName::of(&path).unwrap(), &other).unwrap();
    let error = awaited(key_of(&path, &attachment, &store, &Halt::default())).unwrap_err();
    assert_eq!(
        error,
        KeyError::AnotherHost {
            path: path.clone(),
            found: other.id(),
            host_id: "hst-21fe31dfa154a261626bf854046fd227".into(),
        }
    );
    let words = error.to_string();
    assert!(words.contains(&path.display().to_string()) && words.contains(&other.id()));
    store
        .keep(&KeyName::of(&path).unwrap(), &rfc_8032_key())
        .unwrap();
    assert_eq!(
        awaited(key_of(&path, &attachment, &store, &Halt::default())).unwrap(),
        rfc_8032_key()
    );
}
