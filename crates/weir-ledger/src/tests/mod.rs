//! The crate's tests of its logic, as units: the folds over entries built
//! in the test, and the copy opened in the scratch folders of a `tempfile`
//! folder, synced with the kit's fake cloud on 127.0.0.1, which writes each
//! test's events of its own and gives the head that the copy takes, or with
//! no `host.toml`, or with one whose source of sync tokens refuses each
//! ask, reaching no other network
//! (logic-is-tested-as-units-and-few-tests-run-the-binary,
//! weir-residents-kit-makes-a-unit-test-the-easy-test). Each test runs on
//! the real clock, as weir-resident's tests of a take do: a paused clock
//! jumps past each try's limit while a socket's answer is on its way.

use std::convert::Infallible;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{json, Value};
use ssh_key::PublicKey;
use tempfile::TempDir;
use weir_attach::{CallLabels, HeadWords};
use weir_resident::health::SyncHealth;
use weir_resident::kit::cloud::DOMAIN;
use weir_resident::kit::Cloud;
use weir_resident::ledger_head::{HeadError, HeadTake};
use weir_resident::store::{open, Build, Folders, OpenStore};
use weir_resident::tasks::Tasks;
use weir_schema::{check_schema, read_schema, Form, Schema};

use crate::{Act, Answer, Counted, Ledger, Principal, StoreHead, Unread, Words};

mod access;
mod events;
mod examples;
mod first_key;
mod forms;
mod heads;
mod keys;
mod local;
mod local_entries;
mod local_heads;
mod log;
mod names;
mod opening;
mod plain_keys;
mod plain_words;
mod read;
mod role_end;
mod roles;
mod stop;
mod teams;

/// How long a test waits for a step of its order, and the bound of each
/// take of a head.
pub(crate) const STEP: Duration = Duration::from_secs(10);

/// The tests' words: the heads of the domain `example.dev`, whose key's
/// address names the word `example`, and the calls' first word `example`
/// (weirs-test-code-names-no-tool-either).
pub(crate) fn words() -> Words {
    Words::new(
        HeadWords::new(DOMAIN, "example").unwrap(),
        CallLabels::new("example", "ExampleHost").unwrap(),
    )
}

/// The answer of a store whose own tree each head is of.
fn own_tree(_: &StoreHead) -> Result<bool, Infallible> {
    Ok(true)
}

/// The head that holds `act`, where each head is of its store's own tree.
pub(crate) fn held_by(ledger: &Ledger, act: &Act) -> Answer<Option<StoreHead>> {
    let Ok(answer) = ledger.holding(act, own_tree);
    answer
}

/// Whether `key` stood for `principal` for `act`, where each head is of its
/// store's own tree.
pub(crate) fn stood(
    ledger: &Ledger,
    key: &PublicKey,
    principal: &Principal,
    act: &Act,
) -> Answer<Counted> {
    let Ok(answer) = ledger.counts(key, principal, act, own_tree);
    answer
}

/// A test's scene: the kit's fake cloud, and the ledger copy of
/// [`ACCOUNT`] opened through weir's opening in a scratch folder of its
/// own, attached to the fake cloud.
pub(crate) struct Scene {
    root: TempDir,
    pub(crate) cloud: Cloud,
    tasks: Tasks,
    pub(crate) copy: OpenStore,
}

impl Scene {
    /// The scene of a new fake cloud, whose copy is opened through weir's
    /// opening.
    pub(crate) async fn new() -> Scene {
        Scene::with(|folders, account| crate::opening(folders, account, build())).await
    }

    /// The scene of a new fake cloud, whose copy is the opening that
    /// `opened` gives for its folders and the account, attached to the fake
    /// cloud.
    pub(crate) async fn with(
        opened: impl FnOnce(&Folders, &str) -> weir_resident::store::Opening,
    ) -> Scene {
        let root = tempfile::tempdir().unwrap();
        let cloud = Cloud::serve().await;
        let tasks = Tasks::new();
        let mut opening = opened(&folders(root.path()), ACCOUNT);
        opening.attached = Some(cloud.attached(root.path(), ACCOUNT));
        let copy = open(opening, tasks.tracker(), tasks.token().clone())
            .await
            .expect("the copy opens");
        Scene {
            root,
            cloud,
            tasks,
            copy,
        }
    }

    /// Writes each of `events`, each `(name, args)`, as the fake cloud's
    /// own, in order.
    pub(crate) fn write(&self, events: Vec<(&str, Value)>) {
        for (name, args) in events {
            self.cloud.write(name, args);
        }
    }

    /// Takes the copy's head, once the copy holds the fake cloud's events,
    /// and gives its size.
    pub(crate) async fn take(&self) -> u64 {
        match self.copy.take_ledger_head(words().head(), STEP).await {
            Ok(HeadTake::Taken { head, .. }) => head.size(),
            other => panic!("no head was taken: {other:?}"),
        }
    }

    /// Returns once the copy holds `count` of the fake cloud's events.
    pub(crate) async fn holds(&self, count: i64) {
        let upstream = || {
            self.copy
                .log()
                .map_or(0, |log| log.sync_state().borrow().upstream_head.global)
        };
        tokio::time::timeout(STEP, async {
            while upstream() < count {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap_or_else(|_| panic!("the copy did not hold {count} events within {STEP:?}"));
    }

    /// Returns once the tables that a tool reads of the copy hold `count` of
    /// the fake cloud's events. LiveStore's session writes those tables
    /// after its leader holds the events, and a take of a head waits for
    /// the leader alone.
    pub(crate) async fn tables_hold(&self, count: i64) {
        let copy = || match self.copy.health() {
            SyncHealth::Cloud(sync) => sync.heads.copy,
            SyncHealth::NoBackend => panic!("the copy has no backend"),
        };
        tokio::time::timeout(STEP, async {
            while copy() < count {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap_or_else(|_| {
            panic!("the copy's tables did not hold {count} events within {STEP:?}")
        });
    }

    /// The read of the copy.
    pub(crate) fn read(&self) -> Result<Ledger, Unread> {
        Ledger::read(&self.copy, &words())
    }

    /// The read of the copy, which reads.
    pub(crate) fn ledger(&self) -> Ledger {
        self.read().expect("the copy reads")
    }

    /// The copy's folder.
    pub(crate) fn folder(&self) -> &Path {
        self.copy.folder()
    }

    /// Shuts the copy, and ends the scene.
    pub(crate) async fn end(self) {
        self.copy.shut().await.unwrap();
        self.tasks.tracker().close();
        drop(self.root);
    }
}

/// The scene whose fake cloud wrote `events`, each `(name, args)`, and
/// whose copy took the head over them all.
pub(crate) async fn taken_over(events: Vec<(&str, Value)>) -> Scene {
    let scene = Scene::new().await;
    let count = events.len() as u64;
    scene.write(events);
    assert_eq!(scene.take().await, count);
    scene
}

/// The refusal of weir-resident's that `unread` holds.
pub(crate) fn head_error(unread: Unread) -> HeadError {
    match unread {
        Unread::Head(error) => error,
        other => panic!("the read was not refused by its head: {other:?}"),
    }
}

/// The variable that names the folder of the published schemas at the
/// commit weir pins.
const PUBLISHED: &str = "WEIR_PUBLISHED_SCHEMAS";

/// The folder of the ledger's schema, `stores/ledger` of the published
/// schemas that `published` names, or why there is none, naming the
/// variable.
fn ledger_in(published: Option<OsString>) -> Result<PathBuf, String> {
    const SETS: &str =
        "weir's shell sets it to the folder of the published schemas at the commit weir pins";
    let Some(published) = published.filter(|published| !published.is_empty()) else {
        return Err(format!("{PUBLISHED} is not set: {SETS}"));
    };
    let folder = PathBuf::from(&published).join("stores/ledger");
    if folder.is_dir() {
        Ok(folder)
    } else {
        Err(format!(
            "{PUBLISHED} names {}, which holds no stores/ledger: {SETS}",
            PathBuf::from(published).display()
        ))
    }
}

/// The folder of the ledger's schema in the pinned published copy. Outside
/// weir's shell, it panics naming `WEIR_PUBLISHED_SCHEMAS`.
pub(crate) fn ledger_folder() -> PathBuf {
    ledger_in(std::env::var_os(PUBLISHED)).unwrap_or_else(|why| panic!("{why}"))
}

/// The ledger's schema in the pinned published copy, read and checked by
/// weir's generator.
pub(crate) fn ledger_schema() -> Schema {
    let tree = read_schema(&ledger_folder()).unwrap();
    match check_schema(&tree, Form::Store) {
        Ok(schema) => schema,
        Err(refusals) => panic!("the ledger's schema is refused: {refusals:#?}"),
    }
}

/// The schema of the event `name`, `v1.<Name>`, as the committed Rust holds
/// its text.
pub(crate) fn schema_of(name: &str) -> Value {
    let (_, file) = name.split_once('.').expect("a version and a name");
    let (_, text) = crate::events::v1::SCHEMA
        .files
        .iter()
        .find(|(of, _)| *of == file)
        .unwrap_or_else(|| panic!("the committed Rust holds no {name}"));
    serde_json::from_str(text).expect("a JSON file")
}

/// Each example of the event `name`, as the committed Rust holds its schema.
pub(crate) fn examples_of(name: &str) -> Vec<Value> {
    schema_of(name)["examples"]
        .as_array()
        .cloned()
        .unwrap_or_default()
}

/// The tests' account.
pub(crate) const ACCOUNT: &str = "acct-1";

/// The tests' build, the revision `a1` built by `b1`.
pub(crate) fn build() -> Build {
    Build::new("a1", "b1")
}

/// The member who signs each team event of the tests.
pub(crate) const SIGNER: &str = "mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b";

/// An armored `sshsig` that each team event's check takes: the one of the
/// schema's example of `v1.TeamMade`.
pub(crate) const SIGNATURE: &str = "-----BEGIN SSH SIGNATURE-----\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgemlooD\nkS8DlzhCrFmjEMMeFq2dgiSuoqZz9wQcy/XnYAAAAEc3NoOgAAAAx0aW1iZXItZ3JhbnQA\nAAAAAAAABnNoYTUxMgAAAGcAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAABAlz\n+7igNRIJU8QMFMQLpNF9L4YALw/aHmthuuXVtnXw0XUC6kru7Tyi+FheV1wATHPtzpwZef\nGBKDWwZsCA20BgEAAAAB\n-----END SSH SIGNATURE-----\n";

/// The team `n` of the tests, `team-` and a UUID in lower case.
pub(crate) fn team(n: u32) -> String {
    format!("team-00000000-0000-4000-8000-{n:012x}")
}

/// The member `n` of the tests, whom a test names `m<n>`: `mbr-` and a
/// UUID in lower case.
pub(crate) fn member(n: u32) -> String {
    format!("mbr-00000000-0000-4000-9000-{n:012x}")
}

/// A digest of a team's previous event, of the form its check takes.
pub(crate) const PREVIOUS: &str =
    "sha256:0000000000000000000000000000000000000000000000000000000000000000";

/// The time `hh:mm` on the tests' day, in RFC 3339.
pub(crate) fn at(hhmm: &str) -> String {
    format!("2026-12-14T{hhmm}:00Z")
}

/// The arguments of a `v1.TeamMade` of the team `team` named `name` at
/// `at`.
pub(crate) fn made(team: &str, name: &str, at: &str) -> Value {
    json!({
        "team": team,
        "name": name,
        "description": "",
        "by": SIGNER,
        "signature": SIGNATURE,
        "at": at,
    })
}

/// The data folder `<root>/data` and the state folder `<root>/state` of
/// the scratch folder `root`, neither of them made.
pub(crate) fn folders(root: &Path) -> Folders {
    Folders {
        data: root.join("data"),
        state: root.join("state"),
    }
}

/// A runtime of the test's own, with the time and the network of tokio.
pub(crate) fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("a runtime")
}

/// The arguments of a `v1.TeamRenamed` of the team `team` to `name` at
/// `at`.
pub(crate) fn renamed(team: &str, name: &str, at: &str) -> Value {
    json!({
        "team": team,
        "name": name,
        "description": "",
        "previous": PREVIOUS,
        "by": SIGNER,
        "signature": SIGNATURE,
        "at": at,
    })
}

/// The arguments of a `v1.TeamMemberAdded` or a `v1.TeamMemberRemoved` of
/// `member` on the team `team` at `at`.
pub(crate) fn of_member(team: &str, member: &str, at: &str) -> Value {
    json!({
        "team": team,
        "member": member,
        "previous": PREVIOUS,
        "by": SIGNER,
        "signature": SIGNATURE,
        "at": at,
    })
}

/// The arguments of a `v1.TeamRemoved` of the team `team` at `at`.
pub(crate) fn removed(team: &str, at: &str) -> Value {
    json!({
        "team": team,
        "previous": PREVIOUS,
        "by": SIGNER,
        "signature": SIGNATURE,
        "at": at,
    })
}
