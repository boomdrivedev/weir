//! A store's schema, and the one generator that writes both sides of the
//! store from it (each-stores-events-have-one-schema-and-one-generator).
//!
//! The crate reads a store's schema: closed JSON Schema of draft 2020-12,
//! one folder for each version, one file for each event naming the one
//! permission it needs and, where a reader that does not know the event may
//! pass over it, marking it skippable
//! (each-event-is-critical-unless-its-schema-marks-it-skippable), and the
//! definitions a version's events share. It
//! checks the schema whole and gives every refusal at once, each naming its
//! file and its place. From a schema it accepts, it writes the tool's Rust
//! event types for LiveStore's Rust client, and the TypeScript events of
//! the cloud and the page, LiveStore's `Events.synced` with their Effect
//! Schema and the maps of each event's permission and of its skippable
//! mark. The Rust, of a store's
//! schema or of a schema of calls, holds each version's files, the lists
//! of the versions and of the events or bodies by name, and the check of a
//! value against its version through weir-instance
//! (weir-instance-holds-the-one-check-of-a-value-against-its-version).
//! A store's Rust lists the events marked skippable, and holds `Event` too, one enum of each event of each
//! version, which reads an event without each property that its version
//! lacks, and gives its LiveStore input only once the event passes its
//! check
//! (a-stores-generated-event-is-checked-and-names-a-later-version-in-its-variant,
//! a-reader-ignores-properties-its-pinned-set-lacks).
//! Its check writes nothing, and fails where what a folder holds differs
//! from what it would write.
//!
//! Its check holds each event's newest copy of a weir record in a store's
//! schema to weir's one definition of the record, by its shape, and refuses
//! a copy that differs or that names a weir format that weir does not
//! define
//! (each-stores-copy-of-a-weir-record-shape-is-held-to-weirs-one-definition).
//! It holds no older copy, which a released version keeps
//! (a-released-schema-version-only-grows) once a later one replaces the
//! event (each-schema-version-holds-only-what-it-adds-replaces-or-drops),
//! and no body of a schema of calls.
//!
//! It reads a published schema's folder as it stands: beside the version
//! folders, the file `marks.json`, which marks each version beta or
//! stable. It checks the marks with the rest of the schema, in the form
//! the cloud publishes, and gives each version its mark, so a tool reads
//! the marks of the versions it writes through it. A mark changes nothing
//! that the generator writes
//! (weir-schema-reads-a-published-schemas-marks-and-writes-nothing-from-them).
//!
//! Its stable check, which a promotion to stable runs, holds each version
//! that the stable release before carries to that release's folder, where
//! it only grows: by an event's file, by a property that no event
//! requires, or by a shared definition. A change of a schema's
//! description, example or comment alone is no difference. It names each
//! other difference, and gives each growth
//! (a-released-schema-version-only-grows). The
//! caller names the stable release before as a revision of the git
//! repository that holds the schema's folder, and the check reads that
//! release's folder through git; it reads no tag, channel or network, and
//! writes nothing
//! (weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).
//!
//! It reads a schema set, the schemas of one version of their publisher:
//! each folder of the set that holds version folders `v<N>` is a schema,
//! read from a folder or from the tip of a branch in a remote's copy
//! (weir-checks-and-publishes-each-schema-set). Its set compare holds each
//! version of each schema of a stable set to a candidate set, where it
//! only grows, as the stable check holds one schema's, names each other
//! change and gives each growth (a-released-schema-version-only-grows,
//! weir-checks-and-publishes-each-schema-set). Its beta check holds each
//! version of a candidate stable set to the history of the `beta` branch,
//! some set of which held it with the same files
//! (a-schema-version-is-marked-stable-only-with-the-files-it-had-on-beta).
//! A publish commits a set onto the `beta` or the `stable` branch as one
//! whole write of the shared-branch protocol, its commit naming the version
//! and the digest of the version's index
//! (weir-checks-and-publishes-each-schema-set), and onto `stable` runs the
//! set compare and the beta check on the tip it lands on
//! (a-write-lands-only-on-the-tip-it-was-checked-on).
//!
//! Where its maker says so, one store starts over in the published set: its
//! versions of before go, its new ones come in, marked beta where the set
//! holds marks, every other file stays byte for byte, and the set keeps a line that says so
//! (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format).
#![deny(missing_docs)]

mod check;
mod compare;
mod document;
mod json;
mod marks;
mod names;
mod records;
mod release;
mod rust;
mod set;
mod stable;
mod starts_over;
mod tree;
mod typescript;

use std::collections::BTreeMap;
use std::fmt;

pub use check::{check_schema, Event, Form, Refusal, Schema, Version};
pub use compare::{check, compare, generate, Difference, Failure, How, Kind, Outputs};
pub use document::documents;
pub use marks::Mark;
pub use rust::rust;
pub use set::{
    beta_check, compare_sets, compare_sets_but, publish, published, read_set, set_at, BranchError,
    Head, NotHeld, Publication, PublishAsk, PublishError, Published, Set, SetBranch, SetChange,
    SetCompare, SetGrowth,
};
pub use stable::{stable, Change, Changed, Grew, Growth, Stable};
pub use starts_over::{
    publish_start_over, start_over, start_over_on, store_path, StartOver, StartOverAsk,
    StartOverError, StartOverRefusal, STARTED_OVER,
};
pub use typescript::typescript;

/// The files the generator writes into one folder: each file's contents by
/// its name.
pub type Files = BTreeMap<String, String>;

/// A schema the generator could not write from, though its check accepted
/// it: a fault of the generator's, named with what failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GenerateError(pub String);

impl fmt::Display for GenerateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for GenerateError {}
pub use tree::{read_schema, Entry, ReadError, Tree};

#[cfg(test)]
mod tests;
