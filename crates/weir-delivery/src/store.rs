//! The store seam: a deliverer's store, held to the pack through its two
//! calls alone (weir-delivery-alone-spells-a-deliverys-records). weir
//! implements it for no store; a deliverer implements it over its own,
//! whose events each name `v<N>.<Name>` in its schema
//! (every-tools-records-for-a-drive-are-its-livestore-store,
//! the-delivery-calls-are-functions-over-records-and-times).

use std::fmt::Display;

use crate::event::{Event, Numbered};

/// A deliverer's store of delivery events.
pub trait Store {
    /// Why a read or an add failed, in words the pack shows.
    type Error: Display;

    /// Every event the store holds, in its settled order, each as it was
    /// given with its number there, the numbers rising
    /// (a-reader-keeps-its-own-position), and with its writer, the id of the
    /// LiveStore client that committed it. Reading changes nothing. A store
    /// drops no event from what it reads
    /// (a-prune-keeps-each-readers-position-and-the-logs-last-number).
    fn read(&self) -> Result<Vec<Numbered>, Self::Error>;

    /// Commits `events` after the others, in the order given: every one or
    /// none, saying why where it failed. The store numbers them after every
    /// event it holds.
    fn add(&mut self, events: &[Event]) -> Result<(), Self::Error>;
}
