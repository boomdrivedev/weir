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
//!
//! A tool opens an account's copy through [`opening`]: the store `ledger`
//! with the account's id in place of a drive's, the copy's schema of each
//! event and no table of the ledger's, and the ledger as the cloud speaks
//! it, each version that the pinned copy marks stable
//! (the-ledgers-copy-opens-as-the-store-ledger-of-its-account,
//! each-tool-offers-only-schema-versions-the-cloud-speaks). The tool gives
//! its build, and `weir-resident` adds the table `build` with the build's
//! name
//! (a-copy-names-its-build-by-the-default-of-an-empty-build-table).
//!
//! [`Teams`] reads each team of the account from the team events of the
//! copy's log, in the log's order, and gives the teams that stand at a
//! moment, each with its members by their member ids, found by the name
//! that a file writes after `@`. A copy whose team events do not fold
//! answers no team
//! (weir-ledger-reads-each-teams-members-from-the-copys-log,
//! a-ledger-copy-whose-team-events-do-not-fold-answers-no-team,
//! a-gate-counts-an-approval-only-from-its-teams). It names each event by
//! the generated definition and classes each event of it, as a team event
//! that it reads or one that carries nothing for the teams, so that a
//! renamed or a new event of the ledger fails its build or its tests
//! (a-reader-names-each-event-by-its-stores-generated-definition).
#![deny(missing_docs)]

#[rustfmt::skip]
#[path = "events/mod.rs"]
mod events;
mod heads;
mod keys;
mod opening;
mod read;
mod teams;

pub use heads::{Act, Counted, StoreHead};
pub use keys::{Held, Part, Principal, StandingKey};
pub use opening::{opening, schema, spoken, SPOKEN};
pub use read::{Answer, At, Behind, Fault, HeadAt, Ledger, Stop, Unread, Words};
pub use teams::{Members, Standing, Team, Teams};

#[cfg(test)]
mod tests;
