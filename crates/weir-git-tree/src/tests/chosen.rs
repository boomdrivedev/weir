//! A build takes the id that it is given, else git's, else `unknown`.

use super::{with, Scratch};

const GIVEN: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/// What names a build in `scratch` that is given `given`.
fn chosen(scratch: &Scratch, given: &str) -> Result<(String, Vec<String>), String> {
    let mut build = scratch.build();
    build.environment = with(build.environment, "TOOL_TREE", given);
    build.chosen()
}

#[test]
fn chosen_an_id_given() {
    let scratch = Scratch::checkout();
    assert_ne!(scratch.tree_id(), GIVEN);
    for id in [GIVEN.to_string(), "0a".repeat(32)] {
        assert_eq!(chosen(&scratch, &id), Ok((id, vec![])));
    }
}

#[test]
fn chosen_an_empty_id_given() {
    let scratch = Scratch::checkout();
    let checkouts = Ok((scratch.heads_tree(), vec![]));
    assert_eq!(chosen(&scratch, ""), checkouts);
    assert_eq!(scratch.build().chosen(), checkouts);
}

#[test]
fn chosen_with_no_checkout() {
    let (id, warnings) = Scratch::folder().build().chosen().unwrap();
    assert_eq!(id, "unknown");
    assert_eq!(warnings.len(), 1);
    assert!(
        warnings[0].starts_with("TOOL_TREE is unknown: fatal: not a git repository"),
        "{warnings:?}"
    );
}

#[test]
fn chosen_of_text_that_is_no_id() {
    let scratch = Scratch::checkout();
    for text in [
        "v1.2.3",
        "unknown",
        &GIVEN[1..],
        &GIVEN.to_uppercase(),
        &format!("{GIVEN}\n"),
        &GIVEN.replace('4', "g"),
    ] {
        assert_eq!(
            chosen(&scratch, text),
            Err(format!(
                "TOOL_TREE is `{text}`, where a tree id is 40 or 64 lowercase hexadecimal digits"
            ))
        );
    }
}
