//! The one check of a value against its version: an event against the
//! file of its version in a store's schema, or a body against its schema
//! of calls, which the Rust that weir's generator writes calls at each end
//! that reads or commits it
//! (each-stores-events-have-one-schema-and-one-generator). Beside it, the
//! read of a value past the properties that its file lacks, for a reader
//! whose pinned schema is older than the value's
//! (a-reader-ignores-properties-its-pinned-set-lacks).
//!
//! A schema is closed JSON Schema of draft 2020-12, one folder for each
//! version, with the definitions its files share in the version's own
//! `shared.schema.json`
//! (each-stores-schema-is-closed-json-schema-one-folder-per-version). The
//! check takes the files' text, a name and a value, fetches nothing and
//! keeps nothing, and refuses a property that the file lacks. The read
//! takes the same, leaves out each such property at any depth, and gives
//! the rest only where the check takes it.
#![deny(missing_docs)]

mod check;
mod read;

pub use check::{check, Failure, Refused, Version};
pub use read::read;

#[cfg(test)]
mod tests;
