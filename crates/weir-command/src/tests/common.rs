//! The command run as a unit: `run` over its arguments, its standard
//! output and error written into memory, with the status the process
//! would exit with, so a test reads it as it reads a process's output.
//! And git, run by a test over a repository it made in a temporary folder,
//! with the host's git configuration shut out.

use std::path::Path;

use crate::Build;

/// The build that the tests hand the library, the example `weir`'s.
pub const BUILD: Build = Build {
    tree: "4b825dc642cb6eb9a060e54bf8d69288fbee4904",
    built_by: "rustc 0.0.0 for a-test",
};

/// What a run of the command wrote, and how it would exit.
pub struct Output {
    pub status: Status,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

/// The status the process would exit with.
pub struct Status(u8);

impl Status {
    pub fn code(&self) -> Option<i32> {
        Some(self.0.into())
    }
}

/// `weir <args>`, run in this process.
pub fn weir(args: &[&str]) -> Output {
    let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
    let exit = crate::run(args, BUILD, &mut stdout, &mut stderr);
    Output {
        status: Status(exit.code()),
        stdout,
        stderr,
    }
}

/// Runs git in `dir`, as the test's own identity, with the host's git
/// configuration shut out and nothing signed, and gives what it printed,
/// trimmed; fails the test with git's words where git fails.
pub fn git(dir: &Path, args: &[&str]) -> String {
    let mut command = std::process::Command::new("git");
    command
        .args(["-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false"])
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .env("GIT_AUTHOR_NAME", "Weir Test")
        .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
        .env("GIT_COMMITTER_NAME", "Weir Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
        .env("LC_ALL", "C");
    for name in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_COMMON_DIR",
        "GIT_QUARANTINE_PATH",
    ] {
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
