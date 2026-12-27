//! The one check of a value against its version: an event against the
//! file of its version in a store's schema, or a body against its schema
//! of calls, which the Rust that weir's generator writes calls at each end
//! that reads or commits it
//! (each-stores-events-have-one-schema-and-one-generator). Beside it, the
//! read of a value past the properties that its file lacks, for a reader
//! whose pinned schema is older than the value's
//! (a-reader-ignores-properties-its-pinned-set-lacks), and the check of what
//! a writer means to write, which names each such property.
//!
//! A schema is closed JSON Schema of draft 2020-12, one folder for each
//! version, with the definitions its files share in the version's own
//! `shared.schema.json`
//! (each-stores-schema-is-closed-json-schema-one-folder-per-version). The
//! check takes the files' text, a name and a value, fetches nothing and
//! keeps nothing, and refuses a property that the file lacks. The read
//! takes the same, leaves out each such property at any depth, and gives
//! the rest only where the check takes it. The writer's check refuses the value
//! for them, by their places.
//!
//! Each of the three builds a checker for its one value. A caller with many
//! values of a name asks [`checker`] for its [`Checker`] and holds it: its
//! three calls answer as the functions do, with the same words, and build
//! nothing. This crate holds none
//! (weir-instance-holds-the-one-check-of-a-value-against-its-version):
//! [`Checkers`] names what a holder gives, and the holder is another crate's.
#![deny(missing_docs)]

mod check;
mod read;

pub use check::{check, checker, Checker, Checkers, Failure, Refused, Version};
pub use read::{read, write};

#[cfg(test)]
mod tests;
