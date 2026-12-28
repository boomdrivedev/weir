//! The sync calls' answer body: Rust types that weir's generator writes
//! from the published schema of calls `calls/sync`, at the commit weir
//! pins, whose folder weir's shell names in `WEIR_PUBLISHED_SCHEMAS`
//! (each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published).
//! The generator writes each version of the pinned set, and the crate
//! reads version 1's `SnapshotAnswer` alone, the answer to a store's
//! snapshot ask, which sends no body. It reads no `LedgerSnapshot`: a host
//! never starts its copy from a snapshot.
//!
//! `weir schema gen "$WEIR_PUBLISHED_SCHEMAS/calls/sync" --calls --rust
//! crates/weir-attach/src/sync_bodies`, run in weir's shell, writes the
//! folder `sync_bodies` again: the types, each body's file and the check
//! of a body against its version
//! (weir-instance-holds-the-one-check-of-a-value-against-its-version). The
//! crate sends no body of the sync calls, so it holds none closed: `read`
//! reads an answer through weir's one read over the version's files, past
//! each property that they lack. A test checks that the folder matches the
//! generator's output byte for byte, so the crate's format task leaves the
//! files as prettyplease laid them out.

#[rustfmt::skip]
#[path = "sync_bodies/mod.rs"]
mod written;

pub(crate) use written::v1;

use serde_json::Value;

use crate::bodies::refused_in_words;

/// The version of the sync calls whose bodies the crate reads: the newest
/// of the pinned set, and one that the pinned published copy marks stable,
/// which a test holds
/// (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format,
/// each-tool-offers-only-schema-versions-the-cloud-speaks).
pub(crate) const VERSION: u32 = 1;

/// A version 1 body of the sync calls that the crate reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Body {
    SnapshotAnswer,
}

impl Body {
    /// The body's name, the `<Name>` in its file's name.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Body::SnapshotAnswer => "SnapshotAnswer",
        }
    }
}

/// Reads `value`, an answer, as `body` of version 1: leaves out each
/// property that the pinned file lacks, at any depth, and holds the rest to
/// the file, failing in the words of the host calls' read: each failing
/// location and the keyword that failed there, and none of the value
/// itself. A version that production speaks only grows, so an answer of
/// version 1 can gain an optional property that this pin lacks
/// (a-released-schema-version-only-grows).
pub(crate) fn read(body: Body, value: Value) -> Result<Value, String> {
    let name = format!("v{VERSION}.{}", body.name());
    let answer = weir_instance::read(&[v1::SCHEMA], &name, value);
    refused_in_words(body.name(), VERSION, answer)
}
