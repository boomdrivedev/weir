//! Deliveries: one message a deliverer owes one or more readers, recorded
//! once under its key with the next number of the deliverer's log, and
//! pending for each reader it names while it lies after that reader's position
//! (a-delivery-is-recorded-once-per-key-and-never-changes,
//! a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
//! Its calls, answers and fields take the terms of message logs
//! (weirs-delivery-form-uses-the-terms-of-message-logs).
//!
//! The crate holds the four records, `weir-delivery/2`,
//! `weir-handover/1`, `weir-confirmation/2` and `weir-known/1`
//! (a-deliverys-records-name-four-formats,
//! a-deliverys-number-and-its-readers-position-are-written-in-its-records),
//! with `weir-delivery/1` and `weir-confirmation/1` of the earlier majors
//! read and spelled back as written (every-record-names-its-format-and-major);
//! their two spellings, recutils on a shared branch and JSON on a machine;
//! the calls `record`, `deliver`, `confirm` and `pending`; `read_after`, the
//! read after a position of a reader with storage of its own
//! (a-reader-with-storage-reads-the-log-after-its-position-through-read-after);
//! `prune`, the records that stay once a deliverer prunes its done
//! deliveries (a-prune-keeps-each-readers-position-and-the-logs-last-number);
//! `upgrade`, the records in the current majors
//! (an-earlier-logs-positions-end-each-readers-unbroken-run); and the
//! store seam a deliverer implements over its own store.
//!
//! Every call answers from the records, the arguments and the times its
//! caller passes, and returns the records to add, or those that stay,
//! without writing them. The crate reads no clock, holds no store, delivers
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

pub use calls::{confirm, deliver, record, Confirmed, Delivered, Recorded, Refusal};
pub use kept::{prune, upgrade};
pub use pending::{pending, read_after, Pending, PendingDelivery, PendingReader, ReadAfter};
pub use record::{
    Confirmation, Delivery, Earlier, EarlierConfirmation, EarlierDelivery, Handover, Known, Record,
    CONFIRMATION, DELIVERY, EARLIER_CONFIRMATION, EARLIER_DELIVERY, HANDOVER, KNOWN,
};
pub use store::Store;
pub use text::{Key, Message, Number, Reader, Span, Time, Way};

#[cfg(test)]
mod tests;
