//! The crate's code starts no runtime and no thread, and runs no part of a
//! call as a blocking task of its own: each call runs on its caller's
//! tokio runtime
//! (weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy,
//! no-crate-keeps-state-or-outlives-its-call). The check reads every source
//! file under `src` but the crate's tests, this file among them, as
//! weir-bounded's check reads its own: the tests' stand-in Worker serves on
//! a thread of the test's own, and a test sets a halt from one.

use std::fs;
use std::path::{Path, PathBuf};

/// The calls that start a runtime, block a thread on a future, run a
/// blocking task or start a thread.
const STARTS: [&str; 6] = [
    "Runtime::new",
    "runtime::Builder",
    "block_on",
    "spawn_blocking",
    "thread::spawn",
    "thread::Builder",
];

/// Every source file under the crate's `src` but its tests, with its text.
fn sources() -> Vec<(PathBuf, String)> {
    fn walk(folder: &Path, found: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(folder).expect("the crate's sources") {
            let path = entry.expect("a source's entry").path();
            if path == Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tests") {
                continue;
            }
            if path.is_dir() {
                walk(&path, found);
            } else {
                found.push(path);
            }
        }
    }
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut found = Vec::new();
    walk(&src, &mut found);
    found
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path).expect("a UTF-8 source");
            (path, text)
        })
        .collect()
}

#[test]
fn the_crate_starts_no_runtime() {
    let sources = sources();
    for read in [
        "src/lib.rs",
        "src/calls.rs",
        "src/tokens.rs",
        "src/keychain.rs",
    ] {
        assert!(
            sources.iter().any(|(path, _)| path.ends_with(read)),
            "{read} was not read"
        );
    }
    let mut started = Vec::new();
    for (path, text) in &sources {
        for call in STARTS {
            if text.contains(call) {
                started.push(format!("{} holds `{call}`", path.display()));
            }
        }
    }
    assert!(started.is_empty(), "{}", started.join("; "));
}
