//! The tests' silent remote: one that takes the call and never answers,
//! reached with no network. Its address is an `ssh://` one, and the
//! cache's `core.sshCommand` a script that writes its process id to a file
//! in the test's folder and then becomes a `sleep 60`; `ssh.variant` is
//! `simple`, so git runs it once, with no probe. A form of it takes a push
//! instead, so that a write's push is refused at once and its fetch is never
//! answered. A halt set mid-call is set from a thread the test makes, never
//! the crate (no-crate-keeps-state-or-outlives-its-call), once the silent
//! remote has written its process id: never at a fixed time, which a slow
//! host can reach before git calls the remote. A try's limit of 300 ms
//! counts from the same moment, so a test reaches the remote at that limit
//! only through [`Silent::limited`]
//! (a-test-halts-a-call-only-once-the-call-has-begun).

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use tempfile::TempDir;
use weir_bounded::Halt;

use crate::begun::{counted_once, halted_once, written};
use crate::git::{Git, REDIRECTS};
use crate::keeper::{Branch, Remote};

/// The silent remote's address.
pub(crate) const URL: &str = "ssh://silent.invalid/inbox.git";

/// A bare cache whose remote never answers, in a folder of the test's.
pub(crate) struct Silent {
    folder: TempDir,
    cache: PathBuf,
}

impl Silent {
    /// The silent remote, which answers no call.
    pub(crate) fn new() -> Silent {
        Silent::made(false)
    }

    /// The silent remote that takes a push: its script runs
    /// `git receive-pack` on a bare repository in the test's folder, whose
    /// `inbox` the cache does not hold, so a write's push is refused at
    /// once. It never answers a fetch.
    pub(crate) fn taking_pushes() -> Silent {
        Silent::made(true)
    }

    fn made(pushes: bool) -> Silent {
        let folder = tempfile::tempdir().expect("a temporary folder");
        let cache = folder.path().join("cache.git");
        let script = folder.path().join("silent.sh");
        let pid = folder.path().join("pid");
        let git = |args: &[&str]| {
            let ran = Command::new("git")
                .args(args)
                .stdin(Stdio::null())
                .output()
                .expect("git runs");
            assert!(ran.status.success(), "git {args:?}: {ran:?}");
        };
        let mut text = "#!/bin/sh\n".to_string();
        if pushes {
            let remote = folder.path().join("remote.git");
            git(&["init", "--quiet", "--bare", remote.to_str().expect("UTF-8")]);
            let seeded = Git::new(&remote)
                .env("GIT_AUTHOR_NAME", "a test")
                .env("GIT_AUTHOR_EMAIL", "test@example.org")
                .env("GIT_COMMITTER_NAME", "a test")
                .env("GIT_COMMITTER_EMAIL", "test@example.org");
            let tree = seeded.text(&["mktree"], Some(b"")).expect("the empty tree");
            let commit = seeded
                .text(&["commit-tree", &tree, "-m", "another's write"], None)
                .expect("a commit of the empty tree");
            seeded
                .text(&["update-ref", "refs/heads/inbox", &commit], None)
                .expect("the remote's inbox");
            text.push_str(&format!(
                "unset {}\ncase \"$*\" in\n*git-receive-pack*) exec git receive-pack '{}' ;;\nesac\n",
                REDIRECTS.join(" "),
                remote.display()
            ));
        }
        text.push_str(&format!("echo $$ > '{}'\nexec sleep 60\n", pid.display()));
        fs::write(&script, text).expect("the silent remote's script");
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755))
            .expect("the script made runnable");
        let dir = cache.to_str().expect("a UTF-8 folder");
        git(&["init", "--quiet", "--bare", dir]);
        let command = format!("'{}'", script.display());
        git(&["--git-dir", dir, "config", "core.sshCommand", &command]);
        git(&["--git-dir", dir, "config", "ssh.variant", "simple"]);
        Silent { folder, cache }
    }

    /// `call` made on the silent remote, through the cache, its try's limit
    /// 300 ms, counted from when the silent remote has written its process
    /// id: the call has reached it, and is held there. A try that never
    /// reaches it, such as a push the remote takes, runs to its end.
    pub(crate) fn limited<T>(&self, call: impl FnOnce(&Remote) -> T) -> T {
        let pid = self.pid();
        counted_once(
            || written(&pid),
            |count| {
                let mut remote = Remote::new(&self.cache, URL);
                remote.limit = Duration::from_millis(300);
                remote.count = count.clone();
                call(&remote)
            },
        )
    }

    /// The silent remote, through the cache, at the family's limit, given
    /// `halt`.
    pub(crate) fn remote_halted_by(&self, halt: Halt) -> Remote {
        Remote::new(&self.cache, URL).with_halt(halt)
    }

    /// The branch `inbox` on the silent remote, through the cache, at the
    /// family's limit, given `halt`.
    pub(crate) fn branch_halted_by(&self, halt: Halt) -> Branch {
        self.remote_halted_by(halt).branch("inbox")
    }

    /// Whether the silent remote was called: its script wrote its process
    /// id.
    pub(crate) fn was_called(&self) -> bool {
        self.pid().exists()
    }

    /// `call` made while a thread of the test's sets `halt` once the silent
    /// remote has written its process id: the call has reached it, and is
    /// held there.
    pub(crate) fn halted_once_called<T>(&self, halt: &Halt, call: impl FnOnce() -> T) -> T {
        let pid = self.pid();
        halted_once(halt, || written(&pid), call)
    }

    /// The file the silent remote's script writes its process id to.
    fn pid(&self) -> PathBuf {
        self.folder.path().join("pid")
    }

    /// The cache's git directory.
    pub(crate) fn cache(&self) -> &std::path::Path {
        &self.cache
    }

    /// Whether the process the call started, which wrote its id, is gone
    /// within a second, as `kill -0` says.
    pub(crate) fn called_is_gone(&self) -> bool {
        let pid = fs::read_to_string(self.pid()).expect("the silent remote was called");
        let pid = pid.trim();
        let until = Instant::now() + Duration::from_secs(1);
        loop {
            let there = Command::new("sh")
                .args(["-c", &format!("kill -0 {pid}")])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .expect("sh runs")
                .success();
            if !there {
                return true;
            }
            if Instant::now() >= until {
                return false;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}
