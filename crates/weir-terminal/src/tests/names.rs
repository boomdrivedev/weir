//! The crate's code, tests and files name no tool of the family. This file
//! is the one exception, since it lists the names to forbid them
//! (weirs-code-names-no-tool-of-the-family-and-no-source,
//! weirs-test-code-names-no-tool-either), and a build of it needs four
//! libraries and no other.

use std::fs;
use std::path::Path;

/// The forbidden names, each matched as a whole word in any case.
const RULED_OUT: [&str; 11] = [
    "millpond",
    "flume",
    "sounding",
    "crew",
    "headwater",
    "eddy",
    "boomdrive",
    "swancloud",
    "sluice",
    "timber",
    "rollway",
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
        "src/clean.rs",
        "src/command.rs",
        "src/heading.rs",
        "src/item.rs",
        "src/lib.rs",
        "src/line.rs",
        "src/live_line.rs",
        "src/look.rs",
        "src/page.rs",
        "src/row.rs",
        "src/screen.rs",
        "src/style.rs",
        "src/tests/any_page.rs",
        "src/tests/clean.rs",
        "src/tests/command.rs",
        "src/tests/heading.rs",
        "src/tests/item.rs",
        "src/tests/line.rs",
        "src/tests/live_line.rs",
        "src/tests/look.rs",
        "src/tests/mod.rs",
        "src/tests/pages/follow.rs",
        "src/tests/pages/list.rs",
        "src/tests/pages/mod.rs",
        "src/tests/pages/plan.rs",
        "src/tests/print.rs",
        "src/tests/screen.rs",
        "src/tests/wrap.rs",
        "src/words.rs",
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
    assert!(!holds_word("weir_terminal_word", "terminal"));
    assert!(!holds_word("a screw and soundings", "crew"));
}

/// The names of the packages that a build needs by `manifest`, a target's
/// among them, in their order. A table of dev-dependencies holds none.
fn packages(manifest: &str) -> Vec<String> {
    let needed = |key: &str| matches!(key, "dependencies" | "build-dependencies");
    let mut found = Vec::new();
    let mut in_table = false;
    for line in manifest.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(table) = line.strip_prefix('[') {
            let table = table.trim_end_matches(']');
            let (path, last) = table.rsplit_once('.').unwrap_or(("", table));
            in_table = needed(last);
            // A package can have a table of its own.
            if needed(path.rsplit('.').next().unwrap_or_default()) {
                found.push(last.to_owned());
            }
        } else if in_table {
            let name = line.split(['.', '=', ' ']).next().unwrap_or_default();
            found.push(name.to_owned());
        }
    }
    found
}

#[test]
fn four_libraries_and_no_other() {
    let manifest = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"))
        .expect("the crate's manifest");
    assert!(manifest.contains("[dev-dependencies]"));
    let mut found = packages(&manifest);
    found.sort();
    assert_eq!(found, ["anstream", "anstyle", "indicatif", "textwrap"]);
    for table in [
        "[dependencies]\nserde = \"1\"",
        "[dependencies]\nserde.workspace = true",
        "[dependencies.serde]\nversion = \"1\"",
        "[build-dependencies]\nserde = \"1\"",
        "[target.'cfg(target_os = \"linux\")'.dependencies]\nserde = \"1\"",
    ] {
        assert_eq!(packages(table), ["serde"], "{table}");
    }
}
