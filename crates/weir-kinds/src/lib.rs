//! The kind format, read and checked, a kind's identity and its package,
//! and a lock of kinds.
//!
//! A declaration is TOML. [`read_kinds`] is `read-kinds`
//! (the-kind-format-is-weirs-and-read-through-weir-kinds-alone): given a
//! declaration's text, it returns every kind under its `kinds` table, each
//! with its stages, its agents' settings and the sections the format does
//! not name, and apart from them the settings given to kinds the
//! declaration does not declare, or refuses the declaration whole, naming
//! every field that fails it
//! (a-kind-declaration-is-checked-whole-and-refused-naming-the-field).
//!
//! A stage holds its [`Policy`], which says who ends it: `auto`, as it is
//! when left out, once its deliverable exists, or `manual`, which also waits
//! for a person's word. An auto stage has one [`Deliverable`], and not
//! claims, which a person answers; a manual stage may have none, and has at
//! most one agent and no repeat. A stage that breaks any of these is
//! refused, and so is one that holds `conversation`, `proposes`, `wait` or
//! `ending`, keys the format reads no more, each with the key to write in
//! its place (a-stages-end-takes-the-policy-auto-or-manual). A stage also
//! says whether it repeats, whether it hibernates and whether it asks for
//! every rule of its repository
//! (a-kind-declaration-is-checked-whole-and-refused-naming-the-field,
//! a-stage-that-plans-designs-or-judges-starts-with-every-rule-of-its-repository).
//! How a stage is ended, what its hibernating means and which rules it gets
//! are the caller's
//! (weir-resolves-no-kind-name-and-checks-no-agent-setting).
//!
//! A kind's stages are one or more, or none where it lands, declared as
//! `stages = []`. A kind that lands may say what its merges land as, one
//! lowercase word returned as written
//! (flume-lands-a-place-under-its-title-and-its-kinds-type). A kind that
//! lands with no stages may name its landing fix, the kind a place runs when
//! the merge queue sends its branch back, by that kind's identity with its
//! version returned as written, and how many landing fixes it runs; which
//! kind that identity resolves to is the caller's
//! (a-kind-that-lands-names-its-landing-fix-by-identity-in-both-formats).
//! An elaboration kind's section is returned unread among the kind's
//! sections: whoever runs places never looks inside it, and whoever runs
//! elaborations reads it with [`read_elaboration`].
//!
//! A `[kinds.<kind>]` table holding `regions` and no `stages` is a
//! statechart kind, a [`StatechartKind`]: `read-kinds` returns it in the
//! declaration's `statecharts`, beside the simple kinds in its `kinds`, its
//! statechart read into the engine's types, the kind's name and version the
//! statechart's own, and each state's stage-template parameters read by the
//! state's path, its policy and what is refused beside it as a simple
//! kind's stage has them
//! (a-statechart-kind-is-read-by-read-kinds-and-checked-whole,
//! a-stages-end-takes-the-policy-auto-or-manual). A
//! statechart kind is checked whole, as a simple kind is. The engine's
//! crate is re-exported whole, as [`weir_engine`], so that a reader names a
//! statechart's types at the version `read-kinds` reads into.
//!
//! A kind of either format may name its change reader, `change_reader`, by
//! the plugin that gives it, returned as written; a kind that names none
//! reads no change. Finding the plugin, and saying whether a host holds
//! one, are the caller's
//! (a-kind-names-its-change-reader-by-the-plugin-that-gives-it,
//! weir-resolves-no-kind-name-and-checks-no-agent-setting).
//!
//! A kind of either format that reads gives, by its `unknown_keys`, every
//! key of its tables that the format does not name, each an [`UnknownKey`]:
//! the table that holds it, whether it is a table itself, and the key to
//! write in its place, where the format has one. [`KindSettings`] and
//! [`PackageKind`] give theirs too. weir refuses none of them: the tool
//! that runs the kind refuses each but `doc` and `note`, and passes over a
//! table with no suggestion, which is another tool's
//! (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused). A
//! key of a state's `params` is on no list, since a template's parameters
//! are their reader's
//! (a-statechart-kind-is-read-by-read-kinds-and-checked-whole).
//!
//! A read depends on the text alone and changes nothing
//! (the-kind-format-is-weirs-and-read-through-weir-kinds-alone). Which
//! declaration a kind's name resolves to, among a tool's own, a
//! repository's and a launch's, and how settings given to a kind declared
//! elsewhere join that kind's own, are the caller's rule, never this
//! crate's (weir-resolves-no-kind-name-and-checks-no-agent-setting).
//!
//! A kind's identity is its source, its name and its version: an
//! [`Identity`] reads from and spells `<source>/<name>@<version>`, and a
//! [`NamedKind`] is a kind's name with its source or its version left out,
//! as a reader is given it
//! (a-kinds-identity-is-its-source-name-and-version). [`check_name`] is the
//! one check of a source's or a kind's name, and [`REPO`] and [`LAUNCH`]
//! are the sources of a repository's and a launch's kinds.
//!
//! A package holds one kind at one version with every part it names.
//! [`read_package`] is `read-package` over a package's files given as paths
//! and bytes, and [`read_package_dir`] over a folder, walked without
//! following a link: given the identity it is held at, each gives the
//! package's one kind with that identity and its content hash, or refuses
//! the package whole, naming every field
//! (a-package-declares-one-kind-and-holds-no-symbolic-link). A
//! [`ContentHash`] is the kind format's, computed by [`ContentHash::of`]
//! alone over every regular file and its path within the package, through
//! weir-capture's sha256, so where a package lies and when it was written
//! never reach it (a-packages-content-hash-is-one-function).
//!
//! A [`Lock`] records kinds by identity, each with its content hash, and
//! holds an identity at most once. [`read_lock`] is `read-lock`: given a
//! lock's text, every identity it records with its hash, or the lock
//! refused whole, naming every field
//! (a-lock-of-kinds-records-each-identity-once-with-its-hash).
//! [`spell_lock`] gives a lock's text in the kind format's form, its
//! entries in identity order, which `read-lock` reads back as it was;
//! writing the file is the reader's
//! (no-crate-keeps-state-or-outlives-its-call,
//! the-kind-format-is-weirs-and-read-through-weir-kinds-alone).
//! [`Lock::check`] says whether a lock records a package's identity at its
//! content hash, or refuses it where the lock records another, naming the
//! kind and both hashes. Which locks a reader checks, and whether a kind no
//! lock records runs, are the reader's rule
//! (weir-resolves-no-kind-name-and-checks-no-agent-setting).
//!
//! The values of the sections a reader does not know are [`toml`]'s,
//! re-exported so that a caller names the same version.

#![warn(missing_docs)]

mod deliverable;
mod elaboration;
mod fields;
mod guard;
mod hash;
mod identity;
mod kinds;
mod lock;
mod name;
mod package;
mod policy;
mod refusal;
mod repeat;
mod statechart;
mod unknown;

pub use deliverable::Deliverable;
pub use elaboration::{read_elaboration, Elaboration};
pub use hash::{ContentHash, HashRefusal};
pub use identity::{Identity, NamedKind, LAUNCH, REPO};
pub use kinds::{read_kinds, Declaration, Kind, KindAgents, KindSettings, Stage};
pub use lock::{read_lock, spell_lock, Checked, Lock, LockEntry, Mismatch};
pub use name::{check_name, NameRefusal};
pub use package::{read_package, read_package_dir, Package, PackageKind};
pub use policy::Policy;
pub use refusal::{Problem, Refusal};
pub use repeat::Repeat;
pub use statechart::{Join, ParamAgents, Params, StatechartKind};
/// The TOML crate whose values a section the format does not name holds
/// (the-kind-format-is-weirs-and-read-through-weir-kinds-alone), so that a
/// caller reads them with the same version.
pub use toml;
pub use unknown::UnknownKey;
/// The engine's crate, whose types a statechart kind's statechart is read
/// into (a-statechart-kind-is-read-by-read-kinds-and-checked-whole), so
/// that a caller names the same version.
pub use weir_engine;

#[cfg(test)]
mod tests;
