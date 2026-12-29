//! A tool's secret is named by its tool's folder, its tool and its name,
//! holds 1 to 2048 bytes, and no word of weir's holds a byte of one
//! (weir-attach-keeps-a-tools-secret-under-its-folder-its-tool-and-its-name,
//! no-record-of-weirs-holds-a-secret). Each test's secret is fixed bytes
//! that are no credential, or random bytes (no-credential-in-the-repository).

use std::future::{ready, Future};
use std::path::Path;
use std::pin::Pin;

use base64::Engine;
use weir_bounded::Halt;

use super::runs::{awaited, TestRuns};
use crate::{
    keep_secret_and_read_back, secret_store_for, KeyError, NamePart, Secret, SecretName,
    SecretStore, KEY_READ_FOR, MOST_SECRET_BYTES,
};

/// The folder of the tool `example` that the spec's scenarios name.
pub(crate) const FOLDER: &str = "/Users/example/.config/example";

/// Fixed bytes that are no credential.
pub(crate) const NO_CREDENTIAL: &[u8] = b"no credential: a test's fixed bytes";

/// The secret `sign-in` of the tool `example` in `folder`.
pub(crate) fn sign_in(folder: &Path) -> SecretName {
    SecretName::of(folder, "example", "sign-in").unwrap()
}

/// Keeps `secret` under `name` in `store`, with a halt never set.
pub(crate) fn kept(
    store: &dyn SecretStore,
    name: &SecretName,
    secret: &Secret,
) -> Result<(), KeyError> {
    awaited(store.keep_secret(name, secret, &Halt::default()))
}

/// The secret that `store` keeps under `name`, read with a halt never set.
pub(crate) fn given(
    store: &dyn SecretStore,
    name: &SecretName,
) -> Result<Option<Secret>, KeyError> {
    awaited(store.read_secret(name, &Halt::default()))
}

/// Keeps `secret` under `name` in `store` and reads it back, with a halt
/// never set.
pub(crate) fn proven(
    store: &dyn SecretStore,
    name: &SecretName,
    secret: &Secret,
) -> Result<(), KeyError> {
    let halt = Halt::default();
    awaited(keep_secret_and_read_back(name, secret, store, &halt))
}

/// A secret of 2048 bytes that holds every byte value.
pub(crate) fn largest() -> Secret {
    let bytes: Vec<u8> = (0..MOST_SECRET_BYTES).map(|at| (at % 256) as u8).collect();
    Secret::new(bytes).unwrap()
}

/// A secret of `length` random bytes.
pub(crate) fn random(length: usize) -> Secret {
    let mut bytes = vec![0u8; length];
    getrandom::fill(&mut bytes).unwrap();
    Secret::new(bytes).unwrap()
}

/// The forms in which `bytes` could stand in a text: as lowercase and
/// uppercase hex, standard and URL-safe base64, and Rust's debug form.
pub(crate) fn encodings(bytes: &[u8]) -> Vec<String> {
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    vec![
        hex.to_uppercase(),
        hex,
        base64::engine::general_purpose::STANDARD.encode(bytes),
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes),
        format!("{bytes:?}"),
        String::from_utf8_lossy(bytes).into_owned(),
    ]
}

#[test]
fn the_stores_names_of_a_secret() {
    let name = sign_in(Path::new(FOLDER));
    assert_eq!(name.service(), "weir-attach.example.sign-in");
    assert_eq!(name.credential(), "weir-attach.example.sign-in");
    assert_eq!(
        name.account(),
        "3f3baeae3c018b350d4aa937bcebb5bed2849025a25a01b2ece167fa6ff3a978"
    );
    assert_eq!(name.folder(), Path::new(FOLDER));
    assert_eq!((name.tool(), name.name()), ("example", "sign-in"));
    let longest = "a".repeat(32);
    let name = SecretName::of(Path::new(FOLDER), &longest, "a-9").unwrap();
    assert_eq!(name.service(), format!("weir-attach.{longest}.a-9"));
}

#[test]
fn a_relative_folder() {
    let error = SecretName::of(Path::new(".config/example"), "example", "sign-in").unwrap_err();
    assert_eq!(error, KeyError::RelativeFolder(".config/example".into()));
    assert!(error.to_string().contains(".config/example"), "{error}");
}

#[test]
fn names_that_are_refused() {
    let long = "a".repeat(33);
    let names = ["Sign-in", "sign.in", "sign in", "1sign-in", "", &long];
    for given in names {
        let cases = [
            (NamePart::Tool, (given, "sign-in"), "tool's name"),
            (NamePart::Secret, ("example", given), "secret's name"),
        ];
        for (part, (tool, name), words) in cases {
            let error = SecretName::of(Path::new(FOLDER), tool, name).unwrap_err();
            let refusal = KeyError::SecretName {
                part,
                given: given.to_string(),
            };
            assert_eq!((given, &error), (given, &refusal));
            let said = error.to_string();
            assert!(
                said.starts_with(&format!("{given:?} is no {words}:")),
                "{said}"
            );
        }
    }
}

#[test]
fn an_empty_or_a_longer_secret() {
    for length in [0, MOST_SECRET_BYTES + 1] {
        let error = Secret::new(vec![b'x'; length]).unwrap_err();
        assert_eq!(error, KeyError::SecretLength(length));
        let said = error.to_string();
        assert!(said.contains(&format!("{length} bytes")), "{said}");
        assert!(said.contains("2048"), "{said}");
    }
    assert_eq!(largest().as_bytes().len(), 2048);
    assert_eq!(Secret::new(vec![0]).unwrap().as_bytes(), [0]);
}

#[test]
fn a_secrets_debug_form() {
    for bytes in [NO_CREDENTIAL.to_vec(), largest().as_bytes().to_vec()] {
        let secret = Secret::new(bytes.clone()).unwrap();
        let debug = format!("{secret:?}");
        assert_eq!(debug, "Secret(..)");
        for encoding in encodings(&bytes) {
            assert!(!debug.contains(&encoding), "{debug} holds {encoding}");
        }
    }
}

/// A store that keeps a secret without error but then gives whatever it
/// was set up to give.
struct LyingStore(Result<Option<Secret>, KeyError>);

impl SecretStore for LyingStore {
    fn keep_secret<'a>(
        &'a self,
        _: &'a SecretName,
        _: &'a Secret,
        _: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<(), KeyError>> + Send + 'a>> {
        Box::pin(ready(Ok(())))
    }

    fn read_secret<'a>(
        &'a self,
        _: &'a SecretName,
        _: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<Option<Secret>, KeyError>> + Send + 'a>> {
        Box::pin(ready(self.0.clone()))
    }
}

#[test]
fn a_store_that_does_not_give_the_secret_back() {
    let name = sign_in(Path::new(FOLDER));
    let secret = Secret::new(NO_CREDENTIAL.to_vec()).unwrap();
    let cut = Secret::new(NO_CREDENTIAL[..8].to_vec()).unwrap();
    for store in [LyingStore(Ok(Some(cut))), LyingStore(Ok(None))] {
        let error = proven(&store, &name, &secret).unwrap_err();
        assert_eq!(
            error,
            KeyError::SecretNotGivenBack {
                folder: FOLDER.into(),
                tool: "example".into(),
                name: "sign-in".into(),
            }
        );
        let said = error.to_string();
        for part in ["example", "sign-in", FOLDER] {
            assert!(said.contains(part), "{said}");
        }
        for encoding in encodings(NO_CREDENTIAL) {
            assert!(!said.contains(&encoding), "{said}");
        }
    }
    let honest = LyingStore(Ok(Some(secret.clone())));
    proven(&honest, &name, &secret).unwrap();
}

#[test]
fn a_read_back_past_its_limit() {
    let run = "security find-generic-password".to_string();
    let limit = KEY_READ_FOR;
    let silent = LyingStore(Err(KeyError::SecretNotRead {
        run: run.clone(),
        limit,
    }));
    let secret = Secret::new(NO_CREDENTIAL.to_vec()).unwrap();
    let error = proven(&silent, &sign_in(Path::new(FOLDER)), &secret).unwrap_err();
    assert_eq!(error, KeyError::SecretMaybeKept { run, limit });
}

#[test]
fn another_operating_system_keeps_no_secret() {
    let scratch = tempfile::tempdir().unwrap();
    let Err(error) = secret_store_for("freebsd", TestRuns::real()) else {
        panic!("a store of secrets on freebsd");
    };
    assert_eq!(error, KeyError::NoStore("freebsd".into()));
    let said = error.to_string();
    for part in [
        "freebsd",
        "a tool's secret",
        "macOS keychain",
        "systemd-creds",
    ] {
        assert!(said.contains(part), "{said}");
    }
    assert_eq!(std::fs::read_dir(scratch.path()).unwrap().count(), 0);
}
