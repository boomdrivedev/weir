//! The crate's code, tests, schema and scripts name no tool of the family.
//! This file is the one exception, since it lists the names to forbid them
//! (weirs-code-names-no-tool-of-the-family-and-no-source,
//! weirs-test-code-names-no-tool-either).

use std::fs;
use std::path::Path;

/// The forbidden names, each matched as a whole word in any case.
const RULED_OUT: [&str; 8] = [
    "millpond",
    "flume",
    "sounding",
    "crew",
    "headwater",
    "eddy",
    "boomdrive",
    "swancloud",
];

/// Whether `text` holds `word` as a whole word: no letter, digit or `_`
/// on either side.
fn holds_word(text: &str, word: &str) -> bool {
    let part = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    text.match_indices(word).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + word.len()..].chars().next();
        !part(before) && !part(after)
    })
}

/// Every file under `dir`, with its path, except this test file, which
/// names the tools in order to forbid them.
fn files(dir: &Path, found: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(dir).expect("a readable directory") {
        let path = entry.expect("a directory entry").path();
        if path == Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tests/names.rs") {
            continue;
        }
        if path.is_dir() {
            files(&path, found);
        } else {
            let text = fs::read_to_string(&path).expect("a text file");
            found.push((path.display().to_string(), text));
        }
    }
}

#[test]
fn the_code_names_no_tool_of_the_family() {
    let mut found = Vec::new();
    files(Path::new(env!("CARGO_MANIFEST_DIR")), &mut found);
    for read in [
        "src/lib.rs",
        "src/key.rs",
        "src/join.rs",
        "src/check.rs",
        "src/tests/mod.rs",
        "src/tests/key.rs",
        "src/tests/join.rs",
        "src/tests/check.rs",
        "Cargo.toml",
        "moon.yml",
    ] {
        assert!(
            found.iter().any(|(path, _)| path.ends_with(read)),
            "{read} was not read"
        );
    }
    let named: Vec<String> = found
        .iter()
        .flat_map(|(path, text)| {
            let text = text.to_lowercase();
            RULED_OUT
                .iter()
                .filter(move |name| holds_word(&text, name))
                .map(move |name| format!("{path}: {name}"))
        })
        .collect();
    assert_eq!(named, Vec::<String>::new());
}

#[test]
fn a_tool_is_named_as_a_whole_word() {
    assert!(holds_word("an example-host's word", "example"));
    assert!(holds_word("the word, boomdrive.", "boomdrive"));
    assert!(!holds_word(
        "the statement in boomdrivedev/blueprints",
        "boomdrive"
    ));
    assert!(!holds_word("weir_drive_id_word", "drive"));
    assert!(!holds_word("a screw and soundings", "crew"));
}
