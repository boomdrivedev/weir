//! The reader of the host's copy of an account's ledger: the one reader
//! through which every tool that counts approvals reads the account's
//! teams and their members, so that no tool parses the ledger's form
//! (weir-reads-the-hosts-copy-of-the-ledger-for-every-tool). It reads a
//! copy that `weir-resident` opened, and keeps nothing
//! (the-residents-skeleton-is-the-one-weir-crate-that-keeps-state,
//! no-crate-keeps-state-or-outlives-its-call).
//!
//! The ledger's events are Rust that weir's generator writes from
//! `stores/ledger` of the published schemas at the commit weir pins, whose
//! folder weir's shell names in `WEIR_PUBLISHED_SCHEMAS`, every version
//! that it holds
//! (each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published,
//! weir-pins-the-published-schemas-as-an-input-of-its-shell,
//! each-stores-events-have-one-schema-and-one-generator).
//! `weir schema gen "$WEIR_PUBLISHED_SCHEMAS/stores/ledger" --rust
//! crates/weir-ledger/src/events`, run in weir's shell, writes the folder
//! `events` again, and a test holds it to the generator's output byte for
//! byte, so the crate's format task leaves the files as prettyplease laid
//! them out. An event is read only once it passes its version's check
//! (a-stores-generated-event-is-checked-and-names-a-later-version-in-its-variant).
#![deny(missing_docs)]

#[rustfmt::skip]
#[path = "events/mod.rs"]
mod events;

#[cfg(test)]
mod tests;
