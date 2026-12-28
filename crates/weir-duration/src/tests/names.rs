//! The crate's code, tests and files name no tool of the family. This file
//! is the one exception, since it lists the names to forbid them
//! (weirs-code-names-no-tool-of-the-family-and-no-source,
//! weirs-test-code-names-no-tool-either), and its manifest names no package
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
        "Cargo.toml",
        "moon.yml",
        "src/lib.rs",
        "src/tests/mod.rs",
        "src/tests/form.rs",
        "src/tests/refusals.rs",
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
    assert!(!holds_word("weir_duration_word", "duration"));
    assert!(!holds_word("a screw and soundings", "crew"));
}

/// The lines of a manifest that open or fill a table of the packages that a
/// build needs, a target's among them. A table of dev-dependencies is none.
fn packages(manifest: &str) -> Vec<&str> {
    manifest
        .lines()
        .filter(|line| {
            let line = line.trim();
            let path = line.split(['=', '#']).next().unwrap_or_default();
            // A target's table can hold a `=` in its quoted name.
            let path = if line.starts_with('[') { line } else { path };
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
fn no_other_package() {
    let manifest = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
        .expect("the crate's manifest");
    assert!(manifest.contains("[dev-dependencies]"));
    assert_eq!(packages(&manifest), Vec::<&str>::new());
    for table in [
        "[dependencies]",
        "[dependencies.serde]",
        "dependencies.serde = \"1\"",
        "[build-dependencies]",
        "[target.'cfg(target_os = \"linux\")'.dependencies]",
    ] {
        assert_eq!(packages(table), [table]);
    }
}
