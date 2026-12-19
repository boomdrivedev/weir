//! Running git: every command as `git --git-dir <dir>`, with the variables
//! that would send it to another repository removed from its environment,
//! so a caller inside a hook or a worktree never redirects it; never waiting
//! on a prompt; and always in one language. Reaching a remote is git's
//! own, through its credential helpers: the crate passes no secret
//! (no-record-of-weirs-holds-a-secret). The calls that reach a remote are
//! the fetch into the copy and the push, and no other: each try of one runs
//! through `weir-bounded` to its limit or its caller's halt, whichever
//! comes first, ended there with everything it started; every other call
//! runs to its end
//! (weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote,
//! no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit).

use std::ffi::OsStr;
use std::io::{Seek, SeekFrom, Write as _};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use weir_bounded::{Count, Halt, Stopped, GRACE};

/// The variables that would point git at another repository, index or
/// object store than the one named.
pub(crate) const REDIRECTS: [&str; 7] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_COMMON_DIR",
    "GIT_QUARANTINE_PATH",
];

/// What a command printed, and how it ended.
pub(crate) struct Ran {
    pub code: Option<i32>,
    pub out: Vec<u8>,
    pub err: Vec<u8>,
}

impl Ran {
    pub fn ok(&self) -> bool {
        self.code == Some(0)
    }

    /// What it printed on standard output, its last newline dropped.
    pub fn text(&self) -> String {
        let text = String::from_utf8_lossy(&self.out);
        text.strip_suffix('\n').unwrap_or(&text).to_string()
    }

    /// Its words: what it printed on standard error, then on standard
    /// output, trimmed.
    pub fn said(&self) -> String {
        let err = String::from_utf8_lossy(&self.err);
        let out = String::from_utf8_lossy(&self.out);
        let said = [err.trim(), out.trim()]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        match (said.is_empty(), self.code) {
            (false, _) => said,
            (true, Some(code)) => format!("exited {code}, saying nothing"),
            (true, None) => "ended by a signal, saying nothing".to_string(),
        }
    }
}

/// Runs `program` with `args`, `input` on its standard input. The input
/// is handed through an unnamed temporary file, so no command waits on a
/// pipe the caller has not read. `Err` is the program failing to start.
pub(crate) fn run_program<S: AsRef<OsStr>>(
    mut command: Command,
    args: &[S],
    input: Option<&[u8]>,
) -> Result<Ran, String> {
    let program = command.get_program().to_string_lossy().into_owned();
    command.args(args);
    match input {
        Some(input) => {
            let mut file = tempfile::tempfile()
                .map_err(|error| format!("no temporary file for {program}'s input: {error}"))?;
            file.write_all(input)
                .and_then(|()| file.seek(SeekFrom::Start(0)).map(|_| ()))
                .map_err(|error| format!("{program}'s input not written: {error}"))?;
            command.stdin(Stdio::from(file));
        }
        None => {
            command.stdin(Stdio::null());
        }
    }
    let output = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|error| format!("{program} could not be run: {error}"))?;
    Ok(Ran {
        code: output.status.code(),
        out: output.stdout,
        err: output.stderr,
    })
}

/// A stopped call's failure: git's last line, as [`after_last_line`] puts
/// it, then `weir-bounded`'s words naming the call, its remote and its
/// limit (no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit).
pub(crate) fn stopped(call: &str, remote: &str, limit: Duration, err: &[u8]) -> String {
    after_last_line(err, weir_bounded::stopped(call, remote, limit))
}

/// A halted call's failure: git's last line, as [`after_last_line`] puts
/// it, then `weir-bounded`'s words naming the call and its remote
/// (weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote,
/// no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit).
pub(crate) fn halted(call: &str, remote: &str, err: &[u8]) -> String {
    after_last_line(err, weir_bounded::halted(call, remote))
}

/// `words` after the last line git wrote on standard error, trimmed, and
/// `; `, where it wrote one; `words` alone where it wrote none.
fn after_last_line(err: &[u8], words: String) -> String {
    let said = String::from_utf8_lossy(err);
    match said.trim().lines().next_back().map(str::trim) {
        Some(line) if !line.is_empty() => format!("{line}; {words}"),
        _ => words,
    }
}

/// git in one git directory, with the environment its commands run in.
pub(crate) struct Git<'a> {
    dir: &'a Path,
    env: Vec<(&'static str, String)>,
}

impl<'a> Git<'a> {
    pub fn new(dir: &'a Path) -> Git<'a> {
        Git {
            dir,
            env: Vec::new(),
        }
    }

    /// Sets `name` for every command this runs: the temporary index, the
    /// commit's identity and date.
    pub fn env(mut self, name: &'static str, value: impl Into<String>) -> Git<'a> {
        self.env.push((name, value.into()));
        self
    }

    fn command(&self) -> Command {
        let mut command = Command::new("git");
        command.arg("--git-dir").arg(self.dir);
        for name in REDIRECTS {
            command.env_remove(name);
        }
        command.env("GIT_TERMINAL_PROMPT", "0").env("LC_ALL", "C");
        for (name, value) in &self.env {
            command.env(name, value);
        }
        command
    }

    /// Runs `git --git-dir <dir> <args>`.
    pub fn run<S: AsRef<OsStr>>(&self, args: &[S], input: Option<&[u8]>) -> Result<Ran, String> {
        run_program(self.command(), args, input)
    }

    /// Runs `git --git-dir <dir> <args>`, a call that reaches `remote`, as
    /// one try to `limit`, counted as `count` says, or `halt`, whichever
    /// comes first, in a process group of its own, with nothing on its
    /// standard input. `Err` is git
    /// failing to start, or the try stopped at its limit or halted, its
    /// standard output never read; a try begun with its halt set runs no
    /// git (weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote,
    /// no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit).
    pub fn reach<S: AsRef<OsStr>>(
        &self,
        args: &[S],
        remote: &str,
        limit: Duration,
        halt: &Halt,
        count: &Count,
    ) -> Result<Ran, String> {
        let mut command = self.command();
        command.args(args).stdin(Stdio::null());
        let ended = weir_bounded::output_given(
            &mut command,
            None,
            Some(limit),
            GRACE,
            u64::MAX,
            halt,
            count,
            |_| {},
        )
        .map_err(|error| format!("git could not be run: {error}"))?;
        let call = || {
            let verb = args
                .first()
                .map(|verb| verb.as_ref().to_string_lossy().into_owned())
                .unwrap_or_default();
            format!("git {verb}")
        };
        match ended.stopped {
            None => Ok(Ran {
                code: ended.status.and_then(|status| status.code()),
                out: ended.stdout,
                err: ended.stderr,
            }),
            Some(Stopped::AtLimit) => Err(stopped(&call(), remote, limit, &ended.stderr)),
            Some(Stopped::Halted) => Err(halted(&call(), remote, &ended.stderr)),
        }
    }

    /// Runs it and gives what it printed, or its words when it fails.
    pub fn text<S: AsRef<OsStr>>(
        &self,
        args: &[S],
        input: Option<&[u8]>,
    ) -> Result<String, String> {
        let ran = self.run(args, input)?;
        if ran.ok() {
            Ok(ran.text())
        } else {
            Err(ran.said())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stopped_calls_failure_follows_gits_last_line() {
        let remote = "ssh://silent.invalid/inbox.git";
        let limit = Duration::from_millis(300);
        let words = weir_bounded::stopped("git fetch", remote, limit);
        assert_eq!(
            words,
            "git fetch with ssh://silent.invalid/inbox.git was still going after 300ms, \
             the most a try may take, and was stopped"
        );
        assert_eq!(
            stopped("git fetch", remote, limit, b"warning: y\nfatal: x\n"),
            format!("fatal: x; {words}")
        );
        assert_eq!(stopped("git fetch", remote, limit, b""), words);
    }

    #[test]
    fn a_halted_calls_failure_follows_gits_last_line() {
        let remote = "ssh://silent.invalid/inbox.git";
        let words = weir_bounded::halted("git push", remote);
        assert_eq!(
            words,
            "git push with ssh://silent.invalid/inbox.git was stopped as its caller asked"
        );
        assert_eq!(
            halted("git push", remote, b"warning: y\nfatal: x\n"),
            format!("fatal: x; {words}")
        );
        assert_eq!(halted("git push", remote, b""), words);
    }
}
