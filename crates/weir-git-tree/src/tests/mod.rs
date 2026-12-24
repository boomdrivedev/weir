//! The crate's tests, each named for its scenario. They run git over
//! checkouts made in temporary folders, with the host's git configuration
//! shut out, and read nothing of this repository's own
//! (a-test-tasks-key-changes-only-with-what-its-tests-read).

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::git::Environment;
use crate::Build;

mod asking;
mod chosen;
mod lines;
mod names;
mod one_id;
mod program;
mod tree_id;
mod watched;

/// This process's environment with no checkout named in it, git's
/// configuration none but the checkout's own, and an author, a committer and
/// dates that never change, so a commit is the same at each run.
fn environment() -> Environment {
    let own = [
        ("GIT_CONFIG_GLOBAL", "/dev/null"),
        ("GIT_CONFIG_SYSTEM", "/dev/null"),
        ("GIT_AUTHOR_NAME", "A Test"),
        ("GIT_AUTHOR_EMAIL", "test@example.invalid"),
        ("GIT_AUTHOR_DATE", "2001-02-03T04:05:06Z"),
        ("GIT_COMMITTER_NAME", "A Test"),
        ("GIT_COMMITTER_EMAIL", "test@example.invalid"),
        ("GIT_COMMITTER_DATE", "2001-02-03T04:05:06Z"),
        ("LC_ALL", "C"),
    ];
    std::env::vars_os()
        .filter(|(name, _)| {
            let name = name.to_string_lossy();
            !name.starts_with("GIT_") && name != "TOOL_TREE"
        })
        .chain(own.map(|(name, value)| (name.into(), value.into())))
        .collect()
}

/// `environment` with `name` set to `value`.
fn with(mut environment: Environment, name: &str, value: impl Into<OsString>) -> Environment {
    environment.push((name.into(), value.into()));
    environment
}

/// Runs git in `folder` and gives what it printed, trimmed.
fn git(folder: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(folder)
        .env_clear()
        .envs(environment())
        .output()
        .unwrap_or_else(|error| panic!("git did not run: {error}"));
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().to_string()
}

/// A checkout in a temporary folder, and beside it a folder for the build.
struct Scratch(tempfile::TempDir);

impl Scratch {
    /// A folder that no checkout holds.
    fn folder() -> Scratch {
        let scratch = Scratch(tempfile::tempdir().unwrap());
        fs::create_dir(scratch.root()).unwrap();
        scratch
    }

    /// A checkout on the branch `main` with one commit of the program's
    /// file, `crates/tool/main.rs`, and a document, `README.md`.
    fn checkout() -> Scratch {
        let scratch = Scratch::folder();
        git(&scratch.root(), &["init", "-q", "-b", "main"]);
        scratch.write("crates/tool/main.rs", "fn main() {}\n");
        scratch.write("README.md", "A tool.\n");
        git(&scratch.root(), &["add", "."]);
        scratch.commit("the first commit");
        scratch
    }

    fn root(&self) -> PathBuf {
        self.0.path().join("checkout")
    }

    fn write(&self, name: &str, text: &str) {
        let path = self.root().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    /// Commits each change of a tracked file, or the same files again.
    fn commit(&self, message: &str) {
        git(
            &self.root(),
            &["commit", "-q", "-a", "--allow-empty", "-m", message],
        );
    }

    /// The tree of HEAD's commit.
    fn heads_tree(&self) -> String {
        git(&self.root(), &["rev-parse", "HEAD^{tree}"])
    }

    /// The build of the tool in the checkout's root.
    fn build(&self) -> Build {
        Build {
            name: "TOOL".to_string(),
            folder: self.root(),
            scratch: self.0.path().join("out/weir-git-tree"),
            compiler: "rustc".into(),
            target: "a-target".to_string(),
            environment: environment(),
        }
    }

    fn tree_id(&self) -> String {
        self.build().tree_id().unwrap()
    }
}
