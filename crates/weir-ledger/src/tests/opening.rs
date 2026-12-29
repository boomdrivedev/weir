//! weir gives the opening of an account's ledger copy: the store `ledger`
//! with the account's id in place of a drive's, the ledger's schema with
//! each of its events and no table of its own, the ledger as the cloud
//! speaks it, and the tool's build (ledger-teams, "weir gives the opening
//! of an account's ledger copy").

use std::collections::BTreeSet;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;

use livestore_schema::Event as Defined;
use serde_json::{json, Value};
use weir_attach::{write_attachment, Attachment, Call, CallError, Failure, Origin, SyncToken};
use weir_bounded::Halt;
use weir_resident::check::Unfit;
use weir_resident::store::{open, CommitError, OpenStore};
use weir_resident::sync::{Attached, Backend, Tokens};
use weir_resident::tasks::Tasks;

use super::keys::fault_at;
use super::log::Log;
use super::{
    at, build, examples_of, folders, ledger_schema, made, runtime, schema_of, team, ACCOUNT,
};
use crate::events::{self, v1, Event};
use crate::{opening, schema, spoken, Fault};

/// The host that the tests' `host.toml` attaches to [`ACCOUNT`].
const HOST: &str = "hst-21fe31dfa154a261626bf854046fd227";

/// The path of a `host.toml` in `scratch` that attaches [`HOST`] to
/// [`ACCOUNT`] at `https://cloud.example`, with no drive.
fn host_toml(scratch: &Path) -> PathBuf {
    let path = scratch.join("host.toml");
    let attachment = Attachment {
        host_id: HOST.into(),
        account_id: ACCOUNT.into(),
        cloud_origin: Origin::of_address("https://cloud.example").unwrap(),
        drives: Vec::new(),
        tools: Default::default(),
    };
    write_attachment(&path, &attachment).unwrap();
    path
}

/// A source of sync tokens that refuses each ask, as the cloud refuses a
/// revoked host's key, so a copy that syncs as the host reaches no
/// network.
struct Refusing;

impl Tokens for Refusing {
    fn token<'a>(
        &'a self,
        _: &'a str,
        _: Option<SyncToken>,
        _: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<SyncToken, CallError>> + Send + 'a>> {
        Box::pin(std::future::ready(Err(CallError::Failed {
            call: Call::SyncToken,
            origin: "https://cloud.example".into(),
            failure: Failure::Refused {
                status: 401,
                refused: "key".into(),
                words: "The host's key is revoked.".into(),
            },
            tries: 1,
        })))
    }
}

/// Opens the copy of [`ACCOUNT`] through weir's opening in the folders of
/// `root`, with no `host.toml`, on `tasks`.
async fn copy_of(root: &Path, tasks: &Tasks) -> OpenStore {
    open(
        opening(&folders(root), ACCOUNT, build()),
        tasks.tracker(),
        tasks.token().clone(),
    )
    .await
    .expect("the copy opens")
}

#[test]
fn the_copy_of_an_account() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = Tasks::new();
        let copy = copy_of(state.path(), &tasks).await;
        assert_eq!(copy.id(), "ledger_acct-1");
        assert_eq!(copy.backend(), &Backend::None);
        let schema = schema().build();
        let named: Vec<&str> = schema.events().iter().map(|e| e.name.as_str()).collect();
        assert_eq!(named, events::NAMES);
        assert!(schema.tables().is_empty(), "{:?}", schema.tables());
        copy.shut().await.unwrap();
    });
}

#[test]
fn the_events_the_cloud_speaks() {
    let pinned: BTreeSet<String> = ledger_schema()
        .versions
        .iter()
        .flat_map(|version| {
            version
                .events
                .iter()
                .map(|event| format!("v{}.{}", version.number, event.name))
        })
        .collect();
    let names = spoken().names;
    assert!(!names.is_empty());
    assert_eq!(names.len(), pinned.len(), "{names:?}");
    let spoken: BTreeSet<String> = names.iter().map(ToString::to_string).collect();
    assert_eq!(spoken, pinned);
}

#[test]
fn the_makers_the_cloud_names() {
    let named: Vec<(&str, &str)> = spoken().makers.to_vec();
    assert_eq!(
        named,
        [
            ("v1.HeadWritten", "writtenBy.host"),
            ("v1.DriveStarted", "member"),
            ("v1.FirstKeyRegistered", "member"),
            ("v1.LocalDomainJoined", "member"),
            ("v1.MemberKeyRegistered", "member"),
            ("v1.RoleGranted", "givenBy.member"),
            ("v1.MemberKeyRevoked", "by"),
            ("v1.RoleRemoved", "by"),
            ("v1.MachineKeyRegistered", "by"),
            ("v1.MachineKeyRevoked", "by"),
            ("v1.PlainKeyPolicyChanged", "by"),
            ("v1.DriveAccessGranted", "by"),
            ("v1.DriveAccessRemoved", "by"),
            ("v1.DriveRetired", "by"),
            ("v1.DriveRetirementAsked", "by"),
            ("v1.TeamMade", "by"),
            ("v1.TeamMemberAdded", "by"),
            ("v1.TeamMemberRemoved", "by"),
            ("v1.TeamRemoved", "by"),
            ("v1.TeamRenamed", "by"),
        ]
    );
    for (event, field) in named {
        let schema = schema_of(event);
        let (outer, inner) = field.split_once('.').unwrap_or((field, ""));
        let requires = |of: &Value, name: &str| {
            let required = of["required"].as_array().expect("a required list");
            required.iter().any(|required| required == name)
        };
        assert!(requires(&schema, outer), "{event} does not require {outer}");
        if inner.is_empty() {
            continue;
        }
        // The field is one kind's alone: an event of the other kind names no
        // maker.
        let shared: Value =
            serde_json::from_str(events::v1::SCHEMA.shared.expect("shared")).expect("a JSON file");
        let name = schema["properties"][outer]["$ref"]
            .as_str()
            .and_then(|of| of.rsplit('/').next())
            .expect("a shared definition");
        let kinds = shared["$defs"][name]["oneOf"].as_array().expect("a union");
        let naming = kinds.iter().filter(|kind| requires(kind, inner)).count();
        assert_eq!((kinds.len(), naming), (2, 1), "{event}'s {field}");
    }
}

/// Why the copy of [`ACCOUNT`], attached as [`HOST`], refuses the commit of
/// the event `name` with `args`, and its words.
async fn refused_of_the_host(name: &str, args: Value) -> (Unfit, String) {
    let state = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let tasks = Tasks::new();
    let mut attached = opening(&folders(state.path()), ACCOUNT, build());
    attached.attached = Some(Attached {
        host_toml: host_toml(scratch.path()),
        tokens: Arc::new(Refusing),
    });
    let copy = open(attached, tasks.tracker(), tasks.token().clone())
        .await
        .expect("the copy opens");
    assert!(
        matches!(copy.backend(), Backend::Cloud { host, .. } if host == HOST),
        "{:?}",
        copy.backend()
    );
    let input = Event::read(name, args)
        .and_then(|event| event.input())
        .expect("the event passes its check");
    let refusal = copy
        .commit(vec![input])
        .await
        .expect_err("the commit is refused");
    let words = refusal.to_string();
    assert_eq!(copy.events(events::NAMES).unwrap(), vec![]);
    copy.shut().await.unwrap();
    match refusal {
        CommitError::Unfit { why, .. } => (why, words),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_host_writes_no_team_event() {
    runtime().block_on(async {
        let made = made(&team(1), "release", &at("09:00"));
        let (why, words) = refused_of_the_host(<v1::TeamMade as Defined>::NAME, made).await;
        let field = "by".to_string();
        assert_eq!(why, Unfit::Maker { field });
        assert!(words.contains("`by`"), "{words}");
        assert!(!words.contains(HOST), "{words}");
    });
}

/// A head that names the cloud or another host as its writer, and a role that
/// a membership gives, each committed as a host's own.
#[test]
fn a_host_writes_as_no_other() {
    let head = |written_by: Value| {
        let mut head = examples_of("v1.HeadWritten").remove(0);
        head["writtenBy"] = written_by;
        head
    };
    let other = format!("hst-{}", "0".repeat(32));
    let role = json!({
        "member": super::member(1),
        "role": "owner",
        "givenBy": {"is": "membership", "signedIn": at("08:55")},
        "at": at("09:00"),
    });
    runtime().block_on(async {
        for (name, args, field) in [
            (
                "v1.HeadWritten",
                head(json!({"is": "cloud"})),
                "writtenBy.host",
            ),
            (
                "v1.HeadWritten",
                head(json!({"is": "host", "host": other})),
                "writtenBy.host",
            ),
            ("v1.RoleGranted", role, "givenBy.member"),
        ] {
            let (why, words) = refused_of_the_host(name, args).await;
            assert_eq!(
                why,
                Unfit::Maker {
                    field: field.to_string()
                }
            );
            assert!(words.contains(&format!("`{field}`")), "{words}");
        }
    });
}

/// The copy goes on past an event that its version does not take, and the
/// read judges it.
#[test]
fn an_event_that_its_version_does_not_take() {
    runtime().block_on(async {
        let mut log = Log::new();
        let mut args = made(&team(1), "release", &at("09:00"));
        args.as_object_mut().unwrap().remove("name");
        assert_eq!(log.push("v1.TeamMade", args), 1);
        assert_eq!(log.nothing(), 2);
        let scene = log.taken().await;
        scene.tables_hold(2).await;
        let (why, _) = fault_at(
            &scene.read().expect_err("the read is refused"),
            1,
            "v1.TeamMade",
        );
        assert!(matches!(why, Fault::Refused(_)), "{why:?}");
        scene.end().await;
    });
}

#[test]
fn the_copy_names_the_tools_build() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = Tasks::new();
        let copy = copy_of(state.path(), &tasks).await;
        let live = copy.tables().unwrap();
        let rows = live.rows(r#"select * from "build""#, &[]).unwrap();
        assert!(rows.is_empty(), "{rows:?}");
        let columns = live
            .rows(
                "select dflt_value from pragma_table_info('build') where name = 'name'",
                &[],
            )
            .unwrap();
        assert_eq!(columns.len(), 1, "{columns:?}");
        assert_eq!(columns[0]["dflt_value"], "'revision a1, built by b1'");
        let tables: Vec<String> = live
            .rows(
                "select name from sqlite_master where type = 'table' order by name",
                &[],
            )
            .unwrap()
            .iter()
            .map(|row| row["name"].as_str().expect("a name").to_string())
            .filter(|name| !name.starts_with("__livestore"))
            .collect();
        assert_eq!(tables, ["build"]);
        drop(live);
        copy.shut().await.unwrap();
    });
}

/// Each example of the pinned definition, whose keys and signatures are real
/// ones, is taken by a copy that weir's opening opened, and the event with
/// no example is one that only a touch signs.
#[test]
fn a_published_example_of_each_event() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = Tasks::new();
        let copy = copy_of(state.path(), &tasks).await;
        let mut without = Vec::new();
        for name in events::NAMES {
            let examples = examples_of(name);
            if examples.is_empty() {
                without.push(*name);
                continue;
            }
            for (at, example) in examples.iter().enumerate() {
                let input = Event::read(name, example.clone())
                    .and_then(|event| event.input())
                    .unwrap_or_else(|refused| panic!("{name}'s example {at}: {refused}"));
                copy.commit(vec![input])
                    .await
                    .unwrap_or_else(|refused| panic!("{name}'s example {at}: {refused}"));
            }
        }
        assert_eq!(without, ["v1.PlainKeyPolicyChanged"]);
    });
}
