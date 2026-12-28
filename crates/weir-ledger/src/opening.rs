//! The opening of an account's ledger copy: the store `ledger` with the
//! account's id in place of a drive's, its LiveStore schema, the ledger as
//! the cloud speaks it, and the tool's build
//! (the-ledgers-copy-opens-as-the-store-ledger-of-its-account,
//! a-tool-opens-its-store-for-a-drive-through-weir-resident). A tool gives
//! the opening its `host.toml` where it has one, and opens it through
//! `weir_resident::store::open`.

use livestore_schema::{Event, MaterializeError, Schema, SchemaBuilder};
use weir_resident::check::{Fields, Spoken};
use weir_resident::store::{Build, Folders, Opening};

use crate::events::{self, v1, v2, v3, v4};

/// Each event of the pinned set whose maker the cloud's definition of the
/// ledger names, by its generated name, with the field that names the
/// maker. The cloud takes such an event only from the principal that the
/// field names, so the copy's commit refuses a host's event whose field
/// names another, before it waits on the copy
/// (an-event-that-names-its-maker-is-pushed-by-its-maker,
/// weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store).
const MAKERS: &[(&str, &str)] = &[
    (<v1::HeadWritten as Event>::NAME, "host"),
    (<v1::DriveStarted as Event>::NAME, "member"),
    (<v1::FirstKeyRegistered as Event>::NAME, "member"),
    (<v1::FirstRoleRegistered as Event>::NAME, "member"),
    (<v1::MemberKeyRegistered as Event>::NAME, "member"),
    (<v3::LocalDomainJoined as Event>::NAME, "member"),
    (<v4::FirstKeySigned as Event>::NAME, "member"),
    (<v4::MemberKeyRegistered as Event>::NAME, "member"),
    (<v1::MemberKeyRevoked as Event>::NAME, "by"),
    (<v1::RoleGranted as Event>::NAME, "by"),
    (<v1::RoleRemoved as Event>::NAME, "by"),
    (<v2::MachineKeyRegistered as Event>::NAME, "by"),
    (<v2::MachineKeyRevoked as Event>::NAME, "by"),
    (<v3::DriveAccessGranted as Event>::NAME, "by"),
    (<v3::DriveAccessRemoved as Event>::NAME, "by"),
    (<v3::DriveRetired as Event>::NAME, "by"),
    (<v3::DriveRetirementAsked as Event>::NAME, "by"),
    (<v3::TeamMade as Event>::NAME, "by"),
    (<v3::TeamMemberAdded as Event>::NAME, "by"),
    (<v3::TeamMemberRemoved as Event>::NAME, "by"),
    (<v3::TeamRemoved as Event>::NAME, "by"),
    (<v3::TeamRenamed as Event>::NAME, "by"),
    (<v4::MemberKeyRevoked as Event>::NAME, "by"),
    (<v4::PlainKeyPolicyChanged as Event>::NAME, "by"),
    (<v4::RoleGranted as Event>::NAME, "by"),
];

/// Each field of the pinned set that holds a public key, a passkey's
/// credential id, a signature or a signed call's nonce. weir's check takes
/// such a value though it looks like a secret's mixed run, and holds it to
/// every other form of secret
/// (weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store).
const IDENTIFIERS: &[(&str, &str)] = &[
    (<v1::DriveStarted as Event>::NAME, "/signature"),
    (<v1::FirstKeyRegistered as Event>::NAME, "/credential"),
    (<v1::FirstKeyRegistered as Event>::NAME, "/key"),
    (<v1::HeadWritten as Event>::NAME, "/checkpoint"),
    (<v1::HeadWritten as Event>::NAME, "/root"),
    (<v1::HostKeyRegistered as Event>::NAME, "/key"),
    (<v1::HostKeyRevoked as Event>::NAME, "/key"),
    (<v1::HostKeyRevoked as Event>::NAME, "/signature"),
    (<v1::HourlyHeadWritten as Event>::NAME, "/checkpoint"),
    (<v1::HourlyHeadWritten as Event>::NAME, "/root"),
    (<v1::MemberKeyRegistered as Event>::NAME, "/credential"),
    (<v1::MemberKeyRegistered as Event>::NAME, "/key"),
    (<v1::MemberKeyRegistered as Event>::NAME, "/possession"),
    (<v1::MemberKeyRegistered as Event>::NAME, "/signature"),
    (<v1::MemberKeyRevoked as Event>::NAME, "/key"),
    (<v1::MemberKeyRevoked as Event>::NAME, "/signature"),
    (<v1::RoleGranted as Event>::NAME, "/signature"),
    (<v1::RoleRemoved as Event>::NAME, "/signature"),
    (<v2::LocalDomainMade as Event>::NAME, "/key"),
    (<v2::LocalDomainMade as Event>::NAME, "/signature"),
    (<v2::LocalOwnerKeyRegistered as Event>::NAME, "/key"),
    (<v2::LocalOwnerKeyRegistered as Event>::NAME, "/possession"),
    (<v2::LocalOwnerKeyRegistered as Event>::NAME, "/signature"),
    (<v2::LocalOwnerKeyRevoked as Event>::NAME, "/key"),
    (<v2::LocalOwnerKeyRevoked as Event>::NAME, "/signature"),
    (<v2::MachineKeyRegistered as Event>::NAME, "/key"),
    (<v2::MachineKeyRegistered as Event>::NAME, "/signature"),
    (<v2::MachineKeyRevoked as Event>::NAME, "/key"),
    (<v2::MachineKeyRevoked as Event>::NAME, "/signature"),
    (<v3::DriveAccessGranted as Event>::NAME, "/signature"),
    (<v3::DriveAccessRemoved as Event>::NAME, "/signature"),
    (<v3::DriveRetired as Event>::NAME, "/signature"),
    (<v3::HostKeyRegistered as Event>::NAME, "/key"),
    (<v3::HostKeyRegistered as Event>::NAME, "/signed/nonce"),
    (<v3::HostKeyRegistered as Event>::NAME, "/signed/signature"),
    (<v3::LocalDomainJoined as Event>::NAME, "/countersignature"),
    (<v3::LocalDomainJoined as Event>::NAME, "/signature"),
    (<v3::TeamMade as Event>::NAME, "/signature"),
    (<v3::TeamMemberAdded as Event>::NAME, "/signature"),
    (<v3::TeamMemberRemoved as Event>::NAME, "/signature"),
    (<v3::TeamRemoved as Event>::NAME, "/signature"),
    (<v3::TeamRenamed as Event>::NAME, "/signature"),
    (<v4::FirstKeySigned as Event>::NAME, "/credential"),
    (<v4::FirstKeySigned as Event>::NAME, "/key"),
    (<v4::FirstKeySigned as Event>::NAME, "/signature"),
    (<v4::LocalDomainMade as Event>::NAME, "/key"),
    (<v4::LocalDomainMade as Event>::NAME, "/signature"),
    (<v4::LocalOwnerKeyRegistered as Event>::NAME, "/key"),
    (<v4::LocalOwnerKeyRegistered as Event>::NAME, "/possession"),
    (<v4::LocalOwnerKeyRegistered as Event>::NAME, "/signature"),
    (<v4::LocalOwnerKeyRevoked as Event>::NAME, "/key"),
    (<v4::LocalOwnerKeyRevoked as Event>::NAME, "/signature"),
    (<v4::MemberKeyRegistered as Event>::NAME, "/credential"),
    (<v4::MemberKeyRegistered as Event>::NAME, "/key"),
    (<v4::MemberKeyRegistered as Event>::NAME, "/possession"),
    (<v4::MemberKeyRegistered as Event>::NAME, "/signature"),
    (<v4::MemberKeyRevoked as Event>::NAME, "/key"),
    (<v4::MemberKeyRevoked as Event>::NAME, "/signature"),
    (<v4::PlainKeyPolicyChanged as Event>::NAME, "/signature"),
    (<v4::RoleGranted as Event>::NAME, "/signature"),
];

/// What the ledger says of its events' fields: [`IDENTIFIERS`], and no field
/// that may hold a path. [`opening`] gives it, and a tool that opens the copy
/// with a schema of its own gives it too.
pub fn fields() -> Fields {
    Fields {
        identifiers: IDENTIFIERS,
        ..Fields::default()
    }
}

/// The ledger as the cloud speaks it: each event name of the generated
/// Rust, the generated builder of the checker of an event, and each
/// event's maker as the cloud's definition of the ledger names it. A test
/// holds the names to each event of the pinned copy's `stores/ledger`, and
/// a test of its own holds each version of that copy to the mark stable in
/// its `marks.json`. The ledger is a signed history, so the copy speaks
/// every version that the pinned copy holds, and the reader reads every
/// event that its entries hold
/// (each-tool-offers-only-schema-versions-the-cloud-speaks,
/// until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format,
/// timbers-ledger-is-one-object-for-each-account,
/// an-event-that-names-its-maker-is-pushed-by-its-maker,
/// weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store).
pub fn spoken() -> Spoken {
    Spoken {
        names: events::NAMES,
        checker: events::checker,
        makers: MAKERS,
    }
}

/// The copy's LiveStore schema, not yet built: each event of the ledger's
/// generated set, every version, each with a materializer that writes
/// nothing, and no table of the ledger's. The teams are read from the
/// copy's log, which is the same in every tool's copy, and never from a
/// table of weir's own
/// (the-ledgers-copy-opens-as-the-store-ledger-of-its-account). The
/// opening adds the table `build` with the tool's build's name, so the
/// copy's tables hold it and no other
/// (a-copy-names-its-build-by-the-default-of-an-empty-build-table).
pub fn schema() -> SchemaBuilder {
    let builder = Schema::builder();
    let builder = nothing::<v1::DriveStarted>(builder);
    let builder = nothing::<v1::FirstKeyRegistered>(builder);
    let builder = nothing::<v1::FirstRoleRegistered>(builder);
    let builder = nothing::<v1::HeadWritten>(builder);
    let builder = nothing::<v1::HostKeyRegistered>(builder);
    let builder = nothing::<v1::HostKeyRevoked>(builder);
    let builder = nothing::<v1::HourlyHeadWritten>(builder);
    let builder = nothing::<v1::MemberKeyRegistered>(builder);
    let builder = nothing::<v1::MemberKeyRevoked>(builder);
    let builder = nothing::<v1::RoleGranted>(builder);
    let builder = nothing::<v1::RoleRemoved>(builder);
    let builder = nothing::<v2::LocalDomainMade>(builder);
    let builder = nothing::<v2::LocalOwnerKeyRegistered>(builder);
    let builder = nothing::<v2::LocalOwnerKeyRevoked>(builder);
    let builder = nothing::<v2::MachineKeyRegistered>(builder);
    let builder = nothing::<v2::MachineKeyRevoked>(builder);
    let builder = nothing::<v3::DriveAccessGranted>(builder);
    let builder = nothing::<v3::DriveAccessRemoved>(builder);
    let builder = nothing::<v3::DriveRetired>(builder);
    let builder = nothing::<v3::DriveRetirementAsked>(builder);
    let builder = nothing::<v3::HostKeyRegistered>(builder);
    let builder = nothing::<v3::LocalDomainJoined>(builder);
    let builder = nothing::<v3::TeamMade>(builder);
    let builder = nothing::<v3::TeamMemberAdded>(builder);
    let builder = nothing::<v3::TeamMemberRemoved>(builder);
    let builder = nothing::<v3::TeamRemoved>(builder);
    let builder = nothing::<v3::TeamRenamed>(builder);
    let builder = nothing::<v4::FirstKeySigned>(builder);
    let builder = nothing::<v4::LocalDomainMade>(builder);
    let builder = nothing::<v4::LocalOwnerKeyRegistered>(builder);
    let builder = nothing::<v4::LocalOwnerKeyRevoked>(builder);
    let builder = nothing::<v4::MemberKeyRegistered>(builder);
    let builder = nothing::<v4::MemberKeyRevoked>(builder);
    let builder = nothing::<v4::PlainKeyPolicyChanged>(builder);
    nothing::<v4::RoleGranted>(builder)
}

/// `builder` with the event `E` and a materializer that writes nothing.
fn nothing<E: Event>(builder: SchemaBuilder) -> SchemaBuilder {
    builder.materialize::<E, _>(|_, _| Ok::<(), MaterializeError>(()))
}

/// The opening of the ledger's copy of the account `account`, with the
/// tool's data folder and state folder `folders`: the store `ledger` with
/// the account's id in place of a drive's, so its id is `ledger_<account>`,
/// with [`schema`], [`spoken`], [`fields`] and the tool's build `build`, no
/// `host.toml` and no sync of the tool's own. A tool gives it `attached`
/// where it has a `host.toml`, and the copy syncs while the file names the
/// account
/// (the-ledgers-copy-opens-as-the-store-ledger-of-its-account,
/// each-tool-offers-only-schema-versions-the-cloud-speaks). The copy's
/// tables hold the table `build`, with no row and the build's name as its
/// column's default, and no table of the ledger's
/// (a-copy-names-its-build-by-the-default-of-an-empty-build-table).
pub fn opening(folders: &Folders, account: &str, build: Build) -> Opening {
    let mut opening = Opening::ledger(folders, account, schema(), spoken(), build);
    opening.fields = fields();
    opening
}
