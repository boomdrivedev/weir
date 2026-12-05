//! Deliveries: one message a deliverer owes one or more readers, recorded
//! once under its key with the next sequence number of the deliverer's log, and
//! pending for each reader it names while it lies after that reader's position
//! (a-delivery-is-recorded-once-per-key-and-never-changes,
//! a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
//!
//! The crate holds the four records, `weir-delivery/2`,
//! `weir-handover/1`, `weir-confirmation/2` and `weir-known/1`
//! (a-deliverys-records-name-four-formats,
//! a-deliverys-sequence-number-and-its-readers-position-are-written-in-its-records),
//! with `weir-delivery/1` and `weir-confirmation/1` of the earlier majors
//! read and spelled back as written (every-record-names-its-format-and-major);
//! their two spellings, recutils on a shared branch and JSON on a machine;
//! the calls `record`, `dispatch`, `confirm` and `pending`; `read_after`, the
//! read after a position of a reader with storage of its own
//! (a-reader-with-storage-reads-the-log-after-its-position-through-read-after);
//! `trim`, the records that stay once a deliverer trims its complete
//! deliveries (a-trim-keeps-each-readers-position-and-the-logs-last-sequence-number);
//! `upgrade`, the records in the current majors
//! (an-earlier-logs-positions-end-each-readers-unbroken-run); and the
//! store seam a deliverer implements over its own store.
//!
//! Every call answers from the records, the arguments and the times its
//! caller passes, and returns the records to add, or those that stay,
//! without writing them. The crate reads no clock, holds no store, dispatches
//! nothing and reads no message's words
//! (no-crate-keeps-state-or-outlives-its-call,
//! weir-judges-no-capture-and-starts-no-agent,
//! the-delivery-calls-are-functions-over-records-and-times).
#![deny(missing_docs)]

mod calls;
pub mod json;
mod kept;
mod log;
mod pending;
pub mod rec;
mod record;
mod store;
mod text;

pub use calls::{confirm, dispatch, record, Confirmed, Dispatched, Recorded, Refusal};
pub use kept::{trim, upgrade};
pub use pending::{pending, read_after, Pending, PendingDelivery, PendingReader, ReadAfter};
pub use record::{
    Confirmation, Delivery, Dispatch, Earlier, EarlierConfirmation, EarlierDelivery, Known, Record,
    CONFIRMATION, DELIVERY, DISPATCH, EARLIER_CONFIRMATION, EARLIER_DELIVERY, KNOWN,
};
pub use store::Store;
pub use text::{Key, Message, Reader, Sequence, Span, Time, Way};

#[cfg(test)]
mod tests;
