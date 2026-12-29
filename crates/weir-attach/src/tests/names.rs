//! The crate's code, tests, schema and scripts name no tool of the family.
//! This file is the one exception, since it lists the names to forbid them
//! (weirs-code-names-no-tool-of-the-family-and-no-source,
//! weirs-test-code-names-no-tool-either).
//!
//! The test reads every file of the crate but those under `src/bodies` and
//! `src/sync_bodies`. weir's generator writes those folders from the
//! pinned copy of the published schemas, and `the_committed_rust` and
//! `the_committed_sync_rust` hold them to the generator's output byte for
//! byte, so their words, the schema's examples among them, are the cloud's
//! and not weir's own
//! (weirs-code-names-no-tool-of-the-family-and-no-source@3e9d1926a474).
//!
//! It leaves out one more file, `tests/relay-vector.json`, for the same
//! reason: it is the cloud's example of a relay, copied byte for byte, which
//! `the_examples_offer` holds to its digest. A copy with other words would no
//! longer be the example.

use std::fs;
use std::path::{Path, PathBuf};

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

/// The crate's folder.
fn crate_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The folders that weir's generator writes from the pinned copy.
fn generated() -> [PathBuf; 2] {
    [
        crate_dir().join("src/bodies"),
        crate_dir().join("src/sync_bodies"),
    ]
}

/// This test's own file, which names the tools in order to forbid them.
fn this_file() -> PathBuf {
    crate_dir().join("src/tests/names.rs")
}

/// The copy of the cloud's example of a relay, whose words are the cloud's.
fn relay_example() -> PathBuf {
    crate_dir().join("tests/relay-vector.json")
}

/// Every file under `dir`, but those for which `skip` answers true and
/// those under a folder for which it does.
fn walk(dir: &Path, skip: &impl Fn(&Path) -> bool, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).expect("a readable directory") {
        let path = entry.expect("a directory entry").path();
        if skip(&path) {
            continue;
        }
        if path.is_dir() {
            walk(&path, skip, found);
        } else {
            found.push(path);
        }
    }
}

/// The files read for the names of the family's tools, with their text:
/// each file of the crate but this one, those the generator writes and the
/// cloud's example of a relay.
fn read_for_names() -> Vec<(PathBuf, String)> {
    let (generated, this_file, example) = (generated(), this_file(), relay_example());
    let mut paths = Vec::new();
    walk(
        crate_dir(),
        &|path: &Path| {
            generated.iter().any(|folder| path == folder) || path == this_file || path == example
        },
        &mut paths,
    );
    paths
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path).expect("a text file");
            (path, text)
        })
        .collect()
}

#[test]
fn the_code_names_no_tool_of_the_family() {
    let found = read_for_names();
    for read in [
        "src/lib.rs",
        "src/sync_bodies.rs",
        "src/socket.rs",
        "src/registry_statement.rs",
        "src/relay_offer.rs",
        "src/drives.rs",
        "src/resolve.rs",
        "src/id_key.rs",
        "src/make.rs",
        "src/joins.rs",
        "src/tests/socket.rs",
        "src/tests/registry_statement.rs",
        "src/tests/relay_offer.rs",
        "src/tests/drives.rs",
        "src/tests/resolve.rs",
        "src/tests/id_key.rs",
        "src/tests/make.rs",
        "src/tests/joins.rs",
        "tests/cloud.rs",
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
                .map(move |name| format!("{}: {name}", path.display()))
        })
        .collect();
    assert_eq!(named, Vec::<String>::new());
}

#[test]
fn the_crates_files_read_for_tool_names() {
    let (generated, this_file, example) = (generated(), this_file(), relay_example());
    let mut every = Vec::new();
    walk(crate_dir(), &|_: &Path| false, &mut every);
    for folder in &generated {
        assert!(
            every.iter().any(|path| path.starts_with(folder)),
            "the crate holds no file under {}",
            folder.display()
        );
    }
    assert!(
        every.contains(&example),
        "the crate holds no {}",
        example.display()
    );
    let under = |path: &PathBuf| generated.iter().any(|folder| path.starts_with(folder));
    let mut outside: Vec<PathBuf> = every
        .into_iter()
        .filter(|path| !under(path) && *path != this_file && *path != example)
        .collect();
    let mut read: Vec<PathBuf> = read_for_names().into_iter().map(|(path, _)| path).collect();
    assert!(
        !read.iter().any(under),
        "a file under a generated folder was read"
    );
    outside.sort();
    read.sort();
    assert_eq!(read, outside);
}

#[test]
fn a_tool_is_named_as_a_whole_word() {
    assert!(holds_word("an example-host's word", "example"));
    assert!(holds_word("the word, boomdrive.", "boomdrive"));
    assert!(!holds_word(
        "the statement in boomdrivedev/blueprints",
        "boomdrive"
    ));
    assert!(!holds_word("weir_attach_word", "attach"));
    assert!(!holds_word("a screw and soundings", "crew"));
}
