//! The shared-branch write protocol: how every writer of a shared branch
//! reads it and writes it, so that no write is lost and no two writes move
//! the branch from one tip (a-write-lands-only-on-the-tip-it-was-checked-on).
//!
//! A branch on a remote is read from its copy, the bare cache the caller
//! names: a read gives the tip the copy holds, with no call to the remote,
//! and one fetch brings the branches a caller names, and every branch under
//! the prefixes it names, into the copy in one call
//! (sluice-host-alone-fetches-and-only-when-an-act-asks).
//!
//! A write is formed by its caller against the copy's tip, checked there,
//! made one commit through a temporary index touching no working copy, and
//! pushed with that tip as the expected old value, so it lands only while
//! the branch still stands at it. It makes no call before the push, and
//! fetches its branch only after the remote refuses the push; a moved
//! branch then has it formed again on the new tip, up to the writer's
//! bound (a-write-lands-only-on-the-tip-it-was-checked-on). A lock in the
//! git directory keeps one machine's writers in turn and never stands in
//! for the move from the tip read.
//!
//! A whole write is one write whose commit's tree holds exactly the files
//! its caller gives, none of the tip's kept, for a branch whose every
//! commit is one whole artifact; it is formed, checked, landed and replayed
//! as every write is, and a branch of records keeps the write that adds or
//! replaces files alone (a-write-is-one-commit-pushed-with-its-expected-tip).
//! A tip's commit message and its time, its committer's date at its
//! offset, and a branch's history, each commit its tip reaches, are read
//! from the copy with no call to the remote
//! (weir-branch-reads-its-copy-and-a-write-fetches-only-after-a-refused-push).
//!
//! The crate keeps nothing between calls: the branch, its copy, the bound,
//! the lock's stale age and the clock are the caller's to hand in. It runs
//! git and `recfix` for the write it was asked to make, each ended before
//! the call returns (no-crate-keeps-state-or-outlives-its-call). Each try of
//! git's that reaches the remote, the fetch and the push, is ended at
//! `weir-bounded`'s limit or at its caller's halt, whichever comes first,
//! with everything it started; a try begun with its halt set runs no git
//! (weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote,
//! no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit).

// The tests' one helper for a halt set mid-call, weir-bounded's own.
#[cfg(test)]
#[path = "../../weir-bounded/tests/processes/begun.rs"]
mod begun;
mod commit;
mod git;
pub mod keeper;
pub mod lock;
mod recfix;
#[cfg(test)]
mod silent;
pub mod write;

pub use keeper::{
    check_url, history, read, Branch, Failure, Files, Place, Remote, Step, Tip, TipError,
};
pub use lock::{Broken, LOCK};
pub use weir_bounded::Halt;
pub use write::{write, write_whole, Ask, Landed, Nothing, WriteError, Written, BOUND};

#[cfg(test)]
mod tests;
