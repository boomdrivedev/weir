//! The revision the binary names in place of any version
//! (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree):
//! the commit a folder's checkout is at, the files whose change moves it,
//! and the revision chosen from a given value and the checkout. HEAD's
//! file moves on a checkout, and the file of the branch HEAD names moves
//! on a commit or a reset while HEAD's stays as it was. A branch git holds
//! only packed has no file of its own, and a build that watches a missing
//! file runs its script every time, so it still names the right commit.
//! The build script and the crate's tests both include this file.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The revision a build names: `given` where it is not empty, else the
/// commit `dir`'s checkout is at, else `unknown`.
pub fn chosen(given: Option<&str>, dir: &Path) -> String {
    given
        .filter(|given| !given.is_empty())
        .map(str::to_string)
        .or_else(|| head(dir))
        .unwrap_or_else(|| "unknown".to_string())
}

/// The commit `dir`'s checkout is at, `None` where no checkout holds it.
pub fn head(dir: &Path) -> Option<String> {
    git(dir, &["rev-parse", "HEAD"])
}

/// The files a commit, a checkout or a reset in `dir`'s checkout writes:
/// HEAD's, and the branch's where HEAD names a branch.
pub fn watched(dir: &Path) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = git_path(dir, "HEAD").into_iter().collect();
    if let Some(branch) = git(dir, &["symbolic-ref", "-q", "HEAD"]) {
        paths.extend(git_path(dir, &branch));
    }
    paths
}

fn git_path(dir: &Path, name: &str) -> Option<PathBuf> {
    git(
        dir,
        &["rev-parse", "--path-format=absolute", "--git-path", name],
    )
    .map(PathBuf::from)
}

/// What git prints for `args` in `dir`, trimmed, `None` where it fails.
/// Git reads the checkout that holds `dir` alone, never one that the
/// environment names.
fn git(dir: &Path, args: &[&str]) -> Option<String> {
    let mut command = Command::new("git");
    command.arg("-C").arg(dir).args(args);
    for name in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_COMMON_DIR",
    ] {
        command.env_remove(name);
    }
    let out = command.output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}
