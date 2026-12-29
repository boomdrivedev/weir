//! The check of an event against its store as the cloud speaks it, as
//! units: its size, its name and its maker, in the object's order
//! (commit-checks).

use serde_json::{json, Value};
use weir_instance::{Failure, Refused};

use super::{spoken, spoken_with_maker, test_store_spoken, ANOTHER, HOST};
use crate::check::{check, size, Fields, Spoken, Unfit};
use crate::store::CommitError;

/// A store's client id, 32 lowercase hex digits, as a store keeps one.
const CLIENT: &str = "0123456789abcdef0123456789abcdef";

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
            Unfit::Unspoken,
        ),
        (
            "A name of no version",
            spoken(),
            None,
            "NoteWritten",
            letters(5),
            Unfit::Unspoken,
        ),
        (
            "An event that a spoken version gained",
            Spoken {
                names: &["v1.NoteWritten"],
                ..test_store_spoken()
            },
            None,
            "v1.NoteArchived",
            json!({"id": "note-0a1b2c3d"}),
            Unfit::Unspoken,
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
            "A property the version lacks",
            test_store_spoken(),
            None,
            "v1.NoteWritten",
            json!({"id": "note-0a1b2c3d", "text": "Milk.", "mood": "calm"}),
            Unfit::Schema(Refused::Failed {
                name: "v1.NoteWritten".to_string(),
                failures: vec![Failure {
                    at: String::new(),
                    keyword: "additionalProperties".to_string(),
                }],
            }),
        ),
        (
            "An event the version does not hold",
            test_store_spoken(),
            None,
            "v1.NoteDeleted",
            json!({"id": "note-0a1b2c3d"}),
            Unfit::Unspoken,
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
            check(
                &spoken,
                &Fields::default(),
                None,
                CLIENT,
                principal,
                name,
                &args
            ),
            Err(expected),
            "{scenario}"
        );
    }
    assert_eq!(
        Unfit::Unspoken.to_string(),
        "its name is none of the event names that the cloud speaks for the store"
    );
}

/// A field within a field, named by both names with a dot between: the event
/// passes where it is the principal, and where the event holds another there,
/// or lacks either field, it names no maker of the principal's.
#[test]
fn a_maker_named_within_a_field() {
    let spoken = Spoken {
        makers: &[("v1.NoteWritten", "writtenBy.host")],
        ..spoken()
    };
    let checked = |args: serde_json::Value| {
        check(
            &spoken,
            &Fields::default(),
            None,
            CLIENT,
            Some(HOST),
            "v1.NoteWritten",
            &args,
        )
    };
    let own = json!({"id": "note-0a1b2c3d", "writtenBy": {"is": "host", "host": HOST}});
    assert_eq!(checked(own), Ok(()));
    for args in [
        json!({"id": "note-0a1b2c3d", "writtenBy": {"is": "host", "host": ANOTHER}}),
        json!({"id": "note-0a1b2c3d", "writtenBy": {"is": "cloud"}}),
        json!({"id": "note-0a1b2c3d", "writtenBy": HOST}),
        json!({"id": "note-0a1b2c3d", "host": HOST}),
        json!({"id": "note-0a1b2c3d", "writtenBy.host": HOST}),
    ] {
        assert_eq!(
            checked(args.clone()),
            Err(Unfit::Maker {
                field: "writtenBy.host".to_string()
            }),
            "{args}"
        );
    }
}

#[test]
fn a_secret_in_a_property_that_the_version_lacks() {
    let mut args = json!({"id": "note-0a1b2c3d", "text": "Milk."});
    let name = ["ghp_", "0a1B2c3D4e5F6g7H8i9J0k1L"].concat();
    args[&name] = json!("calm");
    let refused = check(
        &test_store_spoken(),
        &Fields::default(),
        None,
        CLIENT,
        None,
        "v1.NoteWritten",
        &args,
    )
    .unwrap_err();
    assert_eq!(
        refused,
        Unfit::Secret {
            field: String::new(),
            line: 1,
            form: weir_words::SecretForm::Token,
            written: false,
        }
    );
    assert!(!refused.to_string().contains(&name), "{refused}");
}

#[test]
fn an_event_at_the_cap() {
    let short = size(CLIENT, "v1.NoteWritten", &letters(1));
    let at_the_cap = 1 + CAP - short;
    assert_eq!(size(CLIENT, "v1.NoteWritten", &letters(at_the_cap)), CAP);
    assert_eq!(
        check(
            &spoken(),
            &Fields::default(),
            None,
            CLIENT,
            None,
            "v1.NoteWritten",
            &letters(at_the_cap)
        ),
        Ok(())
    );
    assert_eq!(
        check(
            &spoken(),
            &Fields::default(),
            None,
            CLIENT,
            None,
            "v1.NoteWritten",
            &letters(at_the_cap + 1)
        ),
        Err(Unfit::Oversize {
            size: CAP + 1,
            most: CAP
        })
    );
}

#[test]
fn one_event_checked_twice() {
    let args = json!({"id": "note-0a1b2c3d", "text": ANOTHER});
    let twice: Vec<Result<(), Unfit>> = (0..2)
        .map(|_| {
            check(
                &spoken_with_maker(),
                &Fields::default(),
                None,
                CLIENT,
                Some(HOST),
                "v1.NoteWritten",
                &args,
            )
        })
        .collect();
    assert!(twice[0].is_err(), "{twice:?}");
    assert_eq!(twice[0], twice[1]);
}

#[test]
fn the_value_kept_out() {
    let made_by = json!({"id": "note-0a1b2c3d", "text": "bds1.secret"});
    let past_the_cap = json!({
        "id": "note-0a1b2c3d",
        "text": format!("bds1.secret{}", "a".repeat(CAP)),
    });
    let refused = [
        (spoken_with_maker(), Some(HOST), made_by),
        (spoken(), None, past_the_cap),
    ]
    .map(|(spoken, principal, args)| {
        check(
            &spoken,
            &Fields::default(),
            None,
            CLIENT,
            principal,
            "v1.NoteWritten",
            &args,
        )
        .unwrap_err()
    });
    assert!(
        matches!(&refused, [Unfit::Maker { .. }, Unfit::Oversize { .. }]),
        "{refused:?}"
    );
    for why in refused {
        let refusal = CommitError::Unfit {
            store: "notes_local".to_string(),
            at: 1,
            event: "v1.NoteWritten".to_string(),
            why,
        };
        let text = refusal.to_string();
        let debug = format!("{refusal:?}");
        assert!(!text.contains("secret"), "{text}");
        assert!(!debug.contains("secret"), "{debug}");
    }
}
