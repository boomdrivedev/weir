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
use weir_attach::{write_attachment, Attachment, Call, CallError, Failure, Origin, SyncToken};
use weir_bounded::Halt;
use weir_resident::check::Unfit;
use weir_resident::store::{open, CommitError, OpenStore};
use weir_resident::sync::{Attached, Backend, Tokens};
use weir_resident::tasks::Tasks;

use super::{at, build, folders, ledger_folder, ledger_schema, made, runtime, team, ACCOUNT};
use crate::events::{self, v3, Event};
use crate::{opening, schema, spoken};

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
fn the_versions_the_cloud_speaks() {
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
            ("v1.HeadWritten", "host"),
            ("v1.DriveStarted", "member"),
            ("v1.FirstKeyRegistered", "member"),
            ("v1.FirstRoleRegistered", "member"),
            ("v1.MemberKeyRegistered", "member"),
            ("v3.LocalDomainJoined", "member"),
            ("v4.FirstKeySigned", "member"),
            ("v4.MemberKeyRegistered", "member"),
            ("v1.MemberKeyRevoked", "by"),
            ("v1.RoleGranted", "by"),
            ("v1.RoleRemoved", "by"),
            ("v2.MachineKeyRegistered", "by"),
            ("v2.MachineKeyRevoked", "by"),
            ("v3.DriveAccessGranted", "by"),
            ("v3.DriveAccessRemoved", "by"),
            ("v3.DriveRetired", "by"),
            ("v3.DriveRetirementAsked", "by"),
            ("v3.TeamMade", "by"),
            ("v3.TeamMemberAdded", "by"),
            ("v3.TeamMemberRemoved", "by"),
            ("v3.TeamRemoved", "by"),
            ("v3.TeamRenamed", "by"),
            ("v4.MemberKeyRevoked", "by"),
            ("v4.PlainKeyPolicyChanged", "by"),
            ("v4.RoleGranted", "by"),
        ]
    );
    let schema = ledger_schema();
    for (event, field) in named {
        let file = schema
            .versions
            .iter()
            .flat_map(|version| {
                version
                    .events
                    .iter()
                    .map(move |file| (format!("v{}.{}", version.number, file.name), file))
            })
            .find(|(name, _)| name == event)
            .map(|(_, file)| file)
            .unwrap_or_else(|| panic!("the pinned copy holds no {event}"));
        let required = file.schema["required"]
            .as_array()
            .unwrap_or_else(|| panic!("{event} requires no field"));
        assert!(
            required.iter().any(|name| name == field),
            "{event} does not require {field}: {required:?}"
        );
    }
}

#[test]
fn a_host_writes_no_team_event() {
    let state = tempfile::tempdir().unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let path = host_toml(scratch.path());
    runtime().block_on(async {
        let tasks = Tasks::new();
        let mut attached = opening(&folders(state.path()), ACCOUNT, build());
        attached.attached = Some(Attached {
            host_toml: path,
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
        let made = Event::read(
            <v3::TeamMade as Defined>::NAME,
            made(&team(1), "release", &at("09:00")),
        )
        .expect("the event passes its check")
        .input()
        .expect("its input");
        let refusal = copy
            .commit(vec![made])
            .await
            .expect_err("the commit is refused");
        match &refusal {
            CommitError::Unfit { why, .. } => assert_eq!(
                why,
                &Unfit::Maker {
                    field: "by".to_string()
                }
            ),
            other => panic!("{other:?}"),
        }
        let words = refusal.to_string();
        assert!(words.contains("`by`"), "{words}");
        assert!(!words.contains(HOST), "{words}");
        assert_eq!(copy.events(events::NAMES).unwrap(), vec![]);
        copy.shut().await.unwrap();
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
/// ones, is taken by a copy that weir's opening opened, and the events with
/// no example are those that only a touch signs.
#[test]
fn a_published_example_of_each_event() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = Tasks::new();
        let copy = copy_of(state.path(), &tasks).await;
        let mut without = Vec::new();
        for name in events::NAMES {
            let (version, file) = name.split_once('.').expect("a version and a name");
            let path = ledger_folder().join(format!("{version}/{file}.schema.json"));
            let text = std::fs::read_to_string(&path).expect("the event's schema");
            let schema: serde_json::Value = serde_json::from_str(&text).expect("a JSON file");
            let Some(examples) = schema["examples"].as_array().filter(|all| !all.is_empty()) else {
                without.push(*name);
                continue;
            };
            for (at, example) in examples.iter().enumerate() {
                let input = Event::read(name, example.clone())
                    .and_then(|event| event.input())
                    .unwrap_or_else(|refused| panic!("{name}'s example {at}: {refused}"));
                copy.commit(vec![input])
                    .await
                    .unwrap_or_else(|refused| panic!("{name}'s example {at}: {refused}"));
            }
        }
        assert_eq!(
            without,
            [
                "v4.MemberKeyRegistered",
                "v4.MemberKeyRevoked",
                "v4.PlainKeyPolicyChanged"
            ]
        );
    });
}
