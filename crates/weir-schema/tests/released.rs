//! The released check over git repositories made in temporary folders: it
//! reads the releases of the repository that holds the schema's folder, at
//! the folder's path in it, whatever git's environment names, and names a
//! folder in no repository
//! (weir-schema-holds-each-released-version-to-its-first-release-tag-through-git).
//!
//! Each git run of the tests' own shuts out the host's configuration, signs
//! nothing and commits as the tests' own identity. One test sets git's
//! variables for the process, so the tests run one at a time.

use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::{Mutex, MutexGuard, PoisonError};

use weir_schema::{released, Failure, Released};

/// The variables that would point the tests' own git at another
/// repository than the one each names.
const REDIRECTS: [&str; 7] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_COMMON_DIR",
    "GIT_QUARANTINE_PATH",
];

/// The schema's folder in each repository the tests make.
const SCHEMA: &str = "crates/notes/schema";

const WRITTEN: &str = r#"{"type":"object","x-permission":"note.write"}"#;
const EDITED: &str = r#"{"type":"object","x-permission":"note.edit"}"#;

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

fn one_at_a_time() -> MutexGuard<'static, ()> {
    ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Runs git in `at` and gives what it printed, trimmed; fails the test
/// with git's words where git fails.
fn git(at: &Path, args: &[&str]) -> String {
    let mut command = Command::new("git");
    command
        .current_dir(at)
        .args(["-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false"])
        .args(args);
    for name in REDIRECTS {
        command.env_remove(name);
    }
    command
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("GIT_AUTHOR_NAME", "Notes Test")
        .env("GIT_AUTHOR_EMAIL", "notes@example.invalid")
        .env("GIT_COMMITTER_NAME", "Notes Test")
        .env("GIT_COMMITTER_EMAIL", "notes@example.invalid")
        .env("LC_ALL", "C");
    let output = command
        .output()
        .unwrap_or_else(|error| panic!("git is not on PATH: {error}"));
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

/// A repository in a temporary folder, on the branch `main`.
fn repository() -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    git(folder.path(), &["init", "-q", "-b", "main"]);
    folder
}

/// Writes each file of `files` by its path in the repository at `root`,
/// commits every change, and gives the commit.
fn commit(root: &Path, files: &[(&str, &str)], message: &str) -> String {
    for (path, text) in files {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", message]);
    git(root, &["rev-parse", "HEAD"])
}

fn event(version: u32, name: &str) -> String {
    format!("{SCHEMA}/v{version}/{name}.schema.json")
}

/// Each version compared, with its first release.
fn compared(released: &Released) -> Vec<(u32, &str)> {
    released
        .versions
        .iter()
        .map(|version| (version.number, version.release.as_str()))
        .collect()
}

fn lines(released: &Released) -> Vec<String> {
    released.changes.iter().map(ToString::to_string).collect()
}

const CHANGED: &str =
    "v1.NoteWritten: changed in version 1 since v0.1.0, the first release that carries it";

#[test]
fn a_schemas_folder_below_the_repositorys_root() {
    let _one = one_at_a_time();
    let repo = repository();
    let root = repo.path();
    let beside = "crates/notes/schema.old/v2/NoteArchived.schema.json";
    commit(
        root,
        &[(&event(1, "NoteWritten"), WRITTEN), (beside, WRITTEN)],
        "notes",
    );
    git(root, &["tag", "v0.1.0"]);
    let schema = root.join(SCHEMA);
    let held = released(&schema).unwrap();
    assert_eq!(compared(&held), [(1, "v0.1.0")]);
    assert_eq!(lines(&held), Vec::<String>::new());

    fs::write(root.join(event(1, "NoteWritten")), EDITED).unwrap();
    assert_eq!(lines(&released(&schema).unwrap()), [CHANGED]);
}

#[test]
fn a_release_commit_off_the_main_branch() {
    let _one = one_at_a_time();
    let repo = repository();
    let root = repo.path();
    commit(root, &[(&event(1, "NoteWritten"), EDITED)], "notes");
    git(root, &["checkout", "-q", "--detach"]);
    let release = commit(
        root,
        &[(&event(1, "NoteWritten"), WRITTEN)],
        "release 0.1.0",
    );
    git(root, &["tag", "v0.1.0"]);
    git(root, &["checkout", "-q", "main"]);
    assert_eq!(git(root, &["branch", "--contains", &release]), "");

    let held = released(&root.join(SCHEMA)).unwrap();
    assert_eq!(compared(&held), [(1, "v0.1.0")]);
    assert_eq!(lines(&held), [CHANGED]);
}

#[test]
fn an_annotated_tag() {
    let _one = one_at_a_time();
    let repo = repository();
    let root = repo.path();
    commit(root, &[(&event(1, "NoteWritten"), WRITTEN)], "notes");
    git(root, &["tag", "-a", "v0.1.0", "-m", "release 0.1.0"]);
    let schema = root.join(SCHEMA);
    let held = released(&schema).unwrap();
    assert_eq!(compared(&held), [(1, "v0.1.0")]);
    assert_eq!(lines(&held), Vec::<String>::new());

    fs::write(root.join(event(1, "NoteWritten")), EDITED).unwrap();
    assert_eq!(lines(&released(&schema).unwrap()), [CHANGED]);
}
