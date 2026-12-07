//! The calls' request and answer bodies: Rust types that weir's generator
//! writes from the JSON Schemas in the crate's `schema` folder
//! (a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins).
//!
//! `weir schema gen crates/weir-attach/schema --calls --rust
//! crates/weir-attach/src/bodies` writes the folder `bodies`. A test checks
//! that the folder matches the generator's output byte for byte, so the
//! crate's format task leaves the files as prettyplease laid them out.

#[rustfmt::skip]
#[path = "bodies/mod.rs"]
mod written;

pub(crate) use written::v1;

use serde_json::Value;

/// A version 1 request or answer body. Each has its own file in the
/// crate's schema.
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
    Refusal,
}

/// The definitions that all version 1 bodies share, `shared.schema.json`.
const SHARED: &str = include_str!("../schema/v1/shared.schema.json");

impl Body {
    /// Every version 1 body.
    #[cfg(test)]
    pub(crate) const ALL: [Body; 9] = [
        Body::AttachRequest,
        Body::AttachAnswer,
        Body::SyncTokenRequest,
        Body::SyncTokenAnswer,
        Body::ForgeTokenRequest,
        Body::ForgeTokenAnswer,
        Body::FileUploadsRequest,
        Body::FileUploadsAnswer,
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
            Body::Refusal => "Refusal",
        }
    }

    /// The text of the body's schema, `v1/<Name>.schema.json`, built into
    /// the crate.
    pub(crate) fn schema(self) -> &'static str {
        match self {
            Body::AttachRequest => include_str!("../schema/v1/AttachRequest.schema.json"),
            Body::AttachAnswer => include_str!("../schema/v1/AttachAnswer.schema.json"),
            Body::SyncTokenRequest => include_str!("../schema/v1/SyncTokenRequest.schema.json"),
            Body::SyncTokenAnswer => include_str!("../schema/v1/SyncTokenAnswer.schema.json"),
            Body::ForgeTokenRequest => include_str!("../schema/v1/ForgeTokenRequest.schema.json"),
            Body::ForgeTokenAnswer => include_str!("../schema/v1/ForgeTokenAnswer.schema.json"),
            Body::FileUploadsRequest => include_str!("../schema/v1/FileUploadsRequest.schema.json"),
            Body::FileUploadsAnswer => include_str!("../schema/v1/FileUploadsAnswer.schema.json"),
            Body::Refusal => include_str!("../schema/v1/Refusal.schema.json"),
        }
    }
}

/// Checks `value` against the version 1 JSON Schema of `body`. The
/// version's shared definitions are registered locally, so nothing is
/// fetched (each-stores-schema-is-closed-json-schema-one-folder-per-version).
/// When the check fails, the error lists each failing location and the
/// keyword that failed there, and none of the value itself, since a body
/// may contain a code or a token.
pub(crate) fn check(body: Body, value: &Value) -> Result<(), String> {
    let fault = |what: &str, error: &dyn std::fmt::Display| {
        format!("{}'s schema of version 1 {what}: {error}", body.name())
    };
    let parse = |text: &str| -> Result<Value, String> {
        serde_json::from_str(text).map_err(|error| fault("does not read", &error))
    };
    let shared = parse(SHARED)?;
    let schema = parse(body.schema())?;
    let registry = jsonschema::Registry::new()
        .add("json-schema:///v1/shared.schema.json", shared)
        .and_then(|registry| registry.prepare())
        .map_err(|error| fault("does not resolve", &error))?;
    let validator = jsonschema::options()
        .with_registry(&registry)
        .with_base_uri(format!("json-schema:///v1/{}.schema.json", body.name()))
        .build(&schema)
        .map_err(|error| fault("does not build", &error.kind().keyword().to_string()))?;
    let mut places: Vec<String> = validator
        .iter_errors(value)
        .map(|error| {
            let at = error.instance_path().as_str();
            let at = if at.is_empty() { "its root" } else { at };
            format!("{at} fails `{}`", error.kind().keyword())
        })
        .collect();
    if places.is_empty() {
        return Ok(());
    }
    places.sort();
    places.dedup();
    Err(format!(
        "{} is not of its schema of version 1: {}",
        body.name(),
        places.join(", ")
    ))
}
