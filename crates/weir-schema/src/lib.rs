//! A store's schema, and the one generator that writes both sides of the
//! store from it (each-stores-events-have-one-schema-and-one-generator).
//!
//! The crate reads a store's schema: closed JSON Schema of draft 2020-12,
//! one folder for each version, one file for each event naming the one
//! permission it needs, and the definitions a version's events share. It
//! checks the schema whole and gives every refusal at once, each naming its
//! file and its place. From a schema it accepts, it writes the tool's Rust
//! event types for LiveStore's Rust client, and the TypeScript events of
//! the cloud and the page, LiveStore's `Events.synced` with their Effect
//! Schema and the map of each event's permission. Its check writes nothing,
//! and fails where what a folder holds differs from what it would write.
#![deny(missing_docs)]

mod check;
mod document;
mod json;
mod tree;

pub use check::{check_schema, Event, Refusal, Schema, Version};
pub use document::documents;
pub use tree::{read_schema, Entry, ReadError, Tree};

#[cfg(test)]
mod tests;
