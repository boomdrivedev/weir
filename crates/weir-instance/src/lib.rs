//! The one check of a value against its version: an event against the
//! file of its version in a store's schema, or a body against its schema
//! of calls, which the Rust that weir's generator writes calls at each end
//! that reads or commits it
//! (each-stores-events-have-one-schema-and-one-generator).
//!
//! A schema is closed JSON Schema of draft 2020-12, one folder for each
//! version, with the definitions its files share in the version's own
//! `shared.schema.json`
//! (each-stores-schema-is-closed-json-schema-one-folder-per-version). The
//! check takes the files' text, a name and a value, fetches nothing and
//! keeps nothing.
#![deny(missing_docs)]

mod check;

pub use check::{check, Failure, Refused, Version};

#[cfg(test)]
mod tests;
