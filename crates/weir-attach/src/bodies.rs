//! The calls' bodies: the Rust that weir's generator writes from the
//! crate's `schema` folder, a schema of calls (host-calls-schema).
//!
//! `weir schema gen crates/weir-attach/schema --calls --rust
//! crates/weir-attach/src/bodies` writes the folder `bodies`, and a test
//! holds it byte for byte to what the generator writes, so the crate's
//! format task leaves it as prettyplease laid it out.

#[rustfmt::skip]
#[path = "bodies/mod.rs"]
mod written;

pub(crate) use written::v1;

use serde_json::Value;

/// A body of version 1 of the calls, each a file of the crate's schema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Body {
    AttachRequest,
    AttachAnswer,
    SyncTokenRequest,
    SyncTokenAnswer,
    ForgeTokenRequest,
    ForgeTokenAnswer,
    Refusal,
}

/// The definitions version 1's bodies share, `shared.schema.json`.
const SHARED: &str = include_str!("../schema/v1/shared.schema.json");

impl Body {
    /// Each body of version 1.
    #[cfg(test)]
    pub(crate) const ALL: [Body; 7] = [
        Body::AttachRequest,
        Body::AttachAnswer,
        Body::SyncTokenRequest,
        Body::SyncTokenAnswer,
        Body::ForgeTokenRequest,
        Body::ForgeTokenAnswer,
        Body::Refusal,
    ];

    /// The body's name, its file's `<Name>`.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Body::AttachRequest => "AttachRequest",
            Body::AttachAnswer => "AttachAnswer",
            Body::SyncTokenRequest => "SyncTokenRequest",
            Body::SyncTokenAnswer => "SyncTokenAnswer",
            Body::ForgeTokenRequest => "ForgeTokenRequest",
            Body::ForgeTokenAnswer => "ForgeTokenAnswer",
            Body::Refusal => "Refusal",
        }
    }

    /// The body's file, `v1/<Name>.schema.json`, as the crate carries it.
    pub(crate) fn schema(self) -> &'static str {
        match self {
            Body::AttachRequest => include_str!("../schema/v1/AttachRequest.schema.json"),
            Body::AttachAnswer => include_str!("../schema/v1/AttachAnswer.schema.json"),
            Body::SyncTokenRequest => include_str!("../schema/v1/SyncTokenRequest.schema.json"),
            Body::SyncTokenAnswer => include_str!("../schema/v1/SyncTokenAnswer.schema.json"),
            Body::ForgeTokenRequest => include_str!("../schema/v1/ForgeTokenRequest.schema.json"),
            Body::ForgeTokenAnswer => include_str!("../schema/v1/ForgeTokenAnswer.schema.json"),
            Body::Refusal => include_str!("../schema/v1/Refusal.schema.json"),
        }
    }
}

/// Holds `value` to the JSON Schema of `body` in version 1, with the
/// version's shared definitions given as a resource, so nothing is fetched
/// (each-stores-schema-is-closed-json-schema-one-folder-per-version). A
/// value the schema refuses gives each place it fails and the keyword that
/// refused it, and no part of the value: a body may hold a code or a token.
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
