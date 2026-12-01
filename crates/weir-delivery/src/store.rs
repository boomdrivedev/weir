//! The store seam: a deliverer's store of records, held to the pack
//! through its two calls alone
//! (weir-delivery-alone-spells-a-deliverys-records). weir implements it for
//! no store; a deliverer implements it over its own, which lies where its
//! own statement says
//! (the-delivery-calls-are-functions-over-records-and-times).

use std::fmt::Display;

use crate::record::Record;

/// A deliverer's store of delivery records.
pub trait Store {
    /// Why a read or an add failed, in words the pack shows.
    type Error: Display;

    /// Every record the store holds, in the order added, each as it was
    /// given. Reading changes nothing.
    fn read(&self) -> Result<Vec<Record>, Self::Error>;

    /// Holds `records` after the others, in the order given: every one or
    /// none, saying why where it failed. A store drops none of them but
    /// those of a done delivery its deliverer lets go of whole.
    fn add(&mut self, records: &[Record]) -> Result<(), Self::Error>;
}
