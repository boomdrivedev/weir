//! The protocol: one write asked for, formed by its caller against the tip
//! read, checked there, made one commit, and landed only while the branch
//! still stands at that tip; a moved branch has it formed again on the new
//! tip, every check made again there, up to the writer's bound
//! (a-write-lands-only-on-the-tip-it-was-checked-on,
//! a-write-is-one-commit-pushed-with-its-expected-tip,
//! the-writers-lock-keeps-one-machines-writers-in-turn,
//! every-writes-commit-names-what-it-did-and-who-asked).
//!
//! On a remote, the tip read is the one the copy holds, read with no call;
//! the push is the write's first call to the remote, and it fetches its
//! branch into the copy, in the one fetch that a caller's fetch makes too,
//! only after the remote refuses the push. A landed write leaves the copy
//! at its commit, so the next write from the copy forms on it with no fetch
//! (sluice-host-alone-fetches-and-only-when-an-act-asks,
//! weir-branch-reads-its-copy-and-a-write-fetches-only-after-a-refused-push).
//!
//! A whole write shares every try of a write, the lock, the copy's tip, the
//! lease, the fetch after a refused push, the bound, `recfix` and the path
//! checks; its caller gives the whole new tree, and its commit's tree holds
//! exactly those files, for a branch whose every commit is one whole
//! artifact (a-write-is-one-commit-pushed-with-its-expected-tip).

use std::fmt;
use std::time::Duration;

use time::OffsetDateTime;

use crate::commit::{self, NotMade};
use crate::keeper::{self, check_path, Branch, Failure, Files, Moved, Step, Tip};
use crate::lock::{self, Broken};
use crate::recfix;

/// The bound when a writer sets none: how many replays a write is given,
/// each a forming again on a moved branch. So a write is tried at most six
/// times, and reported after its sixth refusal
/// (the-replay-bound-counts-replays-so-a-write-is-tried-six-times-by-default).
pub const BOUND: u32 = 5;

/// A write asked for: what it does and who asked, each one line
/// (every-writes-commit-names-what-it-did-and-who-asked), its bound, how
/// many times it may be replayed on a moved branch, `None` for [`BOUND`],
/// the age past which a lock is stale, and the clock the lock's times and
/// the commit's date are read from (no-crate-keeps-state-or-outlives-its-call).
pub struct Ask<'a> {
    pub what: &'a str,
    pub who: &'a str,
    pub bound: Option<u32>,
    pub stale_after: Duration,
    pub clock: &'a dyn Fn() -> OffsetDateTime,
}

/// A write that ended well: landed, or with nothing to write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Written {
    Landed(Landed),
    Nothing(Nothing),
}

impl Written {
    /// The stale lock the write broke before it read the branch, if any.
    pub fn broke(&self) -> Option<&Broken> {
        match self {
            Written::Landed(landed) => landed.broke.as_ref(),
            Written::Nothing(nothing) => nothing.broke.as_ref(),
        }
    }
}

/// A write landed: its commit, the tip it landed on (none for the branch's
/// first), how many times it was tried, and the stale lock it broke.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Landed {
    pub commit: String,
    pub on: Option<String>,
    pub tries: u32,
    pub broke: Option<Broken>,
}

/// A write whose caller found nothing to write at the tip `at`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Nothing {
    pub at: Option<String>,
    pub tries: u32,
    pub broke: Option<Broken>,
}

/// A write that did not land, the branch unmoved by it. Each refusal after
/// the lock was taken names the stale lock the write broke, if any.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WriteError {
    /// The ask names no one or nothing, or a branch or address git cannot
    /// be handed; refused before anything was read.
    Asked { field: &'static str, reason: String },
    /// The caller's check refused the write at the tip `at`.
    Refused {
        at: Option<String>,
        reason: String,
        tries: u32,
        broke: Option<Broken>,
    },
    /// A path of the write is not one a write may add or replace.
    Path {
        at: Option<String>,
        path: String,
        reason: String,
        tries: u32,
        broke: Option<Broken>,
    },
    /// `recfix` refused a record file of the write
    /// (records-are-recutils-at-rest-and-json-in-flight).
    Recfix {
        at: Option<String>,
        path: String,
        said: String,
        tries: u32,
        broke: Option<Broken>,
    },
    /// The branch moved on every try, and the write's replays reached its
    /// bound: it was tried `tries` times, the first try and `bound`
    /// replays (a-write-lands-only-on-the-tip-it-was-checked-on).
    KeptMoving {
        tries: u32,
        bound: u32,
        broke: Option<Broken>,
    },
    /// A step failed: git, `recfix` or the lock, with its words.
    Failed {
        step: Step,
        said: String,
        broke: Option<Broken>,
    },
}

impl WriteError {
    /// How many times the write was tried before it was refused.
    pub fn tries(&self) -> Option<u32> {
        match self {
            WriteError::Refused { tries, .. }
            | WriteError::Path { tries, .. }
            | WriteError::Recfix { tries, .. }
            | WriteError::KeptMoving { tries, .. } => Some(*tries),
            WriteError::Asked { .. } | WriteError::Failed { .. } => None,
        }
    }

    /// The stale lock the write broke before it read the branch, if any.
    pub fn broke(&self) -> Option<&Broken> {
        match self {
            WriteError::Asked { .. } => None,
            WriteError::Refused { broke, .. }
            | WriteError::Path { broke, .. }
            | WriteError::Recfix { broke, .. }
            | WriteError::KeptMoving { broke, .. }
            | WriteError::Failed { broke, .. } => broke.as_ref(),
        }
    }
}

fn tip_name(at: &Option<String>) -> String {
    match at {
        Some(commit) => format!("the tip {commit}"),
        None => "no tip".to_string(),
    }
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.say(f)?;
        match self.broke() {
            Some(broke) => write!(f, "; it broke {broke}"),
            None => Ok(()),
        }
    }
}

impl WriteError {
    fn say(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WriteError::Asked { field, reason } => {
                write!(
                    f,
                    "the write was refused before anything ran: `{field}`: {reason}"
                )
            }
            WriteError::Refused {
                at, reason, tries, ..
            } => write!(
                f,
                "the write was refused at {} on try {tries}: {reason}",
                tip_name(at)
            ),
            WriteError::Path {
                at,
                path,
                reason,
                tries,
                ..
            } => write!(
                f,
                "the write was refused at {} on try {tries}: the path `{path}` {reason}",
                tip_name(at)
            ),
            WriteError::Recfix {
                at,
                path,
                said,
                tries,
                ..
            } => write!(
                f,
                "the write was refused at {} on try {tries}: recfix refused `{path}`: {said}",
                tip_name(at)
            ),
            WriteError::KeptMoving { tries, bound, .. } => write!(
                f,
                "the write was refused: the branch kept moving, and it was tried {tries} times, \
                 the first try and {bound} replays, its bound"
            ),
            WriteError::Failed { step, said, .. } => write!(f, "the {step} failed: {said}"),
        }
    }
}

impl std::error::Error for WriteError {}

/// One line, not empty: what a write does and who asked
/// (every-writes-commit-names-what-it-did-and-who-asked).
fn one_line(field: &'static str, value: &str) -> Result<(), WriteError> {
    let asked = |reason: &str| {
        Err(WriteError::Asked {
            field,
            reason: reason.to_string(),
        })
    };
    if value.trim().is_empty() {
        return asked("is empty");
    }
    if value.contains(['\n', '\r']) {
        return asked("holds more than one line");
    }
    Ok(())
}

impl Ask<'_> {
    /// What the ask names checked as a write checks it before anything is
    /// read or run: what it does and who asked, each one line and not
    /// empty, or [`WriteError::Asked`] naming the field and why. A caller
    /// that must refuse an ask before its own first call checks it here
    /// (every-writes-commit-names-what-it-did-and-who-asked).
    pub fn check(&self) -> Result<(), WriteError> {
        one_line("what", self.what)?;
        one_line("who", self.who)
    }
}

/// The ask checked before anything is read or run
/// (every-writes-commit-names-what-it-did-and-who-asked,
/// no-record-of-weirs-holds-a-secret).
fn check_ask(branch: &Branch, ask: &Ask<'_>) -> Result<(), WriteError> {
    ask.check()?;
    branch
        .check()
        .map_err(|(field, reason)| WriteError::Asked { field, reason })
}

/// Writes `branch` as `ask` says, the write formed by `form` from the tip
/// read: the files it adds or replaces, each with its full new text, none
/// for nothing to write, or `Err` naming why the caller refuses it there.
/// On a moved branch `form` is called again with the new tip.
///
/// A branch on a remote is read from its copy, made where it is missing,
/// with no call to the remote: a copy that no fetch has made reads as no
/// tip. Each try pushes with the tip read as the expected old value. Only
/// after the remote refuses a push does the write fetch the branch alone
/// into the copy, a fetch refused, stopped or halted failing the write at
/// [`Step::Fetch`], and read the copy again
/// (sluice-host-alone-fetches-and-only-when-an-act-asks,
/// a-write-lands-only-on-the-tip-it-was-checked-on).
pub fn write<F>(branch: &Branch, ask: &Ask<'_>, form: F) -> Result<Written, WriteError>
where
    F: FnMut(Option<&Tip>) -> Result<Files, String>,
{
    run(branch, ask, form, false)
}

/// Writes `branch` as [`write`] does, but `form` gives the whole new tree:
/// the commit's tree holds exactly the files it gives, none of the tip's
/// kept, and none still means nothing to write. Its paths are held against
/// each other alone. It is for a branch whose every commit is one whole
/// artifact; a branch of records keeps [`write`], which never removes a
/// file (a-write-is-one-commit-pushed-with-its-expected-tip,
/// a-write-lands-only-on-the-tip-it-was-checked-on).
pub fn write_whole<F>(branch: &Branch, ask: &Ask<'_>, form: F) -> Result<Written, WriteError>
where
    F: FnMut(Option<&Tip>) -> Result<Files, String>,
{
    run(branch, ask, form, true)
}

/// A write or a whole write, from the ask's check to its end.
fn run<F>(branch: &Branch, ask: &Ask<'_>, form: F, whole: bool) -> Result<Written, WriteError>
where
    F: FnMut(Option<&Tip>) -> Result<Files, String>,
{
    check_ask(branch, ask)?;
    if let keeper::Place::Remote { cache, .. } = branch.place() {
        std::fs::create_dir_all(cache).map_err(|error| WriteError::Failed {
            step: Step::Read,
            said: format!("the cache {} could not be made: {error}", cache.display()),
            broke: None,
        })?;
    }
    // Held from before the read to after the move, and let go when it is
    // dropped, however the write ends.
    let (_lock, broke) = lock::take(branch.git_dir(), ask.who, ask.stale_after, ask.clock)
        .map_err(|failure| WriteError::Failed {
            step: failure.step,
            said: failure.said,
            broke: None,
        })?;
    tries(branch, ask, form, whole, broke)
}

/// Every try of the write, from the first read to its end.
fn tries<F>(
    branch: &Branch,
    ask: &Ask<'_>,
    mut form: F,
    whole: bool,
    broke: Option<Broken>,
) -> Result<Written, WriteError>
where
    F: FnMut(Option<&Tip>) -> Result<Files, String>,
{
    let bound = ask.bound.unwrap_or(BOUND);
    let failed = |failure: Failure| WriteError::Failed {
        step: failure.step,
        said: failure.said,
        broke: broke.clone(),
    };
    if let keeper::Place::Remote { cache, .. } = branch.place() {
        // Made under the lock, so that two writers of this machine never
        // run `git init` in one folder at once.
        keeper::make_cache(cache, Step::Read).map_err(failed)?;
    }
    let mut tip = keeper::read_tip(branch).map_err(failed)?;
    let mut tries = 0;
    loop {
        tries += 1;
        let at = tip.as_ref().map(|tip| tip.commit().to_string());
        let files = form(tip.as_ref()).map_err(|reason| WriteError::Refused {
            at: at.clone(),
            reason,
            tries,
            broke: broke.clone(),
        })?;
        if files.is_empty() {
            return Ok(Written::Nothing(Nothing { at, tries, broke }));
        }
        for path in files.keys() {
            check_path(path).map_err(|reason| WriteError::Path {
                at: at.clone(),
                path: path.clone(),
                reason,
                tries,
                broke: broke.clone(),
            })?;
        }
        for (path, text) in files.iter().filter(|(path, _)| recfix::is_record(path)) {
            if let Some(said) = recfix::check(path, text).map_err(failed)? {
                return Err(WriteError::Recfix {
                    at,
                    path: path.clone(),
                    said,
                    tries,
                    broke,
                });
            }
        }
        let commit = commit::make(
            branch.git_dir(),
            tip.as_ref(),
            &files,
            whole,
            ask.what,
            ask.who,
            (ask.clock)(),
        )
        .map_err(|not_made| match not_made {
            NotMade::Path { path, reason } => WriteError::Path {
                at: at.clone(),
                path,
                reason,
                tries,
                broke: broke.clone(),
            },
            NotMade::Failed(failure) => failed(failure),
        })?;
        match keeper::move_to(branch, tip.as_ref(), &commit, ask.what).map_err(failed)? {
            Moved::Moved => {
                return Ok(Written::Landed(Landed {
                    commit,
                    on: at,
                    tries,
                    broke,
                }))
            }
            Moved::Refused(said) => {
                // Only a refused push fetches, and the branch alone
                // (sluice-host-alone-fetches-and-only-when-an-act-asks).
                keeper::fetch_branch(branch).map_err(failed)?;
                let fresh = keeper::read_tip(branch).map_err(failed)?;
                if fresh.as_ref().map(Tip::commit) == at.as_deref() {
                    return Err(WriteError::Failed {
                        step: Step::Move,
                        said,
                        broke,
                    });
                }
                if tries > bound {
                    return Err(WriteError::KeptMoving {
                        tries,
                        bound,
                        broke,
                    });
                }
                tip = fresh;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lock::LOCK;
    use crate::silent::{self, Silent};
    use std::time::Instant;

    fn a_write(branch: &Branch) -> Result<Written, WriteError> {
        let clock = || OffsetDateTime::UNIX_EPOCH;
        let ask = Ask {
            what: "a write",
            who: "a test",
            bound: None,
            stale_after: Duration::from_secs(60),
            clock: &clock,
        };
        write(branch, &ask, |_| {
            Ok(Files::from([(
                "inbox/a.rec".to_string(),
                "format: x\n".to_string(),
            )]))
        })
    }

    /// The write failed at `step`, its words ending with `words`.
    fn failed_at(refused: &WriteError, step: Step, words: &str) {
        match refused {
            WriteError::Failed {
                step: failed, said, ..
            } if *failed == step => assert!(said.ends_with(words), "{refused}"),
            _ => panic!("not a failed {step}: {refused}"),
        }
    }

    #[test]
    fn a_write_whose_remote_never_answers() {
        let silent = Silent::new();
        let refused = silent
            .limited(|remote| a_write(&remote.branch("inbox")))
            .unwrap_err();
        let words = weir_bounded::stopped("git push", silent::URL, Duration::from_millis(300));
        failed_at(&refused, Step::Move, &words);
        assert!(
            !silent.cache().join(LOCK).exists(),
            "the writers' lock is held"
        );
        assert!(silent.called_is_gone(), "the call's process is left");
    }

    #[test]
    fn a_write_halted_while_it_pushes_frees_its_lock() {
        let silent = Silent::new();
        let halt = weir_bounded::Halt::default();
        let branch = silent.branch_halted_by(halt.clone());
        // Stopped as its caller asked, which its words say: the halt ended it,
        // once the remote held the call.
        let written = silent.halted_once_called(&halt, || a_write(&branch));
        let refused = written.unwrap_err();
        failed_at(
            &refused,
            Step::Move,
            &weir_bounded::halted("git push", silent::URL),
        );
        assert!(
            !silent.cache().join(LOCK).exists(),
            "the writers' lock is held"
        );
        assert!(silent.called_is_gone(), "the call's process is left");
    }

    #[test]
    fn a_write_whose_fetch_is_never_answered() {
        let silent = Silent::taking_pushes();
        // The push is refused, the remote's `inbox` having moved; the fetch
        // after it is ended at the remote's own limit, which its words name.
        let refused = silent
            .limited(|remote| a_write(&remote.branch("inbox")))
            .unwrap_err();
        let words = weir_bounded::stopped("git fetch", silent::URL, Duration::from_millis(300));
        failed_at(&refused, Step::Fetch, &words);
        assert!(
            !silent.cache().join(LOCK).exists(),
            "the writers' lock is held"
        );
        assert!(silent.called_is_gone(), "the fetch's process is left");
    }

    #[test]
    fn a_write_halted_while_it_fetches_frees_its_lock() {
        let silent = Silent::taking_pushes();
        let halt = weir_bounded::Halt::default();
        let branch = silent.branch_halted_by(halt.clone());
        let began = Instant::now();
        // Stopped as its caller asked, which its words say: the halt ended it,
        // once the remote held the call.
        let written = silent.halted_once_called(&halt, || a_write(&branch));
        assert!(
            began.elapsed() < Duration::from_secs(5),
            "{:?}",
            began.elapsed()
        );
        let refused = written.unwrap_err();
        failed_at(
            &refused,
            Step::Fetch,
            &weir_bounded::halted("git fetch", silent::URL),
        );
        assert!(
            !silent.cache().join(LOCK).exists(),
            "the writers' lock is held"
        );
        assert!(silent.called_is_gone(), "the fetch's process is left");
    }
}
