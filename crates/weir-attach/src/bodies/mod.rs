// Written by `weir schema gen` from version 1 of the schema of calls. Do not edit it by hand.
#![allow(dead_code, missing_docs, clippy::all, clippy::pedantic, clippy::nursery)]
pub mod v1;
/// The number of each version of the schema, in order.
pub const VERSIONS: &[u32] = &[1];
/// The name `v<N>.<Name>` of each event or body, by version and
/// then by name.
pub const NAMES: &[&str] = &[
    "v1.AttachAnswer",
    "v1.AttachRequest",
    "v1.FileDownloadsAnswer",
    "v1.FileDownloadsRequest",
    "v1.FileUploadsAnswer",
    "v1.FileUploadsRequest",
    "v1.ForgeTokenAnswer",
    "v1.ForgeTokenRequest",
    "v1.Refusal",
    "v1.SyncTokenAnswer",
    "v1.SyncTokenRequest",
];
/// The text of each version's files.
const SCHEMA: &[::weir_instance::Version<'static>] = &[v1::SCHEMA];
/// Holds `args` to the file of `name`, `v<N>.<Name>`, as weir's one
/// check does: every limit and format of the file, with the
/// version's own shared definitions, fetching nothing.
pub fn check(
    name: &str,
    args: &::serde_json::Value,
) -> ::std::result::Result<(), ::weir_instance::Refused> {
    ::weir_instance::check(SCHEMA, name, args)
}
