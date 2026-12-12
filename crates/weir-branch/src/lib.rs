//! The shared-branch write protocol: how every writer of a shared branch
//! reads it and writes it, so that no write is lost and no two writes move
//! the branch from one tip (a-write-lands-only-on-the-tip-it-was-checked-on).
//!
//! A write is formed by its caller against the tip read, checked there,
//! made one commit through a temporary index touching no working copy, and
//! landed only while the branch still stands at that tip; a moved branch
//! has it formed again on the new tip, up to the writer's bound. A lock in
//! the git directory keeps one machine's writers in turn and never stands
//! in for the move from the tip read.
//!
//! The crate keeps nothing between calls: the branch, its cache, the bound,
//! the lock's stale age and the clock are the caller's to hand in. It runs
//! git and `recfix` for the write it was asked to make, each ended before
//! the call returns (no-crate-keeps-state-or-outlives-its-call). Each try of
//! git's that reaches the remote, the fetch, the listing and the push, is
//! ended at `weir-bounded`'s limit or at its caller's halt, whichever comes
//! first, with everything it started; a try begun with its halt set runs no
//! git (weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote,
//! no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit).

mod commit;
mod git;
pub mod keeper;
pub mod lock;
mod recfix;
#[cfg(test)]
mod silent;
pub mod write;

pub use keeper::{read, Branch, Failure, Files, Place, Remote, Step, Tip, TipError};
pub use lock::{Broken, LOCK};
pub use weir_bounded::Halt;
pub use write::{write, Ask, Landed, Nothing, WriteError, Written, BOUND};

#[cfg(test)]
mod tests;
