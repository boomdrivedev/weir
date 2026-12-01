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
