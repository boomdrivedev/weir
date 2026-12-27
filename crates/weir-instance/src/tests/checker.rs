//! A checker of one file is a value that its caller holds, and it answers as
//! the calls for one value do (instance-check), over the small schema that
//! the read's tests hold.

use proptest::prelude::*;
use serde_json::{json, Value};

use super::read::{failed, held, taken, unnamed, with, written, NOTES};
use crate::{check, checker, read, write, Checker, Refused, Version};

/// The name that the tests hold values to.
const NAME: &str = "v1.NoteWritten";

/// Each of the three answers to `value`, by a checker of [`NAME`].
type Answers = (
    Result<(), Refused>,
    Result<Value, Refused>,
    Result<(), Refused>,
);

/// The check, the read and the writer's check of `value` by `held`.
fn by_the_checker(held: &Checker, value: &Value) -> Answers {
    (
        held.check(value),
        held.read(value.clone()),
        held.write(value),
    )
}

/// The check, the read and the writer's check of `value`, each by the call
/// for one value.
fn by_the_calls(value: &Value) -> Answers {
    (
        check(NOTES, NAME, value),
        read(NOTES, NAME, value.clone()),
        write(NOTES, NAME, value),
    )
}

/// The text of each refusal of `answers`, or none where it is no refusal.
fn texts((checked, read, written): &Answers) -> [Option<String>; 3] {
    let text = |refused: &Refused| refused.to_string();
    [
        checked.as_ref().err().map(text),
        read.as_ref().err().map(text),
        written.as_ref().err().map(text),
    ]
}

#[test]
fn one_checker_many_values() {
    let built = {
        let shared = NOTES[0].shared.map(str::to_string);
        let (file, text) = NOTES[0].files[0];
        let text = text.to_string();
        let files = [(file, text.as_str())];
        let versions = [Version {
            number: 1,
            shared: shared.as_deref(),
            files: &files,
        }];
        checker(&versions, NAME).unwrap()
    };
    let long = with(written(), "", "title", json!("a title too long to take"));
    assert_eq!(built.check(&written()), Ok(()));
    assert_eq!(built.check(&long), Err(failed("/title", "maxLength")));
    assert_eq!(built.check(&written()), Ok(()));
}

#[test]
fn a_checker_of_no_file() {
    let refused = checker(NOTES, "v9.NoteWritten").unwrap_err();
    assert_eq!(
        refused,
        Refused::Unknown {
            name: "v9.NoteWritten".to_string(),
        }
    );
    assert_eq!(refused.to_string(), "the schema holds no `v9.NoteWritten`");
}

#[test]
fn a_checker_of_a_file_that_is_not_json() {
    let broken = [Version {
        number: 1,
        shared: None,
        files: &[("NoteWritten", "{ \"type\": ")],
    }];
    let refused = checker(&broken, NAME).unwrap_err();
    assert_eq!(
        refused.to_string(),
        "the schema of `v1.NoteWritten` does not build: \
         its file: EOF while parsing a value at line 1 column 10"
    );
    assert_eq!(check(&broken, NAME, &written()), Err(refused));
}

#[test]
fn the_same_words_both_ways() {
    // Joined here, so that no scanner reads it as a real one.
    let token = format!("{}{}", "ghp_", "a1b2c3d4e5f6g7h8i9j0");
    let long = json!("a title too long to take");
    let cases = [
        (
            "A value past a limit",
            with(written(), "", "title", long.clone()),
        ),
        (
            "A property that the file lacks",
            with(written(), "/author", "colour", json!("red")),
        ),
        (
            "Both",
            with(
                with(written(), "", "title", long),
                "/author",
                "colour",
                json!("red"),
            ),
        ),
        (
            "A token as a key",
            with(written(), "/labels", &token, json!({ "shade": 5 })),
        ),
    ];
    let built = checker(NOTES, NAME).unwrap();
    for (scenario, value) in cases {
        let (one, other) = (by_the_checker(&built, &value), by_the_calls(&value));
        assert_eq!(one, other, "{scenario}");
        assert_eq!(texts(&one), texts(&other), "{scenario}");
        assert!(one.0.is_err(), "{scenario}: the check takes it");
        assert!(one.2.is_err(), "{scenario}: the writer's check takes it");
        assert!(!format!("{one:?}").contains(&token), "{scenario}");
    }
}

/// The JSON Pointer of each place of `value`, its root among them.
fn places(value: &Value) -> Vec<String> {
    let members: Vec<(String, &Value)> = match value {
        Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(at, item)| (at.to_string(), item))
            .collect(),
        Value::Object(members) => members
            .iter()
            .map(|(name, member)| (name.replace('~', "~0").replace('/', "~1"), member))
            .collect(),
        _ => Vec::new(),
    };
    let within = members.into_iter().flat_map(|(name, member)| {
        places(member)
            .into_iter()
            .map(move |place| format!("/{name}{place}"))
    });
    std::iter::once(String::new()).chain(within).collect()
}

proptest! {
    // Any JSON put in any places of any value that the file takes, or beside
    // what an object holds there
    // (a-rule-over-every-input-is-one-property-test).
    #[test]
    fn any_value_is_answered_alike(
        value in taken(),
        changes in prop::collection::vec(
            (any::<prop::sample::Index>(), prop::option::of(unnamed()), held()),
            0..6,
        ),
    ) {
        let mut value = value;
        for (place, name, held) in changes {
            let places = places(&value);
            let at = value.pointer_mut(place.get(&places)).expect("a place");
            match (at, name) {
                (Value::Object(members), Some(name)) => {
                    members.insert(name, held);
                }
                (at, _) => *at = held,
            }
        }
        let built = checker(NOTES, NAME).unwrap();
        let (one, other) = (by_the_checker(&built, &value), by_the_calls(&value));
        prop_assert_eq!(&one, &other);
        prop_assert_eq!(texts(&one), texts(&other));
    }
}
