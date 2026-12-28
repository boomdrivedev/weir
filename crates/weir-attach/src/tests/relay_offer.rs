//! A host's signed offer of a terminal's relay: the example that both ends
//! of a relay are held to, a field of no form, and a host with no key for
//! its file.

use std::path::Path;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use serde_json::Value;
use sha2::{Digest, Sha256};
use weir_bounded::Halt;

use super::key::{rfc_8032_key, MemoryStore};
use super::registry_statement::{attached, keep};
use super::runs::awaited;
use super::statement::example;
use crate::statement::terminal_relay;
use crate::{
    relay_offer, CallError, CallLabels, HostKey, KeyError, Origin, RelayOffer, SignedRelayOffer,
};

/// The cloud's example of one whole relay, copied byte for byte.
const EXAMPLE: &str = include_str!("../../tests/relay-vector.json");

/// The SHA-256 of the example at its source.
const EXAMPLE_SHA_256: &str = "f188fc7a3c1e3c6efefc34f53157a2b4ae5f8f7dce635bc6cfca0dfbb1eae00a";

/// Asks for `offer` signed for the `host.toml` at `path`.
fn ask(
    labels: &CallLabels,
    path: &Path,
    store: &MemoryStore,
    offer: &RelayOffer<'_>,
) -> Result<SignedRelayOffer, CallError> {
    awaited(relay_offer(labels, path, store, offer, &Halt::default()))
}

/// An offer whose every field has its form.
fn formed(origin: &Origin) -> RelayOffer<'_> {
    RelayOffer {
        origin,
        relay: "relay-1",
        drive: "drive-1",
        place: "place-1",
        member: "member-1",
        browser_key: &[4; 65],
        nonce: &[7; 16],
        relay_key: &[5; 65],
        ends_at: "2026-12-29T04:15:00Z",
    }
}

/// The bytes of the lowercase hex digits `text`.
fn from_hex(text: &str) -> Vec<u8> {
    text.as_bytes()
        .chunks(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

#[test]
fn the_examples_offer() {
    let digest: String = Sha256::digest(EXAMPLE)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    assert_eq!(digest, EXAMPLE_SHA_256, "the copy is not the example");
    let relay: Value = serde_json::from_str(EXAMPLE).unwrap();
    let text = |at: &str| relay.pointer(at).unwrap().as_str().unwrap();
    let bytes = |at: &str| URL_SAFE_NO_PAD.decode(text(at)).unwrap();

    let context = from_hex(text("/offerContext"));
    let name = b".v1 terminal relay";
    let word = context
        .windows(name.len())
        .position(|window| window == name)
        .map(|end| std::str::from_utf8(&context[..end]).unwrap())
        .unwrap();
    let labels = CallLabels::new(word, "ExampleHost").unwrap();
    let origin = Origin::read(text("/origin")).unwrap();
    let (browser_key, nonce, relay_key) = (
        bytes("/asked/key"),
        bytes("/asked/nonce"),
        bytes("/offered/key"),
    );
    let offer = RelayOffer {
        origin: &origin,
        relay: text("/asked/relay"),
        drive: text("/asked/drive"),
        place: text("/asked/place"),
        member: text("/asked/member"),
        browser_key: &browser_key,
        nonce: &nonce,
        relay_key: &relay_key,
        ends_at: text("/offered/ends_at"),
    };
    let key = HostKey::from_bytes(&bytes("/private/host").try_into().unwrap());
    assert_eq!(key.id(), text("/host"));
    assert_eq!(terminal_relay(&labels, &key.public(), &offer), context);

    let scratch = tempfile::tempdir().unwrap();
    let store = MemoryStore::default();
    let path = attached(scratch.path(), "one", &key, origin.as_str());
    keep(&store, &path, &key);
    let signed = ask(&labels, &path, &store, &offer).unwrap();
    assert_eq!(signed.key().as_slice(), bytes("/hostKey"));
    assert_eq!(signed.signature().as_slice(), bytes("/offered/signature"));
    assert_eq!(format!("{signed:?}"), "SignedRelayOffer { .. }");
}

#[test]
fn an_offers_field_of_no_form() {
    let scratch = tempfile::tempdir().unwrap();
    let store = MemoryStore::default();
    let path = attached(
        scratch.path(),
        "one",
        &rfc_8032_key(),
        "https://cloud.example",
    );
    keep(&store, &path, &rfc_8032_key());
    let origin = Origin::read("https://cloud.example").unwrap();
    let good = formed(&origin);
    ask(&example(), &path, &store, &good).unwrap();

    let mut refused = Vec::new();
    for text in ["", "a\0b"] {
        refused.extend([
            (
                "relay",
                RelayOffer {
                    relay: text,
                    ..good
                },
            ),
            (
                "drive",
                RelayOffer {
                    drive: text,
                    ..good
                },
            ),
            (
                "place",
                RelayOffer {
                    place: text,
                    ..good
                },
            ),
            (
                "member",
                RelayOffer {
                    member: text,
                    ..good
                },
            ),
            (
                "end",
                RelayOffer {
                    ends_at: text,
                    ..good
                },
            ),
        ]);
    }
    let bytes = [0; 66];
    for length in [64, 66] {
        let key = &bytes[..length];
        refused.extend([
            (
                "browser's key",
                RelayOffer {
                    browser_key: key,
                    ..good
                },
            ),
            (
                "relay's key",
                RelayOffer {
                    relay_key: key,
                    ..good
                },
            ),
        ]);
    }
    for length in [15, 17] {
        let nonce = &bytes[..length];
        refused.push(("nonce", RelayOffer { nonce, ..good }));
    }
    // The second path has no file: a field is refused before it is read.
    for path in [path, scratch.path().join("host.toml")] {
        for (what, offer) in &refused {
            let error = ask(&example(), &path, &store, offer).unwrap_err();
            assert!(matches!(error, CallError::Given(_)), "{what}: {error:?}");
            assert!(
                error.to_string().contains(&format!("the {what} ")),
                "{what}: {error}"
            );
        }
    }
}

#[test]
fn an_offer_of_a_host_with_no_key_for_the_file() {
    let scratch = tempfile::tempdir().unwrap();
    let store = MemoryStore::default();
    let origin = Origin::read("https://cloud.example").unwrap();
    let offer = formed(&origin);
    let none = ask(
        &example(),
        &scratch.path().join("host.toml"),
        &store,
        &offer,
    )
    .unwrap_err();
    assert!(matches!(none, CallError::NotAttached(_)), "{none:?}");
    assert!(
        none.to_string().contains("the host is not attached"),
        "{none}"
    );

    let path = attached(scratch.path(), "one", &rfc_8032_key(), origin.as_str());
    let other = HostKey::make().unwrap();
    keep(&store, &path, &other);
    let another = ask(&example(), &path, &store, &offer).unwrap_err();
    assert!(
        matches!(another, CallError::Key(KeyError::AnotherHost { .. })),
        "{another:?}"
    );
    assert!(
        another.to_string().contains(&path.display().to_string()),
        "{another}"
    );

    for error in [none, another] {
        for words in [error.to_string(), format!("{error:?}")] {
            for key in [&other, &rfc_8032_key()] {
                for part in key.secret_hex().as_bytes().chunks(16) {
                    let part = std::str::from_utf8(part).unwrap();
                    assert!(!words.contains(part), "{words}");
                }
            }
        }
    }
}
