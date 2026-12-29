//! The reader of the host's copy of an account's ledger: the one reader
//! through which every tool that counts approvals reads the account's
//! teams and their members, each principal's keys and each store's heads,
//! so that no tool parses the ledger's form
//! (weir-reads-the-hosts-copy-of-the-ledger-for-every-tool). It reads a
//! copy that `weir-resident` opened, and keeps nothing
//! (the-residents-skeleton-is-the-one-weir-crate-that-keeps-state,
//! no-crate-keeps-state-or-outlives-its-call).
//!
//! The ledger's events are Rust that weir's generator writes from
//! `stores/ledger` of the published schemas at the commit weir pins, whose
//! folder weir's shell names in `WEIR_PUBLISHED_SCHEMAS`, its one version
//! (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format).
//! Where who stands for an event decides whether it needs a proof, the event
//! says so in one required field, a union: a first key's `vouchedBy`, a
//! role's `givenBy`, a head's `writtenBy` and a removed host's `removedBy`.
//! Whom a drive's access names is such a field too, `to`.
//! The reader matches each kind by its name, reads no absence as a kind, and
//! refuses a signature that is there and does not verify
//! (each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published,
//! weir-pins-the-published-schemas-as-an-input-of-its-shell,
//! each-stores-events-have-one-schema-and-one-generator).
//! `weir schema gen "$WEIR_PUBLISHED_SCHEMAS/stores/ledger" --rust
//! crates/weir-ledger/src/events`, run in weir's shell, writes the folder
//! `events` again, and a test holds it to the generator's output byte for
//! byte, so the crate's format task leaves the files as prettyplease laid
//! them out. An event is read without each property that its version in
//! the pinned definition lacks, and only once the rest passes the
//! version's check; the digest of an event, and the root of a head, are of
//! the event as the log holds it, with each such property
//! (a-reader-ignores-properties-its-pinned-set-lacks,
//! a-stores-generated-event-is-checked-and-names-a-later-version-in-its-variant).
//!
//! A tool opens an account's copy through [`opening`]: the store `ledger`
//! with the account's id in place of a drive's, the copy's schema of each
//! event and no table of the ledger's, and the ledger as the cloud speaks
//! it, each event name of the generated Rust, which a test holds to the
//! events of the pinned copy, whose marks a test of its own holds to list
//! each version that weir speaks
//! (the-ledgers-copy-opens-as-the-store-ledger-of-its-account,
//! until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format).
//! The tool gives its build, and `weir-resident` adds the table `build`
//! with the build's name
//! (a-copy-names-its-build-by-the-default-of-an-empty-build-table).
//!
//! [`Ledger::read`] is the one read of a copy. It reads the copy's events
//! from its first entry up to the last head that the copy took, which
//! `weir-resident` holds to the head's root again, so it counts only the
//! entries that the head proves, and each answer names that head
//! (a-key-event-counts-only-with-its-domains-proof,
//! a-host-takes-a-ledger-head-only-when-it-extends-the-last-it-took). A
//! copy with no backend answers that it has none, and one that has taken
//! no head answers behind. A computer's own ledger, opened as [`LOCAL`], has
//! no cloud, and [`Ledger::read_local`] reads it: its first entry makes a local domain,
//! and its owner's signatures prove that entry and each later one but a store's
//! head, or the read is refused, naming the entry. It gives its owner, their keys and each
//! machine's keys in the forms that an account's ledger gives, and
//! [`TrustDomain`] says which of the two was read
//! (a-local-trust-domain-holds-one-person-its-owner).
//!
//! One process holds a computer's own ledger, so every other tool asks that
//! one for the entries and gives them to [`Ledger::read_entries`], each a
//! [`LogEntry`]. Nothing in the entries shows that the last of them are
//! there, so either way the caller says what it knows of the ledger,
//! [`Known`]. The two ways in share one judgment
//! (a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself).
//!
//! The read stops just before an event that weir's pinned definition lacks,
//! and marks each answer that needs that entry or a later one stale, naming
//! it
//! (each-event-is-critical-unless-its-schema-marks-it-skippable). A
//! question asked at an entry past the head answers [`Behind`]
//! (a-gate-check-fails-what-it-cannot-read). One event that fails its
//! version's check, a check of the keys or its order refuses the whole
//! read: no team, no key and no head
//! (weir-gives-nothing-from-a-ledger-copy-whose-events-do-not-fold). It
//! names each event by the generated definition and classes each event of
//! it as a team event, a key event, a member's role, an entry of a drive's
//! access, a store's head or one
//! that carries nothing, so that a renamed or a new event of the ledger fails its build
//! or its tests
//! (a-reader-names-each-event-by-its-stores-generated-definition).
//!
//! The words of a refusal, of a stop and of a head that counts for nothing
//! quote what an entry holds, each character that would steer a terminal or
//! end a line written as its escape. The fields beside them hold it as the
//! entry does, and so does each [`StoreHead`].
//!
//! From the read:
//!
//! - [`Teams`] gives the teams that stand at a moment, each with its
//!   members by their member ids, found by the name that a file writes
//!   after `@`. The end of a member's role takes them off each team. The
//!   read answers no drive's grants
//!   (a-teams-member-holds-a-role-in-the-ledger,
//!   weir-ledger-reads-each-teams-members-from-the-copys-log,
//!   a-gate-counts-an-approval-only-from-its-teams).
//! - The keys: the domain's digest, each [`Principal`]'s id, the keys that
//!   stand for a principal at an entry and a key's holder. Each key event
//!   is checked again as every copy checks it: its principal's chain, no
//!   key registered twice, a revocation of a key that stands, a machine
//!   event's head, each `timber-key` signature under a key that stands for
//!   its signer and that a touch signs with, through `weir-sign`, a signed
//!   first key's under that key itself over this ledger's domain, and a
//!   host's signed registration, through `weir-attach`'s check of a host's
//!   statement
//!   (each-principals-key-events-form-their-own-chain,
//!   a-key-the-ledger-has-held-is-never-registered-in-it-again,
//!   who-signed-is-read-from-the-key,
//!   the-cloud-writes-a-first-key-only-at-a-sign-in,
//!   a-person-signs-each-act-with-the-key-itself).
//! - The account's setting of persons' plain SSH keys at an entry,
//!   [`PlainKeys`]: forbidden until an owner allows them. A member's plain
//!   key is registered only while the setting allows it, and each answer of
//!   a key says whether the setting forbids it there
//!   (an-accounts-ledger-forbids-a-persons-plain-ssh-key-until-an-owner-allows-it).
//! - Each entry of a drive's access that counts for nothing, [`PassedOver`],
//!   with why: a grant whose signer signed a kind of person that is not what the
//!   ledger holds of them at its place, a removal that names no grant that
//!   stands there, or either whose signature fails
//!   (a-drives-access-entry-is-signed-in-timber-grant-after-the-drives-last-access-event).
//! - The store heads: each [`StoreHead`] as the ledger holds it, the first
//!   one that holds an [`Act`], by its size and by the answer of the act's
//!   store that the head is of its own tree, and whether an act's key counts
//!   for good, [`Counted`], which a member's plain key does only where the setting
//!   allows it. In a computer's own ledger a head counts only by the key of a
//!   machine that the ledger held for the head's host at its entry, and each
//!   other head is given as [`Uncounted`], with why
//!   (each-store-writes-its-signed-head-into-the-ledger,
//!   an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
#![deny(missing_docs)]

mod access;
#[rustfmt::skip]
#[path = "events/mod.rs"]
mod events;
mod heads;
mod keys;
mod local;
mod opening;
mod plain;
mod read;
mod roles;
mod teams;

pub use access::{AccessFault, PassedOver};
pub use heads::{Act, Counted, HeadFault, HeadWriter, StoreHead, Uncounted};
pub use keys::{Held, Part, PlainKeys, Principal, StandingKey};
pub use local::{Known, LOCAL};
pub use opening::{fields, local_fields, opening, schema, spoken};
pub use read::{Answer, At, Behind, Fault, HeadAt, Ledger, Stop, TrustDomain, Unread, Words};
pub use teams::{Members, Standing, Team, Teams};
/// An entry of a ledger as its log holds it, and as its JSON gives it: its
/// `number`, `parent`, `name`, `args`, `client` and `session`. Its digest and
/// the ledger's root cover all six.
pub use weir_tree::Event as LogEntry;
/// The root of a [`HeadAt`], which a tool keeps as its text.
pub use weir_tree::TreeHash;

#[cfg(test)]
mod tests;
