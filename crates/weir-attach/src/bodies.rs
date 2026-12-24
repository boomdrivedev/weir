//! The calls' request and answer bodies: Rust types that weir's generator
//! writes from the published schema of calls `calls/host`, at the commit
//! weir pins, whose folder weir's shell names in `WEIR_PUBLISHED_SCHEMAS`
//! (each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published).
//! The generator writes each version of the pinned set, and the crate
//! sends and reads the bodies of version 7 alone, the newest
//! (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format):
//! it posts each call to `/host/v7/<call>`. The statement keeps its form,
//! `<word>.v1 <name>`, at every version of the calls, and the socket's
//! upgrade keeps `/host/v1/connect`.
//!
//! `weir schema gen "$WEIR_PUBLISHED_SCHEMAS/calls/host" --calls --rust
//! crates/weir-attach/src/bodies`, run in weir's shell, writes the folder
//! `bodies` again: the types, each body's file and the check of a body
//! against its version, which holds it through weir's one check
//! (weir-instance-holds-the-one-check-of-a-value-against-its-version). The
//! crate holds no schema file and no checker of its own: `check` holds a
//! request closed through the generated `check`, `read` reads an answer or
//! a refusal through weir's one read over the version's files, and each
//! gives its refusal in the words a call gives. A test checks that the
//! folder matches the generator's output byte for byte, so the crate's
//! format task leaves the files as prettyplease laid them out.

#[rustfmt::skip]
#[path = "bodies/mod.rs"]
mod written;

pub(crate) use written::v7;

use serde_json::Value;
use weir_instance::Refused;

/// The version of the calls whose bodies the crate sends and reads, and
/// under whose path it calls the Worker: the newest of the pinned set, and
/// one that the pinned published copy marks stable, which a test holds
/// (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format,
/// each-tool-offers-only-schema-versions-the-cloud-speaks). The types it
/// names are the version's own, `v7`.
pub(crate) const VERSION: u32 = 7;

/// A version 7 request or answer body that the crate sends or reads. Each
/// has its own file in the version of the published schema of calls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Body {
    AttachRequest,
    AttachAnswer,
    SyncTokenRequest,
    SyncTokenAnswer,
    ForgeTokenRequest,
    ForgeTokenAnswer,
    FileUploadsRequest,
    FileUploadsAnswer,
    FileDownloadsRequest,
    FileDownloadsAnswer,
    FollowReleasesRequest,
    FollowReleasesAnswer,
    SignInCodeRequest,
    SignInCodeAnswer,
    AttachCodeRequest,
    AttachCodeAnswer,
    Refusal,
}

impl Body {
    /// Every version 7 body that the crate sends or reads.
    #[cfg(test)]
    pub(crate) const ALL: [Body; 17] = [
        Body::AttachRequest,
        Body::AttachAnswer,
        Body::SyncTokenRequest,
        Body::SyncTokenAnswer,
        Body::ForgeTokenRequest,
        Body::ForgeTokenAnswer,
        Body::FileUploadsRequest,
        Body::FileUploadsAnswer,
        Body::FileDownloadsRequest,
        Body::FileDownloadsAnswer,
        Body::FollowReleasesRequest,
        Body::FollowReleasesAnswer,
        Body::SignInCodeRequest,
        Body::SignInCodeAnswer,
        Body::AttachCodeRequest,
        Body::AttachCodeAnswer,
        Body::Refusal,
    ];

    /// The body's name, the `<Name>` in its file's name.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Body::AttachRequest => "AttachRequest",
            Body::AttachAnswer => "AttachAnswer",
            Body::SyncTokenRequest => "SyncTokenRequest",
            Body::SyncTokenAnswer => "SyncTokenAnswer",
            Body::ForgeTokenRequest => "ForgeTokenRequest",
            Body::ForgeTokenAnswer => "ForgeTokenAnswer",
            Body::FileUploadsRequest => "FileUploadsRequest",
            Body::FileUploadsAnswer => "FileUploadsAnswer",
            Body::FileDownloadsRequest => "FileDownloadsRequest",
            Body::FileDownloadsAnswer => "FileDownloadsAnswer",
            Body::FollowReleasesRequest => "FollowReleasesRequest",
            Body::FollowReleasesAnswer => "FollowReleasesAnswer",
            Body::SignInCodeRequest => "SignInCodeRequest",
            Body::SignInCodeAnswer => "SignInCodeAnswer",
            Body::AttachCodeRequest => "AttachCodeRequest",
            Body::AttachCodeAnswer => "AttachCodeAnswer",
            Body::Refusal => "Refusal",
        }
    }
}

/// Checks `value` against the version 7 JSON Schema of `body`, through
/// the generated `check`. When the check fails, the error lists each
/// failing location and the keyword that failed there, and none of the
/// value itself, since a body may contain a code or a token.
pub(crate) fn check(body: Body, value: &Value) -> Result<(), String> {
    let name = format!("v{VERSION}.{}", body.name());
    refused_in_words(body.name(), VERSION, written::check(&name, value))
}

/// Reads `value`, an answer or a refusal, as `body` of version 7: leaves
/// out each property that the pinned file lacks, at any depth, and holds
/// the rest to the file, failing in the words that [`check`] gives. A
/// version that production speaks only grows, so an answer of version 7 can
/// gain an optional property that this pin lacks
/// (a-released-schema-version-only-grows).
pub(crate) fn read(body: Body, value: Value) -> Result<Value, String> {
    let name = format!("v{VERSION}.{}", body.name());
    let answer = weir_instance::read(&[v7::SCHEMA], &name, value);
    refused_in_words(body.name(), VERSION, answer)
}

/// The words of a check's or a read's answer for the body `body` of
/// `version`: each failing location and the keyword that failed there, and
/// none of the value itself. Each folder of generated bodies gives its
/// refusals in these words.
pub(crate) fn refused_in_words<T>(
    body: &str,
    version: u32,
    answer: Result<T, Refused>,
) -> Result<T, String> {
    let failures = match answer {
        Ok(taken) => return Ok(taken),
        Err(Refused::Failed { failures, .. }) => failures,
        Err(fault) => {
            return Err(format!(
                "{body}'s schema of version {version} does not build: {fault}"
            ))
        }
    };
    let mut places: Vec<String> = failures
        .iter()
        .map(|failure| {
            let at = if failure.at.is_empty() {
                "its root"
            } else {
                failure.at.as_str()
            };
            format!("{at} fails `{}`", failure.keyword)
        })
        .collect();
    places.sort();
    places.dedup();
    Err(format!(
        "{body} is not of its schema of version {version}: {}",
        places.join(", ")
    ))
}
