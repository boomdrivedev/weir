// Written by `weir schema gen` from versions 1, 2 and 3 of the schema of calls. Do not edit it by hand.
#![allow(dead_code, missing_docs, clippy::all, clippy::pedantic, clippy::nursery)]
pub mod v1;
pub mod v2;
pub mod v3;
/// The number of each version of the schema, in order.
pub const VERSIONS: &[u32] = &[1, 2, 3];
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
    "v2.AttachAnswer",
    "v2.AttachRequest",
    "v2.FileDownloadsAnswer",
    "v2.FileDownloadsRequest",
    "v2.FileUploadsAnswer",
    "v2.FileUploadsRequest",
    "v2.ForgeTokenAnswer",
    "v2.ForgeTokenRequest",
    "v2.Refusal",
    "v2.SyncTokenAnswer",
    "v2.SyncTokenRequest",
    "v3.AttachAnswer",
    "v3.AttachRequest",
    "v3.FileDownloadsAnswer",
    "v3.FileDownloadsRequest",
    "v3.FileUploadsAnswer",
    "v3.FileUploadsRequest",
    "v3.FollowReleasesAnswer",
    "v3.FollowReleasesRequest",
    "v3.ForgeTokenAnswer",
    "v3.ForgeTokenRequest",
    "v3.MachineKeyAnswer",
    "v3.MachineKeyRequest",
    "v3.Refusal",
    "v3.SyncTokenAnswer",
    "v3.SyncTokenRequest",
];
/// The text of each version's files.
const SCHEMA: &[::weir_instance::Version<'static>] = &[
    v1::SCHEMA,
    v2::SCHEMA,
    v3::SCHEMA,
];
/// Holds `args` to the file of `name`, `v<N>.<Name>`, as weir's one
/// check does: every limit and format of the file, with the
/// version's own shared definitions, fetching nothing.
pub fn check(
    name: &str,
    args: &::serde_json::Value,
) -> ::std::result::Result<(), ::weir_instance::Refused> {
    ::weir_instance::check(SCHEMA, name, args)
}
