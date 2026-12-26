//! Deliveries: one message a deliverer records for one or more readers,
//! once under its key as an event of the deliverer's own store, and pending
//! for each reader it names while its number in the store's settled order
//! lies after that reader's position among the deliveries of its writer
//! (a-delivery-is-recorded-once-per-key-and-never-changes,
//! a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position,
//! a-reader-keeps-its-own-position). Its calls, answers and fields take the
//! terms of message logs (weirs-delivery-form-uses-the-terms-of-message-logs).
//!
//! The crate holds the four events, `Delivery`, `Handover`, `Confirmation`
//! and `Known`, of the formats `weir-delivery/3`, `weir-handover/1`,
//! `weir-confirmation/3` and `weir-known/1`, none holding a number
//! (a-deliverys-records-name-four-formats); `DEFINITIONS`, the one
//! definition of each as JSON Schema, which each store's copy is held to
//! (each-stores-copy-of-a-weir-record-shape-is-held-to-weirs-one-definition);
//! their two spellings, JSON as
//! each event's arguments in its tool's store and recutils as the pack's
//! cases hold them at rest; the calls `record`, `deliver`, `confirm` and
//! `pending`; `read_after`, the read after a position of a reader with
//! storage of its own
//! (a-reader-with-storage-reads-the-log-after-its-position-through-read-after);
//! `prune`, the done deliveries a deliverer's tables drop
//! (a-prune-keeps-each-readers-position-and-the-logs-last-number); and the
//! store seam a deliverer implements over its own store.
//!
//! Every call takes the events its caller reads from its store, each with
//! its number in the store's settled order and its writer, the LiveStore
//! client that committed it, and counts a delivery at that number. A reader
//! has one position for each writer, so a delivery of one writer that settles
//! before a confirmed one of another stays pending. A call makes no number,
//! keeps no log of its own, and returns the events to commit, or names the
//! deliveries to drop, without writing them. The crate reads no clock, holds
//! no store, delivers nothing and reads no message's words
//! (no-crate-keeps-state-or-outlives-its-call,
//! weir-judges-no-capture-and-starts-no-agent,
//! the-delivery-calls-are-functions-over-records-and-times).
#![deny(missing_docs)]

mod calls;
mod definitions;
mod event;
pub mod json;
mod log;
mod pending;
mod prune;
pub mod rec;
mod store;
mod text;

pub use calls::{confirm, deliver, record, Confirmed, Delivered, Recorded, Refusal};
pub use definitions::DEFINITIONS;
pub use event::{
    Confirmation, Delivery, Event, Handover, Known, Numbered, Position, CONFIRMATION, DELIVERY,
    HANDOVER, KNOWN,
};
pub use pending::{pending, read_after, Pending, PendingDelivery, PendingReader, ReadAfter};
pub use prune::{prune, Pruned};
pub use store::Store;
pub use text::{Key, Message, Number, Reader, Span, Time, Way};

#[cfg(test)]
mod tests;
