//! The opening of an account's ledger copy: the store `ledger` with the
//! account's id in place of a drive's, its LiveStore schema, the ledger as
//! the cloud speaks it, and the tool's build
//! (the-ledgers-copy-opens-as-the-store-ledger-of-its-account,
//! a-tool-opens-its-store-for-a-drive-through-weir-resident). A tool gives
//! the opening its `host.toml` where it has one, and opens it through
//! `weir_resident::store::open`.

use std::sync::{Arc, LazyLock};

use livestore_schema::{value_schema, Event, EventDef, MaterializeError, Schema, SchemaBuilder};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use weir_resident::check::{Fault, Fields, OwnCheck, Spoken};
use weir_resident::store::{Build, Folders, Opening};

use crate::events::{self, v1};
use crate::local::LOCAL;

/// Each event of the pinned set whose maker the cloud's definition of the
/// ledger names, by its generated name, with the field that names the
/// maker, a field within a field by both names with a dot between. The cloud
/// takes such an event only from the principal that the field names, so the
/// copy's commit refuses a host's event whose field names another, before it
/// waits on the copy. A head whose `writtenBy` is the cloud's names no host, so
/// no host's commit of it passes, and neither does a role that a membership
/// gives
/// (an-event-that-names-its-maker-is-pushed-by-its-maker,
/// weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store).
const MAKERS: &[(&str, &str)] = &[
    (<v1::HeadWritten as Event>::NAME, "writtenBy.host"),
    (<v1::DriveStarted as Event>::NAME, "member"),
    (<v1::FirstKeyRegistered as Event>::NAME, "member"),
    (<v1::LocalDomainJoined as Event>::NAME, "member"),
    (<v1::MemberKeyRegistered as Event>::NAME, "member"),
    (<v1::RoleGranted as Event>::NAME, "givenBy.member"),
    (<v1::MemberKeyRevoked as Event>::NAME, "by"),
    (<v1::RoleRemoved as Event>::NAME, "by"),
    (<v1::MachineKeyRegistered as Event>::NAME, "by"),
    (<v1::MachineKeyRevoked as Event>::NAME, "by"),
    (<v1::PlainKeyPolicyChanged as Event>::NAME, "by"),
    (<v1::DriveAccessGranted as Event>::NAME, "by"),
    (<v1::DriveAccessRemoved as Event>::NAME, "by"),
    (<v1::DriveRetired as Event>::NAME, "by"),
    (<v1::DriveRetirementAsked as Event>::NAME, "by"),
    (<v1::TeamMade as Event>::NAME, "by"),
    (<v1::TeamMemberAdded as Event>::NAME, "by"),
    (<v1::TeamMemberRemoved as Event>::NAME, "by"),
    (<v1::TeamRemoved as Event>::NAME, "by"),
    (<v1::TeamRenamed as Event>::NAME, "by"),
];

/// Each field of the pinned set that holds a public key, a passkey's
/// credential id, a signature or a signed call's nonce. weir's check takes
/// such a value though it looks like a secret's mixed run, and holds it to
/// every other form of secret
/// (weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store).
const IDENTIFIERS: &[(&str, &str)] = &[
    (<v1::DriveAccessGranted as Event>::NAME, "/signature"),
    (<v1::DriveAccessRemoved as Event>::NAME, "/signature"),
    (<v1::DriveRetired as Event>::NAME, "/signature"),
    (<v1::DriveStarted as Event>::NAME, "/signature"),
    (<v1::FirstKeyRegistered as Event>::NAME, "/credential"),
    (<v1::FirstKeyRegistered as Event>::NAME, "/key"),
    (
        <v1::FirstKeyRegistered as Event>::NAME,
        "/vouchedBy/signature",
    ),
    (<v1::HeadWritten as Event>::NAME, "/checkpoint"),
    (<v1::HeadWritten as Event>::NAME, "/root"),
    (<v1::HostKeyRegistered as Event>::NAME, "/key"),
    (<v1::HostKeyRegistered as Event>::NAME, "/signed/nonce"),
    (<v1::HostKeyRegistered as Event>::NAME, "/signed/signature"),
    (<v1::HostKeyRevoked as Event>::NAME, "/key"),
    (<v1::HostKeyRevoked as Event>::NAME, "/removedBy/signature"),
    (<v1::LocalDomainJoined as Event>::NAME, "/countersignature"),
    (<v1::LocalDomainJoined as Event>::NAME, "/signature"),
    (<v1::LocalDomainMade as Event>::NAME, "/key"),
    (<v1::LocalDomainMade as Event>::NAME, "/signature"),
    (<v1::LocalOwnerKeyRegistered as Event>::NAME, "/key"),
    (<v1::LocalOwnerKeyRegistered as Event>::NAME, "/possession"),
    (<v1::LocalOwnerKeyRegistered as Event>::NAME, "/signature"),
    (<v1::LocalOwnerKeyRevoked as Event>::NAME, "/key"),
    (<v1::LocalOwnerKeyRevoked as Event>::NAME, "/signature"),
    (<v1::MachineKeyRegistered as Event>::NAME, "/key"),
    (<v1::MachineKeyRegistered as Event>::NAME, "/signature"),
    (<v1::MachineKeyRevoked as Event>::NAME, "/key"),
    (<v1::MachineKeyRevoked as Event>::NAME, "/signature"),
    (<v1::MemberKeyRegistered as Event>::NAME, "/credential"),
    (<v1::MemberKeyRegistered as Event>::NAME, "/key"),
    (<v1::MemberKeyRegistered as Event>::NAME, "/possession"),
    (<v1::MemberKeyRegistered as Event>::NAME, "/signature"),
    (<v1::MemberKeyRevoked as Event>::NAME, "/key"),
    (<v1::MemberKeyRevoked as Event>::NAME, "/signature"),
    (<v1::PlainKeyPolicyChanged as Event>::NAME, "/signature"),
    (<v1::RoleGranted as Event>::NAME, "/givenBy/signature"),
    (<v1::RoleRemoved as Event>::NAME, "/signature"),
    (<v1::TeamMade as Event>::NAME, "/signature"),
    (<v1::TeamMemberAdded as Event>::NAME, "/signature"),
    (<v1::TeamMemberRemoved as Event>::NAME, "/signature"),
    (<v1::TeamRemoved as Event>::NAME, "/signature"),
    (<v1::TeamRenamed as Event>::NAME, "/signature"),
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

/// What a computer's own ledger, the store of [`LOCAL`], says of its events'
/// fields: what [`fields`] says, and a check that refuses a store's head whose
/// `writtenBy` is the cloud, since such a ledger has none. [`opening`] gives
/// it for that store, and a tool that opens the store with a schema of its own
/// gives it too.
pub fn local_fields() -> Fields {
    Fields {
        own: Some(Arc::new(NoCloud)),
        ..fields()
    }
}

/// The check of a computer's own ledger, which takes no head that names the
/// cloud as its writer.
struct NoCloud;

impl OwnCheck for NoCloud {
    fn check(&self, name: &str, args: &Value) -> Result<(), Fault> {
        if name != v1::HeadWritten::NAME {
            return Ok(());
        }
        match v1::HeadWriter::deserialize(&args["writtenBy"]) {
            Ok(v1::HeadWriter::Host(_)) => Ok(()),
            Ok(v1::HeadWriter::Cloud) => Err(Fault {
                field: "/writtenBy/is",
                why: "names the cloud, and a computer's own ledger has none",
            }),
            Err(_) => Err(Fault {
                field: "/writtenBy",
                why: "names no writer of a head",
            }),
        }
    }
}

/// The ledger as the cloud speaks it: each event name of the generated
/// Rust, the generated builder of the checker of an event, and each
/// event's maker as the cloud's definition of the ledger names it. A test
/// holds the names to each event of the pinned copy's `stores/ledger`, and
/// a test of its own holds that copy's one version to the mark stable in
/// its `marks.json`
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

/// `$builder` with each `$event` and a materializer that writes nothing and
/// reads none of the event's arguments. LiveStore reads the arguments as the
/// event's type before it calls a materializer, and shuts the store where they
/// are not of it. So each event is registered here with its own name and its
/// own schema, over arguments of any form.
macro_rules! each_writes_nothing {
    ($builder:expr, $($event:ident),+ $(,)?) => {{
        let builder: SchemaBuilder = $builder;
        $(
            let builder = {
                /// The event's arguments as the log holds them.
                #[derive(Serialize, Deserialize)]
                #[serde(transparent)]
                struct AsHeld(Value);

                impl Event for AsHeld {
                    const NAME: &'static str = <v1::$event as Event>::NAME;

                    fn def() -> &'static EventDef<Self> {
                        static DEF: LazyLock<EventDef<AsHeld>> =
                            LazyLock::new(as_held::<v1::$event, AsHeld>);
                        &DEF
                    }
                }

                builder.materialize::<AsHeld, _>(|_, _| Ok::<(), MaterializeError>(()))
            };
        )+
        builder
    }};
}

/// The definition of the event `E`, its name, its schema and so the schema's
/// hash that LiveStore keeps beside each event, over the arguments `A`.
fn as_held<E: Event, A: Serialize + DeserializeOwned>() -> EventDef<A> {
    let of = E::def();
    EventDef::__derive(
        E::NAME,
        of.client_only,
        of.schema.clone().unwrap_or_else(value_schema::any),
        None,
        &[],
    )
}

/// The copy's LiveStore schema, not yet built: each event of the ledger's
/// generated set, each with a materializer that writes
/// nothing, and no table of the ledger's. The teams are read from the
/// copy's log, which is the same in every tool's copy, and never from a
/// table of weir's own
/// (the-ledgers-copy-opens-as-the-store-ledger-of-its-account). An event
/// whose arguments its version does not take stays in the log and shuts no
/// copy (no-event-stops-a-stores-tables): the read of the copy judges it, and
/// names its entry. The
/// opening adds the table `build` with the tool's build's name, so the
/// copy's tables hold it and no other
/// (a-copy-names-its-build-by-the-default-of-an-empty-build-table).
pub fn schema() -> SchemaBuilder {
    each_writes_nothing!(
        Schema::builder(),
        DriveAccessGranted,
        DriveAccessRemoved,
        DriveRetired,
        DriveRetirementAsked,
        DriveStarted,
        FirstKeyRegistered,
        HeadWritten,
        HostKeyRegistered,
        HostKeyRevoked,
        LocalDomainJoined,
        LocalDomainMade,
        LocalOwnerKeyRegistered,
        LocalOwnerKeyRevoked,
        MachineKeyRegistered,
        MachineKeyRevoked,
        MemberKeyRegistered,
        MemberKeyRevoked,
        PlainKeyPolicyChanged,
        RoleGranted,
        RoleRemoved,
        TeamMade,
        TeamMemberAdded,
        TeamMemberRemoved,
        TeamRemoved,
        TeamRenamed,
    )
}

/// The opening of the ledger's copy of the account `account`, with the
/// tool's data folder and state folder `folders`: the store `ledger` with
/// the account's id in place of a drive's, so its id is `ledger_<account>`,
/// with [`schema`], [`spoken`], [`fields`], or [`local_fields`] for a
/// computer's own ledger, and the tool's build `build`, no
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
    opening.fields = if account == LOCAL {
        local_fields()
    } else {
        fields()
    };
    opening
}
