//! The crate's source names no tool of the family, its inline tests and
//! its tests under `src/tests` among it
//! (weirs-code-names-no-tool-of-the-family-and-no-source;
//! weirs-test-code-names-no-tool-either).

use std::fs;
use std::path::{Path, PathBuf};

/// The names the rule rules out, each read as a whole word in any case.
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

/// Every file under `dir` and its folders but this one, which holds the
/// names it looks for.
fn files(dir: &Path, found: &mut Vec<PathBuf>) {
    let this = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tests/names.rs");
    for entry in fs::read_dir(dir).expect("a readable directory") {
        let path = entry.expect("a directory entry").path();
        if path.is_dir() {
            files(&path, found);
        } else if path != this {
            found.push(path);
        }
    }
}

#[test]
fn the_crates_whole_source_names_no_tool() {
    let mut found = Vec::new();
    files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut found,
    );
    assert!(
        found.iter().any(|path| path.ends_with("src/tests/take.rs")),
        "the walk did not reach src/tests"
    );
    let mut named = Vec::new();
    for path in found {
        let text = fs::read_to_string(&path)
            .expect("a text file")
            .to_lowercase();
        for name in RULED_OUT {
            if holds_word(&text, name) {
                named.push(format!("{} names `{name}`", path.display()));
            }
        }
    }
    assert!(named.is_empty(), "{}", named.join("; "));
}

#[test]
fn a_tool_is_named_as_a_whole_word() {
    assert!(holds_word("came_in: import:crew-folders", "crew"));
    assert!(!holds_word("a screw and soundings", "crew"));
    assert!(!holds_word("boomdrivedev/weir", "boomdrive"));
}
