//! The command's own code, the program's and its build script's among it, and
//! the examples' beside it, names no tool of the family: what it says of a body it
//! imports comes from the crate that reads it
//! (weirs-code-names-no-tool-of-the-family-and-no-source).

use std::fs;
use std::path::{Path, PathBuf};

/// The names weir's rule on tool names rules out, each read as a whole word
/// in any case.
const TOOLS: [&str; 8] = [
    "millpond",
    "flume",
    "sounding",
    "crew",
    "headwater",
    "eddy",
    "boomdrive",
    "swancloud",
];

/// The tools `text` names as whole words.
fn named(text: &str) -> Vec<&'static str> {
    let lower = text.to_lowercase();
    TOOLS
        .into_iter()
        .filter(|tool| {
            lower.match_indices(tool).any(|(at, _)| {
                let before = lower[..at].chars().next_back();
                let after = lower[at + tool.len()..].chars().next();
                !before.is_some_and(char::is_alphanumeric)
                    && !after.is_some_and(char::is_alphanumeric)
            })
        })
        .collect()
}

/// Every file under `dir` and its folders, but `src/tests`.
fn files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        // The command's tests, under src/tests, are not its code.
        if path == Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tests") {
            continue;
        }
        if path.is_dir() {
            files(&path, found);
        } else {
            found.push(path);
        }
    }
}

#[test]
fn the_commands_code_names_no_tool() {
    let mut checked = 0;
    for entry in ["src", "examples", "../weir/src", "../weir/build.rs"] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(entry);
        let mut in_entry = 0;
        let mut found = Vec::new();
        if path.is_dir() {
            files(&path, &mut found);
        } else {
            found.push(path);
        }
        for file in found {
            let text = fs::read_to_string(&file).unwrap();
            assert!(
                named(&text).is_empty(),
                "{} names {:?}",
                file.display(),
                named(&text)
            );
            in_entry += 1;
        }
        assert!(in_entry > 0, "no files in {entry}");
        checked += in_entry;
    }
    assert!(checked > 0);
}

#[test]
fn a_tool_is_named_as_a_whole_word() {
    assert_eq!(named("the reader of crew's folders"), ["crew"]);
    assert!(named("a screw and soundings").is_empty());
}
