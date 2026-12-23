//! A schema set on a branch, run against git itself, the crate's seam with
//! the shared-branch write protocol: each test makes bare repositories in
//! temporary folders, lands sets on them through weir-branch's whole write
//! as another machine would, and reads them back through a copy whose
//! calls to the remote are counted
//! (weir-checks-and-publishes-each-schema-set,
//! weir-branch-reads-its-copy-and-a-write-fetches-only-after-a-refused-push,
//! a-released-schema-version-only-grows,
//! a-schema-version-is-marked-stable-only-with-the-files-it-had-on-beta,
//! a-write-lands-only-on-the-tip-it-was-checked-on). Every other test of
//! the crate's sets is a unit in `src`, starting no process
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_branch::{write_whole, Ask, Branch, Remote, Written};
use weir_schema::{
    beta_check, compare_sets, publish, published, set_at, BranchError, Publication, PublishAsk,
    PublishError, Published, Set, SetBranch, Tree,
};

/// The variables that would point git at another repository than the one
/// named.
const REDIRECTS: [&str; 7] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_COMMON_DIR",
    "GIT_QUARANTINE_PATH",
];

/// The address at which a counted copy reaches the stage's remote, through
/// no network.
const COUNTED: &str = "ssh://counted.invalid/remote.git";

/// Runs git in `git_dir` and gives what it printed, trimmed; fails the
/// test with git's words when git fails.
fn git(git_dir: &Path, args: &[&str]) -> String {
    let mut command = Command::new("git");
    command.arg("--git-dir").arg(git_dir).args(args);
    for name in REDIRECTS {
        command.env_remove(name);
    }
    let output = command
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::null())
        .output()
        .unwrap_or_else(|error| panic!("git is not on PATH: {error}"));
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .expect("git prints UTF-8")
        .trim()
        .to_string()
}

/// The machine's clock, in UTC.
fn now() -> OffsetDateTime {
    OffsetDateTime::now_utc()
}

/// A remote, a bare repository, and the copies that reach it, in one
/// temporary folder.
struct Stage {
    folder: tempfile::TempDir,
    remote: PathBuf,
}

impl Stage {
    fn new() -> Stage {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let remote = folder.path().join("remote.git");
        std::fs::create_dir_all(&remote).expect("the remote's folder");
        git(&remote, &["init", "--quiet", "--bare"]);
        Stage { folder, remote }
    }

    /// Lands `files` on the remote's `branch` as one whole write whose
    /// message is `what`, as another machine's writer would; gives the
    /// commit.
    fn land(&self, branch: &str, files: &[(&str, &str)], what: &str) -> String {
        let files: weir_branch::Files = files
            .iter()
            .map(|(path, text)| (path.to_string(), text.to_string()))
            .collect();
        let ask = Ask {
            what,
            who: "another machine",
            bound: None,
            stale_after: Duration::from_secs(60),
            clock: &now,
        };
        match write_whole(&Branch::local(branch, &self.remote), &ask, |_| {
            Ok(files.clone())
        }) {
            Ok(Written::Landed(landed)) => landed.commit,
            other => panic!("not landed: {other:?}"),
        }
    }

    /// The copy `name` of the remote, reached at [`COUNTED`]: a folder
    /// holding only a config whose `core.sshCommand` is the stage's
    /// counting script and whose `ssh.variant` is `simple`, so git runs the
    /// script once for each call, with no probe. No fetch has made it.
    fn counted(&self, name: &str) -> Remote {
        let script = self.folder.path().join("counted.sh");
        if !script.exists() {
            let calls = self.folder.path().join("calls");
            std::fs::write(
                &script,
                format!(
                    "#!/bin/sh\n\
                     unset {redirects}\n\
                     case \"$*\" in\n\
                     *git-upload-pack*) echo upload-pack >> '{calls}'; exec git upload-pack '{remote}' ;;\n\
                     *git-receive-pack*) echo receive-pack >> '{calls}'; exec git receive-pack '{remote}' ;;\n\
                     esac\n\
                     echo \"counted.sh: no such call: $*\" >&2\n\
                     exit 1\n",
                    redirects = REDIRECTS.join(" "),
                    calls = calls.display(),
                    remote = self.remote.display(),
                ),
            )
            .expect("the counting script");
            use std::os::unix::fs::PermissionsExt as _;
            std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755))
                .expect("the counting script made runnable");
        }
        let copy = self.folder.path().join(name);
        std::fs::create_dir_all(&copy).expect("the copy's folder");
        let config = copy.join("config");
        let command = format!("'{}'", script.display());
        for (key, value) in [
            ("core.sshCommand", command.as_str()),
            ("ssh.variant", "simple"),
        ] {
            let mut set = Command::new("git");
            for name in REDIRECTS {
                set.env_remove(name);
            }
            let status = set
                .arg("config")
                .arg("--file")
                .arg(&config)
                .args([key, value])
                .status()
                .expect("git config ran");
            assert!(status.success(), "git config {key} failed");
        }
        Remote::new(copy, COUNTED)
    }

    /// Each call the counted copies made of the remote, in order:
    /// `upload-pack` for a fetch, `receive-pack` for a push.
    fn calls(&self) -> Vec<String> {
        match std::fs::read_to_string(self.folder.path().join("calls")) {
            Ok(calls) => calls.lines().map(str::to_string).collect(),
            Err(_) => Vec::new(),
        }
    }
}

/// The set that `files` hold.
fn set(files: &[(&str, &str)]) -> Set {
    Set::new(
        files
            .iter()
            .fold(Tree::new(), |tree, (path, text)| tree.file(path, *text)),
    )
}

/// The files of a set, each path with its text.
fn files_of(set: &Set) -> Vec<(String, String)> {
    let mut files = Vec::new();
    for schema in set.schemas() {
        for version in set.versions(schema) {
            for (path, bytes) in set.files(schema, version) {
                files.push((
                    format!("{schema}/v{version}/{path}"),
                    String::from_utf8(bytes.to_vec()).expect("a UTF-8 file"),
                ));
            }
        }
    }
    files
}

const NOTE: &str = "{\"type\": \"object\"}\n";

/// [`NOTE`], marked skippable.
const MARKED: &str = "{\"x-skippable\": true, \"type\": \"object\"}\n";

// The set at a branch's head

#[test]
fn head_a_copy_behind_its_remote() {
    let stage = Stage::new();
    let a = stage.land(
        "stable",
        &[("stores/notes/v1/NoteWritten.schema.json", NOTE)],
        "the set of A",
    );
    let copy = stage.counted("copy");
    copy.fetch(&["stable"], &[]).unwrap();
    stage.land(
        "stable",
        &[("stores/notes/v2/NoteWritten.schema.json", NOTE)],
        "the set of B",
    );
    let calls = stage.calls();

    let head = set_at(&copy.branch("stable")).unwrap();

    assert_eq!(stage.calls(), calls, "the read called the remote");
    assert_eq!(head.commit, Some(a));
    assert_eq!(
        files_of(&head.set),
        [(
            "stores/notes/v1/NoteWritten.schema.json".to_string(),
            NOTE.to_string()
        )]
    );
}

#[test]
fn head_no_stable_branch() {
    let stage = Stage::new();
    stage.land(
        "beta",
        &[("stores/notes/v1/NoteWritten.schema.json", NOTE)],
        "a beta set",
    );
    let copy = stage.counted("copy");
    copy.fetch(&["stable"], &[]).unwrap();
    let calls = stage.calls();

    let head = set_at(&copy.branch("stable")).unwrap();

    assert_eq!(stage.calls(), calls, "the read called the remote");
    assert_eq!(head.commit, None);
    let candidate = set(&[("stores/notes/v1/NoteWritten.schema.json", NOTE)]);
    let compared = compare_sets(&head.set, "stable", &candidate);
    assert_eq!(compared.changes, []);
    assert_eq!(compared.versions, []);
    assert!(git(&stage.remote, &["for-each-ref", "refs/heads/stable"]).is_empty());
}

// The beta check

const OTHER: &str = "{\"type\": \"string\"}\n";

/// The beta check's lines for `candidate`, over the remote's `beta` in a
/// copy fetched just before, finding no call made by the check.
fn beta_lines(stage: &Stage, candidate: &Set) -> Vec<String> {
    let copy = stage.counted("copy");
    copy.fetch(&["beta"], &[]).unwrap();
    let calls = stage.calls();
    let not_held = beta_check(candidate, &copy.branch("beta")).unwrap();
    assert_eq!(stage.calls(), calls, "the beta check called the remote");
    not_held.iter().map(ToString::to_string).collect()
}

#[test]
fn beta_held_by_an_older_beta_set() {
    let stage = Stage::new();
    stage.land(
        "beta",
        &[("stores/notes/v2/NoteWritten.schema.json", NOTE)],
        "an older beta set",
    );
    stage.land(
        "beta",
        &[("stores/notes/v2/NoteWritten.schema.json", OTHER)],
        "the beta set at the head",
    );
    let candidate = set(&[("stores/notes/v2/NoteWritten.schema.json", NOTE)]);
    assert_eq!(beta_lines(&stage, &candidate), Vec::<String>::new());
}

#[test]
fn beta_held_only_with_other_files() {
    let stage = Stage::new();
    stage.land(
        "beta",
        &[("stores/notes/v2/NoteWritten.schema.json", OTHER)],
        "a beta set",
    );
    stage.land(
        "beta",
        &[
            ("stores/notes/v2/NoteWritten.schema.json", OTHER),
            ("stores/notes/v2/NoteArchived.schema.json", NOTE),
        ],
        "another beta set",
    );
    let candidate = set(&[("stores/notes/v2/NoteWritten.schema.json", NOTE)]);
    assert_eq!(
        beta_lines(&stage, &candidate),
        ["stores/notes: version 2: no set of the beta branch held it with these files"]
    );
}

#[test]
fn beta_a_version_of_a_set_that_beta_never_held_whole() {
    let stage = Stage::new();
    stage.land(
        "beta",
        &[
            ("stores/notes/v1/NoteWritten.schema.json", NOTE),
            ("stores/notes/v2/NoteWritten.schema.json", OTHER),
        ],
        "a beta set",
    );
    stage.land(
        "beta",
        &[
            ("stores/notes/v1/NoteWritten.schema.json", OTHER),
            ("stores/notes/v2/NoteWritten.schema.json", NOTE),
        ],
        "another beta set",
    );
    let candidate = set(&[
        ("stores/notes/v1/NoteWritten.schema.json", NOTE),
        ("stores/notes/v2/NoteWritten.schema.json", NOTE),
    ]);
    assert_eq!(beta_lines(&stage, &candidate), Vec::<String>::new());
}

#[test]
fn beta_no_beta_branch() {
    let stage = Stage::new();
    stage.land(
        "stable",
        &[("stores/notes/v1/NoteWritten.schema.json", NOTE)],
        "a stable set",
    );
    let candidate = set(&[
        ("stores/notes/v1/NoteWritten.schema.json", NOTE),
        ("stores/notes/v2/NoteWritten.schema.json", NOTE),
    ]);
    assert_eq!(
        beta_lines(&stage, &candidate),
        [
            "stores/notes: version 1: no set of the beta branch held it with these files",
            "stores/notes: version 2: no set of the beta branch held it with these files",
        ]
    );
}

// The publish

/// The commit `branch` of `git_dir` stands at, or none.
fn tip(git_dir: &Path, branch: &str) -> Option<String> {
    let listed = git(
        git_dir,
        &[
            "for-each-ref",
            "--format=%(objectname)",
            &format!("refs/heads/{branch}"),
        ],
    );
    (!listed.is_empty()).then_some(listed)
}

/// Each file at `commit` of `git_dir`, by path, with its text.
fn files_at(git_dir: &Path, commit: &str) -> Vec<(String, String)> {
    let listed = git(git_dir, &["ls-tree", "-r", "--name-only", commit]);
    listed
        .lines()
        .map(|path| {
            let text = git(git_dir, &["cat-file", "blob", &format!("{commit}:{path}")]);
            (path.to_string(), format!("{text}\n"))
        })
        .collect()
}

/// The parents of `commit`, in order.
fn parents(git_dir: &Path, commit: &str) -> Vec<String> {
    let line = git(git_dir, &["rev-list", "--parents", "-n", "1", commit]);
    line.split(' ').skip(1).map(str::to_string).collect()
}

/// The first line of `commit`'s message.
fn first_line(git_dir: &Path, commit: &str) -> String {
    git(git_dir, &["log", "-1", "--format=%s", commit])
}

/// A publish's first line, as a set landed by another machine names it.
fn published_as(version: &str, index: &str) -> String {
    format!("publish the schema set of {version} from the index {index}")
}

/// Publishes `set` onto `branch` as `version` from the index `index`
/// through the stage's copy `copy`.
fn publish_through(
    stage: &Stage,
    copy: &str,
    branch: SetBranch,
    set: &Set,
    version: &str,
    index: &str,
) -> Result<Published, PublishError> {
    let ask = PublishAsk {
        version,
        index,
        who: "a test",
        stale_after: Duration::from_secs(60),
        clock: &now,
    };
    publish(&stage.counted(copy), branch, set, &ask)
}

/// Each file of `files`, by path, with its text, in path order.
fn sorted(files: &[(&str, &str)]) -> Vec<(String, String)> {
    let mut files: Vec<(String, String)> = files
        .iter()
        .map(|(path, text)| (path.to_string(), text.to_string()))
        .collect();
    files.sort();
    files
}

fn landed(published: Result<Published, PublishError>) -> String {
    match published {
        Ok(Published::Landed(commit)) => commit,
        other => panic!("not landed: {other:?}"),
    }
}

#[test]
fn publish_a_set_replaces_the_set_before() {
    let stage = Stage::new();
    let before = stage.land(
        "beta",
        &[
            ("stores/notes/v1/NoteWritten.schema.json", NOTE),
            ("stores/old/v1/OldWritten.schema.json", NOTE),
        ],
        &published_as("v1.8.3", "sha256:0a0a"),
    );
    let files = [
        ("stores/notes/v1/NoteWritten.schema.json", NOTE),
        ("stores/notes/v2/NoteWritten.schema.json", OTHER),
        ("LICENSE", "a licence\n"),
    ];

    let commit = landed(publish_through(
        &stage,
        "copy",
        SetBranch::Beta,
        &set(&files),
        "v1.9.0",
        "sha256:ab12",
    ));

    assert_eq!(tip(&stage.remote, "beta"), Some(commit.clone()));
    assert_eq!(parents(&stage.remote, &commit), [before]);
    assert_eq!(files_at(&stage.remote, &commit), sorted(&files));
    assert_eq!(
        first_line(&stage.remote, &commit),
        "publish the schema set of v1.9.0 from the index sha256:ab12"
    );
}

#[test]
fn publish_a_set_that_holds_a_marked_event() {
    let stage = Stage::new();
    let files = [
        ("stores/notes/v1/NoteArchived.schema.json", MARKED),
        ("stores/notes/v1/NoteWritten.schema.json", NOTE),
    ];

    let commit = landed(publish_through(
        &stage,
        "copy",
        SetBranch::Beta,
        &set(&files),
        "v1.9.0",
        "sha256:ab12",
    ));

    assert_eq!(tip(&stage.remote, "beta"), Some(commit.clone()));
    assert_eq!(files_at(&stage.remote, &commit), sorted(&files));
}

#[test]
fn publish_the_first_set_of_a_branch() {
    let stage = Stage::new();
    let files = [("stores/notes/v1/NoteWritten.schema.json", NOTE)];

    let commit = landed(publish_through(
        &stage,
        "copy",
        SetBranch::Beta,
        &set(&files),
        "v1.9.0",
        "sha256:ab12",
    ));

    assert_eq!(tip(&stage.remote, "beta"), Some(commit.clone()));
    assert!(parents(&stage.remote, &commit).is_empty());
    assert_eq!(files_at(&stage.remote, &commit), sorted(&files));
}

#[test]
fn publish_a_beta_version_changes() {
    let stage = Stage::new();
    let before = stage.land(
        "beta",
        &[("stores/notes/v2/NoteWritten.schema.json", NOTE)],
        &published_as("v1.8.3", "sha256:0a0a"),
    );
    let files = [("stores/notes/v2/NoteWritten.schema.json", OTHER)];

    let commit = landed(publish_through(
        &stage,
        "copy",
        SetBranch::Beta,
        &set(&files),
        "v1.9.0",
        "sha256:ab12",
    ));

    assert_eq!(parents(&stage.remote, &commit), [before]);
    assert_eq!(files_at(&stage.remote, &commit), sorted(&files));
}

#[test]
fn publish_the_same_set_again() {
    let stage = Stage::new();
    let files = [("stores/notes/v1/NoteWritten.schema.json", NOTE)];
    let first = landed(publish_through(
        &stage,
        "one",
        SetBranch::Beta,
        &set(&files),
        "v1.9.0",
        "sha256:ab12",
    ));

    let again = publish_through(
        &stage,
        "two",
        SetBranch::Beta,
        &set(&files),
        "v1.9.0",
        "sha256:ab12",
    );

    assert_eq!(
        again,
        Ok(Published::Held {
            at: Some(first.clone())
        })
    );
    assert_eq!(tip(&stage.remote, "beta"), Some(first));
}

#[test]
fn publish_the_same_files_as_another_version() {
    let stage = Stage::new();
    let files = [("stores/notes/v1/NoteWritten.schema.json", NOTE)];
    let first = stage.land("beta", &files, &published_as("v1.8.3", "sha256:ab12"));

    let commit = landed(publish_through(
        &stage,
        "copy",
        SetBranch::Beta,
        &set(&files),
        "v1.9.0",
        "sha256:ab12",
    ));

    assert_eq!(
        parents(&stage.remote, &commit),
        std::slice::from_ref(&first)
    );
    assert_eq!(
        git(&stage.remote, &["rev-parse", &format!("{commit}^{{tree}}")]),
        git(&stage.remote, &["rev-parse", &format!("{first}^{{tree}}")])
    );
    assert_eq!(
        first_line(&stage.remote, &commit),
        "publish the schema set of v1.9.0 from the index sha256:ab12"
    );
}

// A publish onto stable

/// The lines of a refused publish, or a failure where it was not refused.
fn refused(published: Result<Published, PublishError>) -> Vec<String> {
    match published {
        Err(refused @ PublishError::Refused { .. }) => refused.lines(),
        other => panic!("not refused: {other:?}"),
    }
}

#[test]
fn stable_a_stable_version_changed() {
    let stage = Stage::new();
    let a = stage.land(
        "stable",
        &[("stores/notes/v1/NoteWritten.schema.json", NOTE)],
        &published_as("v1.8.3", "sha256:0a0a"),
    );
    let files = [("stores/notes/v1/NoteWritten.schema.json", OTHER)];
    stage.land("beta", &files, &published_as("v1.9.0", "sha256:ab12"));

    let lines = refused(publish_through(
        &stage,
        "copy",
        SetBranch::Stable,
        &set(&files),
        "v1.9.0",
        "sha256:ab12",
    ));

    assert_eq!(
        lines,
        [format!(
            "stores/notes: v1.NoteWritten: changed since the stable set stable at {a}"
        )]
    );
    assert_eq!(tip(&stage.remote, "stable"), Some(a));
}

#[test]
fn stable_a_mark_put_on_a_stable_event() {
    let stage = Stage::new();
    let a = stage.land(
        "stable",
        &[("stores/notes/v1/NoteWritten.schema.json", NOTE)],
        &published_as("v1.8.3", "sha256:0a0a"),
    );
    let files = [("stores/notes/v1/NoteWritten.schema.json", MARKED)];
    stage.land("beta", &files, &published_as("v1.9.0", "sha256:ab12"));

    let lines = refused(publish_through(
        &stage,
        "copy",
        SetBranch::Stable,
        &set(&files),
        "v1.9.0",
        "sha256:ab12",
    ));

    assert_eq!(
        lines,
        [format!(
            "stores/notes: v1.NoteWritten: changed since the stable set stable at {a}"
        )]
    );
    assert_eq!(tip(&stage.remote, "stable"), Some(a));
}

#[test]
fn stable_a_stable_version_grown() {
    let stage = Stage::new();
    stage.land(
        "stable",
        &[("stores/notes/v1/NoteWritten.schema.json", NOTE)],
        &published_as("v1.8.3", "sha256:0a0a"),
    );
    let files = [
        ("stores/notes/v1/NoteWritten.schema.json", NOTE),
        ("stores/notes/v1/NoteArchived.schema.json", NOTE),
    ];
    stage.land("beta", &files, &published_as("v1.9.0", "sha256:ab12"));

    let commit = landed(publish_through(
        &stage,
        "copy",
        SetBranch::Stable,
        &set(&files),
        "v1.9.0",
        "sha256:ab12",
    ));

    assert_eq!(tip(&stage.remote, "stable"), Some(commit.clone()));
    assert_eq!(files_at(&stage.remote, &commit), sorted(&files));
}

#[test]
fn stable_a_version_that_no_beta_set_held() {
    let stage = Stage::new();
    stage.land(
        "beta",
        &[("stores/notes/v1/NoteWritten.schema.json", NOTE)],
        &published_as("v1.8.3", "sha256:0a0a"),
    );
    let a = stage.land(
        "stable",
        &[("stores/notes/v1/NoteWritten.schema.json", NOTE)],
        &published_as("v1.8.3", "sha256:0a0a"),
    );
    let files = [
        ("stores/notes/v1/NoteWritten.schema.json", NOTE),
        ("stores/notes/v3/NoteWritten.schema.json", NOTE),
    ];

    let lines = refused(publish_through(
        &stage,
        "copy",
        SetBranch::Stable,
        &set(&files),
        "v1.9.0",
        "sha256:ab12",
    ));

    assert_eq!(
        lines,
        ["stores/notes: version 3: no set of the beta branch held it with these files"]
    );
    assert_eq!(tip(&stage.remote, "stable"), Some(a));
}

#[test]
fn stable_a_stable_branch_that_moved() {
    let stage = Stage::new();
    stage.land(
        "stable",
        &[("stores/notes/v1/NoteWritten.schema.json", NOTE)],
        &published_as("v1.8.3", "sha256:0a0a"),
    );
    let files = [
        ("stores/notes/v1/NoteWritten.schema.json", NOTE),
        ("stores/notes/v2/NoteWritten.schema.json", OTHER),
    ];
    stage.land("beta", &files, &published_as("v1.9.0", "sha256:ab12"));
    // Another machine, through a copy of its own that holds `stable` at A.
    let other = Remote::new(
        stage.folder.path().join("other"),
        stage.remote.to_str().expect("a UTF-8 path"),
    );
    other.fetch(&["stable"], &[]).unwrap();
    let b = RefCell::new(None);
    // The clock is first read as the publish takes the writers' lock, after
    // its fetch and before it reads the copy: the other machine's set lands
    // there, so the copy holds `stable` at A while the remote stands at B.
    let clock = || {
        if b.borrow().is_none() {
            let files: weir_branch::Files = [
                ("stores/notes/v1/NoteWritten.schema.json", NOTE),
                ("stores/notes/v2/NoteWritten.schema.json", NOTE),
            ]
            .iter()
            .map(|(path, text)| (path.to_string(), text.to_string()))
            .collect();
            let what = published_as("v1.8.4", "sha256:0b0b");
            let ask = Ask {
                what: &what,
                who: "another machine",
                bound: None,
                stale_after: Duration::from_secs(60),
                clock: &now,
            };
            match write_whole(&other.branch("stable"), &ask, |_| Ok(files.clone())) {
                Ok(Written::Landed(landed)) => *b.borrow_mut() = Some(landed.commit),
                landed => panic!("the other machine's set did not land: {landed:?}"),
            }
        }
        now()
    };
    let ask = PublishAsk {
        version: "v1.9.0",
        index: "sha256:ab12",
        who: "a test",
        stale_after: Duration::from_secs(60),
        clock: &clock,
    };

    let published = publish(
        &stage.counted("copy"),
        SetBranch::Stable,
        &set(&files),
        &ask,
    );

    let b = b.take().expect("the other machine's set landed");
    assert_eq!(
        refused(published),
        [format!(
            "stores/notes: v2.NoteWritten: changed since the stable set stable at {b}"
        )]
    );
    assert_eq!(
        stage.calls(),
        ["upload-pack", "receive-pack", "upload-pack"]
    );
    assert_eq!(tip(&stage.remote, "stable"), Some(b));
}

#[test]
fn stable_a_publish_onto_stable_through_a_new_copy() {
    let stage = Stage::new();
    let files = [("stores/notes/v1/NoteWritten.schema.json", NOTE)];
    let beta = stage.land("beta", &files, &published_as("v1.9.0", "sha256:ab12"));
    let copy = stage.counted("copy");
    assert!(!copy.cache().join("HEAD").exists(), "a fetch made the copy");
    let ask = PublishAsk {
        version: "v1.9.0",
        index: "sha256:ab12",
        who: "a test",
        stale_after: Duration::from_secs(60),
        clock: &now,
    };

    let commit = landed(publish(&copy, SetBranch::Stable, &set(&files), &ask));

    assert_eq!(stage.calls(), ["upload-pack", "receive-pack"]);
    assert_eq!(tip(&stage.remote, "stable"), Some(commit));
    assert_eq!(git(copy.cache(), &["rev-parse", "refs/weir/beta"]), beta);
}

// The version a branch's head names

/// What `branch`'s head names, read from a copy fetched just before,
/// finding no call made by the read.
fn head_names(stage: &Stage, branch: &str) -> Result<Option<Publication>, BranchError> {
    let copy = stage.counted("copy");
    copy.fetch(&[branch], &[]).unwrap();
    let calls = stage.calls();
    let named = published(&copy.branch(branch));
    assert_eq!(stage.calls(), calls, "the read called the remote");
    named
}

#[test]
fn published_after_a_publish() {
    let stage = Stage::new();
    let files = [("stores/notes/v1/NoteWritten.schema.json", NOTE)];
    let made = OffsetDateTime::parse("2026-12-15T10:00:00Z", &Rfc3339).unwrap();
    let clock = || made;
    let ask = PublishAsk {
        version: "v1.9.0",
        index: "sha256:ab12",
        who: "a test",
        stale_after: Duration::from_secs(60),
        clock: &clock,
    };
    let commit = landed(publish(
        &stage.counted("one"),
        SetBranch::Beta,
        &set(&files),
        &ask,
    ));

    assert_eq!(
        head_names(&stage, "beta"),
        Ok(Some(Publication {
            commit,
            version: "v1.9.0".to_string(),
            index: "sha256:ab12".to_string(),
            at: made,
        }))
    );
}

#[test]
fn published_no_branch() {
    let stage = Stage::new();
    stage.land(
        "beta",
        &[("stores/notes/v1/NoteWritten.schema.json", NOTE)],
        &published_as("v1.9.0", "sha256:ab12"),
    );
    assert_eq!(head_names(&stage, "stable"), Ok(None));
}

#[test]
fn published_a_commit_that_no_publish_made() {
    let stage = Stage::new();
    let commit = stage.land("beta", &[("LICENSE", "a licence\n")], "add the license");

    let failed = head_names(&stage, "beta").unwrap_err();

    assert_eq!(
        failed.to_string(),
        format!(
            "the commit {commit} is no publish of a schema set: its message begins `add the license`"
        )
    );
}

#[test]
fn published_a_commit_that_names_an_archive() {
    let stage = Stage::new();
    let commit = stage.land(
        "beta",
        &[("stores/notes/v1/NoteWritten.schema.json", NOTE)],
        "publish the schema set of v1.9.0 from the archive sha256:ab12",
    );

    let failed = head_names(&stage, "beta").unwrap_err();

    assert_eq!(
        failed,
        BranchError::NotPublished {
            commit: commit.clone(),
            line: "publish the schema set of v1.9.0 from the archive sha256:ab12".to_string(),
        }
    );
    assert!(failed.to_string().contains(&commit), "{failed}");
}
