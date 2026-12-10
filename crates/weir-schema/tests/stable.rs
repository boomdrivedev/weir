//! The stable check reads the stable release before through git, from the
//! repository that holds the schema's folder
//! (weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).
//! A seam test: each makes git repositories in temporary folders, and each
//! git run of a test's own shuts out the host's git configuration, signs
//! nothing and commits as the test's own identity
//! (logic-is-tested-as-units-and-few-tests-run-the-binary). One test sets
//! the variables that point git at another repository for the whole
//! process, so each git run of the tests' own removes them.

use std::path::{Path, PathBuf};
use std::process::Command;

use weir_schema::{stable, Failure, Stable};

/// The variables that would point git at another repository than the one
/// a test names.
const REDIRECTS: [&str; 7] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_COMMON_DIR",
    "GIT_QUARANTINE_PATH",
];

/// The schema's folder in each test's repository.
const SCHEMA: &str = "crates/notes/schema";

/// An event's file of the notes' store, holding `text` as its title.
fn event(title: &str) -> String {
    format!(
        "{{\"$schema\": \"https://json-schema.org/draft/2020-12/schema\", \"title\": \"{title}\", \"x-permission\": \"note.write\", \"type\": \"object\", \"additionalProperties\": false}}\n"
    )
}

/// Runs git in `dir`, as the test's own identity and with the host's
/// configuration shut out, and gives what it printed, trimmed; fails the
/// test with git's words where git fails.
fn git(dir: &Path, args: &[&str]) -> String {
    let mut command = Command::new("git");
    command
        .args(["-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false"])
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("GIT_AUTHOR_NAME", "Notes Test")
        .env("GIT_AUTHOR_EMAIL", "notes@example.invalid")
        .env("GIT_COMMITTER_NAME", "Notes Test")
        .env("GIT_COMMITTER_EMAIL", "notes@example.invalid")
        .env("LC_ALL", "C");
    for name in REDIRECTS {
        command.env_remove(name);
    }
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

/// A git repository in a temporary folder, on the branch `main`.
struct Repository {
    _folder: tempfile::TempDir,
    root: PathBuf,
}

impl Repository {
    fn new() -> Repository {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path().join("notes");
        std::fs::create_dir(&root).unwrap();
        git(&root, &["init", "-q", "-b", "main"]);
        Repository {
            _folder: folder,
            root,
        }
    }

    /// The schema's folder.
    fn schema(&self) -> PathBuf {
        self.root.join(SCHEMA)
    }

    /// Writes `text` at `path` in the schema's folder.
    fn write(&self, path: &str, text: &str) {
        let path = self.schema().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    /// Commits every file, and gives the commit's id.
    fn commit(&self, message: &str) -> String {
        git(&self.root, &["add", "-A"]);
        git(&self.root, &["commit", "-q", "-m", message]);
        git(&self.root, &["rev-parse", "HEAD"])
    }

    fn git(&self, args: &[&str]) -> String {
        git(&self.root, args)
    }

    /// The stable check's answer, which must be one.
    fn stable(&self, release: &str) -> Stable {
        match stable(&self.schema(), release) {
            Ok(stable) => stable,
            Err(failure) => panic!("failed: {failure}"),
        }
    }
}

/// Each difference's line.
fn lines(stable: &Stable) -> Vec<String> {
    stable.changes.iter().map(ToString::to_string).collect()
}

#[test]
fn reads_a_schemas_folder_below_the_repositorys_root() {
    let repository = Repository::new();
    repository.write("v1/NoteWritten.schema.json", &event("a note written"));
    repository.commit("the notes' schema");
    repository.git(&["tag", "v0.1.0"]);
    let alike = repository.stable("v0.1.0");
    assert_eq!(alike.versions, [1]);
    assert_eq!(lines(&alike), Vec::<String>::new());
    repository.write("v1/NoteWritten.schema.json", &event("a note, written"));
    assert_eq!(
        lines(&repository.stable("v0.1.0")),
        ["v1.NoteWritten: changed since the stable release v0.1.0"]
    );
}

#[test]
fn reads_a_release_commit_off_the_main_branch() {
    let repository = Repository::new();
    repository.write("v1/NoteWritten.schema.json", &event("a note written"));
    repository.commit("the notes' schema");
    repository.git(&["checkout", "-q", "--detach"]);
    repository.write("v1/NoteWritten.schema.json", &event("a note, released"));
    repository.commit("release v0.1.0");
    repository.git(&["tag", "v0.1.0"]);
    repository.git(&["checkout", "-q", "main"]);
    assert_eq!(repository.git(&["branch", "--contains", "v0.1.0"]), "");
    assert_eq!(
        lines(&repository.stable("v0.1.0")),
        ["v1.NoteWritten: changed since the stable release v0.1.0"],
        "the check read main's tree, not the release commit's"
    );
    repository.write("v1/NoteWritten.schema.json", &event("a note, released"));
    let alike = repository.stable("v0.1.0");
    assert_eq!(alike.versions, [1]);
    assert_eq!(lines(&alike), Vec::<String>::new());
}

#[test]
fn reads_an_annotated_tag() {
    let repository = Repository::new();
    repository.write("v1/NoteWritten.schema.json", &event("a note written"));
    repository.commit("the notes' schema");
    repository.git(&["tag", "-a", "v0.1.0", "-m", "v0.1.0"]);
    let alike = repository.stable("v0.1.0");
    assert_eq!(alike.versions, [1]);
    assert_eq!(lines(&alike), Vec::<String>::new());
    repository.write("v1/NoteArchived.schema.json", &event("a note archived"));
    assert_eq!(
        lines(&repository.stable("v0.1.0")),
        ["v1.NoteArchived: added to version 1 since the stable release v0.1.0"]
    );
}

#[test]
fn reads_a_commit_given_by_its_id() {
    let repository = Repository::new();
    repository.write("v1/NoteWritten.schema.json", &event("a note written"));
    let id = repository.commit("the notes' schema");
    repository.git(&["tag", "v0.1.0"]);
    repository.write("v1/NoteWritten.schema.json", &event("a note, written"));
    let by_tag = repository.stable("v0.1.0");
    let by_id = repository.stable(&id);
    assert_eq!(by_id.versions, by_tag.versions);
    assert_eq!(
        lines(&by_id),
        [format!(
            "v1.NoteWritten: changed since the stable release {id}"
        )]
    );
}

#[test]
fn reads_when_gits_environment_names_another_repository() {
    let repository = Repository::new();
    repository.write("v1/NoteWritten.schema.json", &event("a note written"));
    repository.commit("the notes' schema");
    repository.git(&["tag", "v0.1.0"]);
    let other = Repository::new();
    other.write("v1/NoteWritten.schema.json", &event("another note"));
    other.write("v2/NoteWritten.schema.json", &event("another note"));
    other.commit("another schema");
    other.git(&["tag", "v0.1.0"]);
    let git_dir = other.root.join(".git");

    std::env::set_var("GIT_DIR", &git_dir);
    std::env::set_var("GIT_INDEX_FILE", git_dir.join("index"));
    let answer = stable(&repository.schema(), "v0.1.0");
    std::env::remove_var("GIT_DIR");
    std::env::remove_var("GIT_INDEX_FILE");

    let answer = answer.unwrap_or_else(|failure| panic!("failed: {failure}"));
    assert_eq!(answer.versions, [1], "the check read the other repository");
    assert_eq!(lines(&answer), Vec::<String>::new());
}

/// The failure of the stable check over the schema's folder at `schema`,
/// which must name the folder and `release`, and its line.
fn refused(schema: &Path, release: &str) -> String {
    let failure = match stable(schema, release) {
        Ok(stable) => panic!("not refused: {stable:#?}"),
        Err(failure) => failure,
    };
    let Failure::Repository {
        folder, revision, ..
    } = &failure
    else {
        panic!("another failure: {failure:#?}");
    };
    assert_eq!(folder, schema);
    assert_eq!(revision, release);
    let line = failure.to_string();
    assert!(!line.contains('\n'), "{line}");
    assert!(line.contains(&schema.display().to_string()), "{line}");
    assert!(line.contains(release), "{line}");
    line
}

/// Each entry under `folder`, `.git` among them, by its path.
fn entries(folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut stack = vec![folder.to_path_buf()];
    while let Some(path) = stack.pop() {
        if path.is_dir() {
            for entry in std::fs::read_dir(&path).unwrap() {
                stack.push(entry.unwrap().path());
            }
        }
        found.push(path);
    }
    found.sort();
    found
}

#[test]
fn names_a_folder_in_no_repository() {
    let folder = tempfile::tempdir().unwrap();
    let schema = folder.path().join("schema");
    std::fs::create_dir_all(schema.join("v1")).unwrap();
    std::fs::write(
        schema.join("v1/NoteWritten.schema.json"),
        event("a note written"),
    )
    .unwrap();
    let line = refused(&schema, "v0.1.0");
    assert!(line.contains("not a git repository"), "{line}");
}

#[test]
fn names_a_revision_that_names_no_commit() {
    let repository = Repository::new();
    repository.write("v1/NoteWritten.schema.json", &event("a note written"));
    repository.commit("the notes' schema");
    repository.git(&["tag", "v0.1.0"]);
    refused(&repository.schema(), "v9.9.9");
}

#[test]
fn names_a_revision_written_as_an_option() {
    let repository = Repository::new();
    repository.write("v1/NoteWritten.schema.json", &event("a note written"));
    repository.commit("the notes' schema");
    repository.git(&["tag", "v0.1.0"]);
    let before = entries(&repository.root);
    refused(&repository.schema(), "--output=x");
    assert_eq!(entries(&repository.root), before, "a file was made");
}
