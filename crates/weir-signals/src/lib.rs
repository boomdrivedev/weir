//! The inbox of the statement in boomdrivedev/blueprints
//! `design/weir/requirements.md`: the records an inbox keeps beside its
//! captures, where each lies, and every write it takes, fixed once so that
//! every host and tool reads and writes one inbox the same way.
//!
//! The crate holds the layout, where each record lies under `inbox/`, and
//! the inbox read whole from one tip
//! (each-capture-lies-where-its-key-fixes); each record's format and major
//! (every-record-names-its-format-and-major); the signal and the reading
//! (a-signals-identity-is-its-key-and-its-number); the move and the batch
//! (a-signal-has-at-most-one-standing-move,
//! a-batch-is-written-whole-and-an-unmoved-signal-is-never-deleted); the
//! item, its brief and its sends
//! (an-items-signals-and-weight-are-read-from-standing-moves); the check
//! every write passes (a-capture-a-signal-and-a-move-never-change); and the
//! import operation (an-import-is-written-by-the-import-operation-alone).
//!
//! An inbox is read whole from the files of one tip, which the caller hands
//! in, and every operation forms its write from that read and checks it
//! there, so the write protocol can form it again on a new tip and every
//! check is made again (a-write-lands-only-on-the-tip-it-was-checked-on).
//! The crate reads no repository and runs no program: every function
//! answers from its arguments alone
//! (no-crate-keeps-state-or-outlives-its-call).

pub mod format;
pub mod import;
pub mod inbox;
pub mod item;
pub mod layout;
pub mod moves;
pub mod signal;
mod stands;
pub mod write;

pub use format::{Format, FormatError};
pub use import::{
    CaptureRefused, ImportReport, Imported, ImportedCapture, ImportedMove, ImportedSignal,
    MoveNotTaken, NEW_TERRITORY,
};
pub use inbox::{InboxAt, InboxError, ItemAt, Unmoved, Weight};
pub use item::{Item, MadeBy, Outcome, SendRecord};
pub use layout::Place;
pub use moves::{Batch, Decision, Move, NewMove, Proposal, Word};
pub use signal::{ReadSignal, Signal, SignalId};
pub use write::{NotTaken, Refused, Write};

#[cfg(test)]
mod tests;
