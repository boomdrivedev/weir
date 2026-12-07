//! The check of an event against its store as the cloud speaks it, as
//! units: its size, its version and its maker, in the object's order
//! (commit-checks).

use serde_json::{json, Value};
use weir_instance::{Failure, Refused};

use super::{spoken, spoken_with_maker, test_store_spoken, HOST};
use crate::check::{check, Spoken, Unfit};

/// A store's client id, 32 lowercase hex digits, as a store keeps one.
const CLIENT: &str = "0123456789abcdef0123456789abcdef";

/// A host other than the store's principal.
const ANOTHER: &str = "hst-0f1e2d3c4b5a69788796a5b4c3d2e1f0";

/// The cap on one message of the sync, in bytes.
const CAP: usize = 900_000;

/// The arguments of a note `note-0a1b2c3d` whose text is `letters` letters.
fn letters(letters: usize) -> Value {
    json!({"id": "note-0a1b2c3d", "text": "a".repeat(letters)})
}

#[test]
fn the_events_refused() {
    let cases: Vec<(&str, Spoken, Option<&str>, &str, Value, Unfit)> = vec![
        (
            "An event past the cap",
            spoken(),
            None,
            "v1.NoteWritten",
            letters(CAP),
            Unfit::Oversize {
                size: 900_417,
                most: CAP,
            },
        ),
        (
            "An event too large of a version not spoken",
            spoken(),
            None,
            "v2.NoteWritten",
            letters(CAP),
            Unfit::Oversize {
                size: 900_417,
                most: CAP,
            },
        ),
        (
            "A version the cloud does not speak",
            spoken(),
            None,
            "v2.NoteWritten",
            letters(5),
            Unfit::Unspoken { version: Some(2) },
        ),
        (
            "A name of no version",
            spoken(),
            None,
            "NoteWritten",
            letters(5),
            Unfit::Unspoken { version: None },
        ),
        (
            "Arguments the version refuses",
            test_store_spoken(),
            None,
            "v1.NoteWritten",
            json!({"id": "note-XYZ", "text": "Milk."}),
            Unfit::Schema(Refused::Failed {
                name: "v1.NoteWritten".to_string(),
                failures: vec![Failure {
                    at: "/id".to_string(),
                    keyword: "pattern".to_string(),
                }],
            }),
        ),
        (
            "An event the version does not hold",
            test_store_spoken(),
            None,
            "v1.NoteDeleted",
            json!({"id": "note-0a1b2c3d"}),
            Unfit::Schema(Refused::Unknown {
                name: "v1.NoteDeleted".to_string(),
            }),
        ),
        (
            "An event made by another",
            spoken_with_maker(),
            Some(HOST),
            "v1.NoteWritten",
            json!({"id": "note-0a1b2c3d", "text": ANOTHER}),
            Unfit::Maker {
                field: "text".to_string(),
            },
        ),
        (
            "An event with no maker",
            spoken_with_maker(),
            Some(HOST),
            "v1.NoteWritten",
            json!({"id": "note-0a1b2c3d"}),
            Unfit::Maker {
                field: "text".to_string(),
            },
        ),
    ];
    for (scenario, spoken, principal, name, args, expected) in cases {
        assert_eq!(
            check(&spoken, CLIENT, principal, name, &args),
            Err(expected),
            "{scenario}"
        );
    }
}
