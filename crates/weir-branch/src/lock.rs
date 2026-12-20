//! The lock that keeps one machine's writers of a branch in turn, and does
//! nothing more: it never stands in for the move from the tip read
//! (the-writers-lock-keeps-one-machines-writers-in-turn).
//!
//! The lock is the folder `weir.lock` in the git directory the branch is
//! written through, holding one record whose name is its holder's alone:
//! who holds it and when it was taken, by the caller's clock. A writer
//! takes it by writing its record into a folder of a unique name beside it
//! and renaming that folder to `weir.lock`, which fails while a record
//! stands there, so of two writers taking it at once one alone succeeds.
//! While it is held, `weir.lock` holds its holder's record, and a reader
//! reads the record where it stands, moving nothing.
//!
//! A lock is freed, or broken, in one step: its record is renamed out of
//! the folder by its own name, which one writer alone can do, and only
//! while that record is the lock's. A writer that comes late, to a lock
//! freed or broken since it looked, finds no record of that name and takes
//! nothing away from the writer that holds the lock now. The folder left
//! empty is no lock: a writer taking the lock renames its own folder over
//! it, and the writer that freed it removes it when no one has
//! (one-writer-alone-breaks-or-frees-a-writers-lock-in-one-step). A writer
//! that finds the lock held looks again every fifty milliseconds until it
//! is freed or older than the stale age the caller sets, and breaks a
//! stale one.

use std::fmt;
use std::fs;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;

use crate::keeper::{Failure, Step};

/// The lock's folder in the git directory.
pub const LOCK: &str = "weir.lock";

/// How a record's name begins: the rest is its holder's alone.
const RECORD: &str = "record.";

/// How many random characters make a record's name, and the name of a
/// folder or a file beside the lock, its maker's alone.
const UNIQUE: usize = 16;

/// How long a writer waits before looking at a held lock again.
const LOOK_AGAIN: Duration = Duration::from_millis(50);

/// A stale lock a writer broke: who held it and when it was taken, as its
/// record named them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Broken {
    pub holder: String,
    pub taken_at: String,
}

impl fmt::Display for Broken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the stale lock of {} taken at {}",
            self.holder, self.taken_at
        )
    }
}

/// A lock held, by the name of its record: freed when dropped, on every
/// end of a write, a panic among them.
pub(crate) struct Lock {
    dir: PathBuf,
    name: String,
}

impl Drop for Lock {
    fn drop(&mut self) {
        // Nothing reports a lock that could not be freed: the write has
        // ended, and a lock left stands until it is stale.
        let _ = free(&self.dir, &self.name, || {});
    }
}

/// The record a lock holds, read where it stands: its name and its text.
struct Held {
    name: String,
    text: String,
}

fn failed(said: String) -> Failure {
    Failure::new(Step::Lock, said)
}

/// The lock's record for `holder`, taken at `when`.
fn record(holder: &str, when: OffsetDateTime) -> Result<String, Failure> {
    let taken_at = when
        .format(&Rfc3339)
        .map_err(|error| failed(format!("the clock's time has no RFC 3339 form: {error}")))?;
    Ok(format!("holder: {holder}\ntaken_at: {taken_at}\n"))
}

/// The holder and the time a lock's record names, or why it cannot be read
/// as one.
fn parse(text: &str) -> Result<(String, String, OffsetDateTime), String> {
    let (mut holder, mut taken_at) = (None, None);
    for line in text.lines() {
        match line.split_once(": ") {
            Some(("holder", value)) if holder.is_none() => holder = Some(value),
            Some(("taken_at", value)) if taken_at.is_none() => taken_at = Some(value),
            _ => return Err(format!("the line `{line}` is no field of a lock")),
        }
    }
    let holder = holder.ok_or("it names no holder")?;
    let taken_at = taken_at.ok_or("it names no time it was taken")?;
    let when = OffsetDateTime::parse(taken_at, &Rfc3339)
        .map_err(|_| format!("`{taken_at}` is not an RFC 3339 time"))?;
    Ok((holder.to_string(), taken_at.to_string(), when))
}

/// Takes the lock in `dir` for `holder`, waiting while it is held and
/// breaking it once it is older than `stale_after` by `clock`. Gives the
/// lock held, and the stale lock broken on the way, if any.
pub(crate) fn take(
    dir: &Path,
    holder: &str,
    stale_after: Duration,
    clock: &dyn Fn() -> OffsetDateTime,
) -> Result<(Lock, Option<Broken>), Failure> {
    let path = dir.join(LOCK);
    let mut broke = None;
    loop {
        if let Some(lock) = place(dir, holder, clock)? {
            return Ok((lock, broke));
        }
        // Freed since it was found held: take it again.
        let Some(held) = read(dir)? else {
            continue;
        };
        let (held_by, taken_at, when) = parse(&held.text).map_err(|reason| {
            failed(format!(
                "the lock {} cannot be read as a lock's record, {reason}: the operator breaks it",
                path.display()
            ))
        })?;
        let age = clock() - when;
        if age.is_positive() && age.unsigned_abs() > stale_after {
            if break_stale(dir, &held.name, || {})? {
                broke = Some(Broken {
                    holder: held_by,
                    taken_at,
                });
            }
            continue;
        }
        thread::sleep(LOOK_AGAIN);
    }
}

/// One try to take the lock in `dir` for `holder`: its record written into
/// a folder of a unique name beside the lock, and that folder renamed to
/// the lock, which succeeds only where no lock stands or its folder is
/// empty. None while another's record stands there.
fn place(
    dir: &Path,
    holder: &str,
    clock: &dyn Fn() -> OffsetDateTime,
) -> Result<Option<Lock>, Failure> {
    let path = dir.join(LOCK);
    let text = record(holder, clock())?;
    let unmade = |error: io::Error| {
        failed(format!(
            "no lock could be made in {}: {error}",
            dir.display()
        ))
    };
    let folder = tempfile::Builder::new()
        .prefix("weir.lock.")
        .rand_bytes(UNIQUE)
        .tempdir_in(dir)
        .map_err(unmade)?;
    let (mut file, written) = tempfile::Builder::new()
        .prefix(RECORD)
        .rand_bytes(UNIQUE)
        .tempfile_in(folder.path())
        .map_err(unmade)?
        .into_parts();
    file.write_all(text.as_bytes())
        .and_then(|()| file.flush())
        .map_err(|error| failed(format!("the lock's record not written: {error}")))?;
    let name = written
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .ok_or_else(|| failed("the lock's record has no name".to_string()))?;
    // Kept: once the folder is the lock, the record is its holder's; until
    // then the folder, removed when dropped, removes it.
    written.keep().map_err(|error| unmade(error.error))?;
    match fs::rename(folder.path(), &path) {
        Ok(()) => {
            let _ = folder.keep();
            Ok(Some(Lock {
                dir: dir.to_path_buf(),
                name,
            }))
        }
        Err(error) if stands(&error) => Ok(None),
        Err(error) => Err(failed(format!(
            "the lock {} could not be taken: {error}",
            path.display()
        ))),
    }
}

/// Whether a folder renamed to the lock, or the lock's folder removed,
/// failed only because something stands there: a record in the lock's
/// folder, or a file of that name.
fn stands(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::DirectoryNotEmpty
            | io::ErrorKind::AlreadyExists
            | io::ErrorKind::NotADirectory
    )
}

/// The record the lock in `dir` holds, read where it stands, which moves
/// nothing: none when no lock stands, its folder is empty, or its record
/// went as it was read.
fn read(dir: &Path) -> Result<Option<Held>, Failure> {
    let path = dir.join(LOCK);
    let unread = |error: io::Error| {
        failed(format!(
            "the lock {} could not be read: {error}",
            path.display()
        ))
    };
    let names: Vec<String> = match fs::read_dir(&path) {
        Ok(entries) => entries
            .map(|entry| entry.map(|entry| entry.file_name().to_string_lossy().into_owned()))
            .collect::<io::Result<_>>()
            .map_err(unread)?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) if error.kind() == io::ErrorKind::NotADirectory => {
            return Err(failed(format!(
                "the lock {} is a file, not a lock's folder: the operator breaks it",
                path.display()
            )))
        }
        Err(error) => return Err(unread(error)),
    };
    let name = match names.as_slice() {
        [] => return Ok(None),
        [name] if name.starts_with(RECORD) => name.clone(),
        _ => {
            return Err(failed(format!(
                "the lock {} holds {}, not one lock's record: the operator breaks it",
                path.display(),
                names.join(", ")
            )))
        }
    };
    let record = path.join(&name);
    match fs::read_to_string(&record) {
        Ok(text) => Ok(Some(Held { name, text })),
        Err(error) if gone(&record, &error) => Ok(None),
        Err(error) => Err(unread(error)),
    }
}

/// Renames the record `name` out of the lock in `dir`, to a name of its
/// own beside the lock, removed when this returns: true when that record
/// was the lock's, false when no record of that name stands there. One
/// writer alone renames a record out, and only while it is the lock's.
fn take_out(dir: &Path, name: &str) -> io::Result<bool> {
    let out = tempfile::Builder::new()
        .prefix("weir.lock.")
        .rand_bytes(UNIQUE)
        .tempfile_in(dir)?
        .into_temp_path();
    let record = dir.join(LOCK).join(name);
    match fs::rename(&record, &out) {
        Ok(()) => Ok(true),
        Err(error) if gone(&record, &error) => Ok(false),
        Err(error) => Err(error),
    }
}

/// Whether a record failed to be read or renamed because it is no longer
/// where it was named: gone, or in a lock's folder replaced or removed
/// since, which macOS answers with `EINVAL` where Linux says `ENOENT`.
fn gone(record: &Path, error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::NotFound || !record.exists()
}

/// Breaks the stale lock whose record is `judged`, once however many
/// writers judge it stale: true when this writer broke it, false when that
/// lock was freed or broken since, and whatever lock stands is left
/// standing. `meanwhile` runs once the one step is made, as a test asks.
fn break_stale(dir: &Path, judged: &str, meanwhile: impl FnOnce()) -> Result<bool, Failure> {
    let broke = take_out(dir, judged).map_err(|error| {
        failed(format!(
            "the stale lock {} could not be broken: {error}",
            dir.join(LOCK).display()
        ))
    })?;
    meanwhile();
    Ok(broke)
}

/// Frees the lock in `dir` when its record is `own`, and removes the
/// lock's folder where it is left empty; a lock of another's is left
/// standing. `meanwhile` runs once the one step is made, as a test asks.
fn free(dir: &Path, own: &str, meanwhile: impl FnOnce()) -> io::Result<()> {
    let ours = take_out(dir, own)?;
    meanwhile();
    if !ours {
        return Ok(());
    }
    // Removed only while empty: a writer that took the lock since renamed
    // its own folder over it, which stands.
    match fs::remove_dir(dir.join(LOCK)) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) if stands(&error) => Ok(()),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(time: &str) -> OffsetDateTime {
        OffsetDateTime::parse(time, &Rfc3339).unwrap()
    }

    /// The name of the record the lock in `dir` holds.
    fn holder_of(dir: &Path) -> String {
        read(dir).unwrap().expect("a lock stands").name
    }

    #[test]
    fn a_late_breaker_never_takes_away_the_lock_its_next_holder_took() {
        let folder = tempfile::tempdir().unwrap();
        let dir = folder.path();
        let now = at("2026-12-19T12:00:00Z");
        let clock = move || now;
        let then = move || now - Duration::from_secs(120);
        let stale = place(dir, "stale@two", &then).unwrap().unwrap();
        // A writer judges the lock stale, and is held back from breaking it.
        let judged = holder_of(dir);
        // Another writer breaks it and takes the lock.
        let (first, broke) = take(dir, "first@one", Duration::from_secs(60), &clock).unwrap();
        assert!(broke.is_some(), "the stale lock was not broken");
        // The first writer breaks the lock it judged; a third writer tries
        // to take the lock in the meanwhile.
        let mut third = None;
        let broken = break_stale(dir, &judged, || {
            third = Some(place(dir, "third@one", &clock).unwrap());
        })
        .unwrap();
        let third = third.expect("the breaker reached no window");
        assert!(third.is_none(), "a third writer took a lock another holds");
        assert!(!broken, "a lock that is not stale was broken");
        assert_eq!(holder_of(dir), first.name);
        std::mem::forget(stale);
    }

    #[test]
    fn a_holder_whose_lock_was_broken_never_takes_away_the_next() {
        let folder = tempfile::tempdir().unwrap();
        let dir = folder.path();
        let now = at("2026-12-19T12:00:00Z");
        let clock = move || now;
        let then = move || now - Duration::from_secs(120);
        // A holder keeps its lock past the stale age, and another writer
        // breaks it and takes the lock.
        let late = place(dir, "late@one", &then).unwrap().unwrap();
        let (next, broke) = take(dir, "next@one", Duration::from_secs(60), &clock).unwrap();
        assert!(broke.is_some(), "the stale lock was not broken");
        // The late holder frees its lock; a third writer tries to take the
        // lock in the meanwhile.
        let mut third = None;
        free(dir, &late.name, || {
            third = Some(place(dir, "third@one", &clock).unwrap());
        })
        .unwrap();
        let third = third.expect("the holder reached no window");
        assert!(third.is_none(), "a third writer took a lock another holds");
        assert_eq!(holder_of(dir), next.name);
        std::mem::forget(late);
    }

    #[test]
    fn a_lock_held_is_read_where_it_stands() {
        let folder = tempfile::tempdir().unwrap();
        let dir = folder.path();
        let clock = || at("2026-12-19T12:00:00Z");
        let lock = place(dir, "operator@one", &clock).unwrap().unwrap();
        for _ in 0..2 {
            let held = read(dir).unwrap().expect("a lock stands");
            assert_eq!(held.name, lock.name);
            assert_eq!(
                held.text,
                "holder: operator@one\ntaken_at: 2026-12-19T12:00:00Z\n"
            );
        }
        drop(lock);
        assert!(read(dir).unwrap().is_none(), "a lock freed stands");
        assert!(!dir.join(LOCK).exists(), "the lock's folder is left");
    }

    #[test]
    fn a_lock_freed_leaves_a_folder_a_writer_takes() {
        let folder = tempfile::tempdir().unwrap();
        let dir = folder.path();
        let clock = || at("2026-12-19T12:00:00Z");
        let first = place(dir, "first@one", &clock).unwrap().unwrap();
        // The record is renamed out and the folder left empty, as a writer
        // that frees the lock leaves it before it removes the folder.
        assert!(take_out(dir, &first.name).unwrap());
        assert!(read(dir).unwrap().is_none(), "an empty folder read as held");
        let next = place(dir, "next@one", &clock).unwrap().expect("taken");
        assert_eq!(holder_of(dir), next.name);
        std::mem::forget(first);
    }

    #[test]
    fn a_lock_record_reads_back() {
        let when = at("2026-10-17T06:30:05+02:00");
        let text = record("operator@one", when).unwrap();
        assert_eq!(
            text,
            "holder: operator@one\ntaken_at: 2026-10-17T06:30:05+02:00\n"
        );
        let (holder, taken_at, read) = parse(&text).unwrap();
        assert_eq!(holder, "operator@one");
        assert_eq!(taken_at, "2026-10-17T06:30:05+02:00");
        assert_eq!(read, when);
    }

    #[test]
    fn a_text_that_is_no_lock_record() {
        for text in [
            "",
            "holder: a\n",
            "taken_at: 2026-10-17T06:30:05Z\n",
            "holder: a\ntaken_at: yesterday\n",
            "holder: a\ntaken_at: 2026-10-17T06:30:05Z\nother: b\n",
            "holder: a\nholder: b\ntaken_at: 2026-10-17T06:30:05Z\n",
        ] {
            assert!(parse(text).is_err(), "{text:?} read as a lock");
        }
    }
}
