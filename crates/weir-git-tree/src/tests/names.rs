//! The crate's code, tests and files name no tool of the family. This file
//! is the one exception, since it lists the names to forbid them
//! (weirs-code-names-no-tool-of-the-family-and-no-source,
//! weirs-test-code-names-no-tool-either). And its manifest names no package
//! that a build of it needs.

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

/// Every file under `folder`, with its path, except this test file.
fn files(folder: &Path, found: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(folder).expect("a readable folder") {
        let path = entry.expect("a folder's entry").path();
        if path.ends_with("src/tests/names.rs") {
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

/// The lines of a manifest that open or fill a table of the packages that a
/// build needs, a target's among them. A table of dev-dependencies is none.
fn packages(manifest: &str) -> Vec<&str> {
    manifest
        .lines()
        .filter(|line| {
            let line = line.trim();
            // A target's table can hold a `=` in its quoted name.
            let path = if line.starts_with('[') {
                line
            } else {
                line.split(['=', '#']).next().unwrap_or_default()
            };
            path.split(['.', '[', ']', ' ', '"', '\'']).any(|key| {
                matches!(
                    key,
                    "dependencies" | "build-dependencies" | "build_dependencies"
                )
            })
        })
        .collect()
}

#[test]
fn names_no_tool_and_no_package() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = Vec::new();
    files(folder, &mut found);
    for read in ["Cargo.toml", "moon.yml", "src/lib.rs", "src/tests/mod.rs"] {
        assert!(
            found.iter().any(|(path, _)| path.ends_with(read)),
            "{read} was not read"
        );
    }
    for (path, text) in &found {
        let text = text.to_lowercase();
        for name in RULED_OUT {
            assert!(!holds_word(&text, name), "{path} names {name}");
        }
    }
    let manifest = fs::read_to_string(folder.join("Cargo.toml")).expect("the crate's manifest");
    assert_eq!(packages(&manifest), Vec::<&str>::new());
}

/// The reading that the test above relies on finds what it forbids.
#[test]
fn names_no_tool_and_no_package_by_a_reading_that_finds_each() {
    assert!(holds_word("the word, boomdrive.", "boomdrive"));
    assert!(!holds_word("a screw and soundings", "crew"));
    for table in [
        "[dependencies]",
        "[dependencies.serde]",
        "dependencies.serde = \"1\"",
        "[build-dependencies]",
        "[target.'cfg(target_os = \"linux\")'.dependencies]",
    ] {
        assert_eq!(packages(table), [table]);
    }
    assert!(packages("[dev-dependencies]").is_empty());
}
