//! The crate against the real cloud, run in the cloud's local stage from
//! a checkout of the cloud by `cloud.sh`, which the task `resident:cloud`
//! runs. It checks that a note written on one host reaches a second host
//! through the store's object
//! (a-store-syncs-with-its-object-while-host-toml-names-its-drive). The
//! test is ignored unless run by name. It reads the cloud's origin from
//! `WEIR_RESIDENT_ORIGIN`, and the statement prefix and auth scheme from
//! `WEIR_RESIDENT_WORD` and `WEIR_RESIDENT_SCHEME`, so the test names no
//! tool. Each test takes a drive of its own from `WEIR_RESIDENT_DRIVES`,
//! those that `cloud.sh` had made on the stage, and the local stage's
//! stand-in member creates each attach code through the cloud's own
//! routes. Each host's key is kept in an
//! in-memory store, so the run needs no credential and touches no
//! keychain. The test awaits each call on its runtime, as a tool does.
//!
//! The cloud's attach names no test store among a drive's stores, and a
//! store of a drive syncs only where `host.toml` lists it, so each host
//! adds `test` to each drive's stores of the attachment that the attach
//! answers before it writes its `host.toml`; the cloud gives the token of
//! `test_<drive>` as it gives any store's
//! (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
//!
//! Five tests take the store's name off a host's list, let the store take
//! events with no backend, and put the name back
//! (a-drive-joins-the-cloud-by-turning-on-its-sync). They read what the
//! cloud holds through the copy of a fresh host, and a failure gives the
//! host's events and the cloud's. Two of them have the store written and
//! synced first by an earlier weir, from before the lists, by the program
//! that `cloud.sh` builds from `old_weir/writer.rs` and names in
//! `WEIR_RESIDENT_OLD_WRITER`.

// The test store's Rust as weir-schema wrote it, which a test of the crate
// holds byte for byte, so the crate's format task leaves it as prettyplease
// laid it out.
#[rustfmt::skip]
#[allow(dead_code)]
#[path = "fixtures/test-store/rust/mod.rs"]
mod test_store;

use std::collections::BTreeMap;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use livestore_schema::{
    Column, MaterializeError, Schema, SchemaBuilder, SqlStatement, SqlValue, Table,
};
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use uuid::Uuid;
use weir_attach::{
    attach, key_for_attach, read_attachment, write_attachment, CallError, CallLabels, HostKey,
    KeyError, KeyName, KeyStore, Origin, SyncToken,
};
use weir_bounded::Halt;
use weir_resident::check::Spoken;
use weir_resident::health::{CloudSync, SyncHealth};
use weir_resident::store::{open, Build, Folders, OpenError, OpenStore, Opening};
use weir_resident::sync::{Attached, AttachedTokens, Backend, Tokens};

use test_store::v1;

/// The name of the test store, which the cloud's attach lists among no
/// drive's stores.
const TEST: &str = "test";

/// A store in memory: each key by its name's account.
#[derive(Default)]
struct MemoryStore(Mutex<BTreeMap<String, HostKey>>);

impl KeyStore for MemoryStore {
    fn keep(&self, name: &KeyName, key: &HostKey) -> Result<(), KeyError> {
        self.0
            .lock()
            .unwrap()
            .insert(name.account().to_string(), key.clone());
        Ok(())
    }

    fn read<'a>(
        &'a self,
        name: &'a KeyName,
        _: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<Option<HostKey>, KeyError>> + Send + 'a>> {
        let kept = self.0.lock().unwrap().get(name.account()).cloned();
        Box::pin(std::future::ready(Ok(kept)))
    }
}

/// The tokens of an attached host, each token given kept in the test's
/// memory, so the test can look for it in the store's files.
struct Keeping {
    attached: AttachedTokens,
    given: Mutex<Vec<String>>,
}

impl Tokens for Keeping {
    fn token<'a>(
        &'a self,
        store_id: &'a str,
        held: Option<SyncToken>,
        halt: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<SyncToken, CallError>> + Send + 'a>> {
        Box::pin(async move {
            let token = self.attached.token(store_id, held, halt).await?;
            self.given.lock().unwrap().push(token.token().to_string());
            Ok(token)
        })
    }
}

/// The value of the environment's `name`, which `cloud.sh` sets.
fn given(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set: cloud.sh sets it"))
}

/// The cloud's origin.
fn origin() -> String {
    given("WEIR_RESIDENT_ORIGIN")
}

/// The call labels: the statement prefix and the auth scheme.
fn labels() -> CallLabels {
    CallLabels::new(&given("WEIR_RESIDENT_WORD"), &given("WEIR_RESIDENT_SCHEME")).unwrap()
}

/// A client of the stand-in member's page, with no proxy, over rustls on
/// ring, which it installs as the process's provider where none is.
fn page() -> reqwest::Client {
    let _ = rustls::crypto::ring::default_provider().install_default();
    reqwest::Client::builder().no_proxy().build().unwrap()
}

/// The body of `response`, which must have the status `status`.
async fn body_of(response: reqwest::Response, status: u16) -> Value {
    assert_eq!(response.status().as_u16(), status, "{}", response.url());
    serde_json::from_slice(&response.bytes().await.unwrap()).unwrap()
}

/// The next drive of those that `cloud.sh` had made on the stage, by its
/// id, so no two tests share a store.
fn drive() -> String {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let made = given("WEIR_RESIDENT_DRIVES");
    let next = NEXT.fetch_add(1, Ordering::Relaxed);
    made.split_whitespace()
        .nth(next)
        .unwrap_or_else(|| panic!("the stage has no drive {} for this test", next + 1))
        .to_string()
}

/// An attach code that the stand-in member takes for their first account.
async fn code() -> String {
    let (client, origin) = (page(), origin());
    let listed = client
        .get(format!("{origin}/session/accounts"))
        .header("origin", &origin)
        .send()
        .await
        .unwrap();
    let listed = body_of(listed, 200).await;
    let account = listed["accounts"][0]["id"].as_str().unwrap();
    let issued = client
        .post(format!("{origin}/api/accounts/{account}/attach-codes"))
        .header("content-type", "application/json")
        .header("origin", &origin)
        .body(json!({"messageId": Uuid::new_v4().to_string()}).to_string())
        .send()
        .await
        .unwrap();
    let issued = body_of(issued, 201).await;
    issued["code"].as_str().unwrap().to_string()
}

/// A host attached by `code`, its `host.toml` and its tool's folders in
/// scratch folders of their own, its key kept in memory, and its tokens
/// kept.
struct Host {
    _scratch: tempfile::TempDir,
    folders: tempfile::TempDir,
    host_toml: PathBuf,
    host: String,
    tokens: Arc<Keeping>,
}

async fn attached_host(code: &str, machine: &str) -> Host {
    let scratch = tempfile::tempdir().unwrap();
    let host_toml = scratch.path().join("host.toml");
    let keys = Arc::new(MemoryStore::default());
    let key = key_for_attach(&host_toml, keys.as_ref(), false, &Halt::default())
        .await
        .unwrap();
    let mut attachment = attach(&labels(), &origin(), code, &key, machine, &Halt::default())
        .await
        .unwrap();
    for drive in &mut attachment.drives {
        drive.stores.push(TEST.to_string());
    }
    write_attachment(&host_toml, &attachment).unwrap();
    let tokens = Arc::new(Keeping {
        attached: AttachedTokens::new(&host_toml, keys, labels()),
        given: Mutex::default(),
    });
    Host {
        _scratch: scratch,
        folders: tempfile::tempdir().unwrap(),
        host_toml,
        host: attachment.host_id,
        tokens,
    }
}

/// The test store's schema as the host keeps it, not yet built: version
/// 1's events, and the table `notes`, a row for each note written and not
/// archived.
fn schema() -> SchemaBuilder {
    Schema::builder()
        .table(
            Table::new("notes")
                .column(Column::text("id").primary_key())
                .column(Column::text("text")),
        )
        .materialize::<v1::NoteWritten, _>(|note, _| {
            Ok::<_, MaterializeError>(SqlStatement::new(
                r#"insert into "notes" ("id", "text") values (?, ?)"#,
                vec![SqlValue::Text(note.id.0), SqlValue::Text(note.text)],
            ))
        })
        .materialize::<v1::NoteArchived, _>(|note, _| {
            Ok::<_, MaterializeError>(SqlStatement::new(
                r#"delete from "notes" where "id" = ?"#,
                vec![SqlValue::Text(note.id.0)],
            ))
        })
}

/// The test store as the cloud speaks it: each event name of its generated
/// Rust, its generated check, and no event that names its maker.
const SPOKEN: Spoken = Spoken {
    names: test_store::NAMES,
    check: test_store::check,
    makers: &[],
};

/// Opens `test_<drive>` for `host`, with its own data folder and state
/// folder, and the build the revision `a1` built by `b1`, with the backend
/// that its `host.toml` gives.
async fn opened(host: &Host, drive: &str, tasks: &TaskTracker) -> Result<OpenStore, OpenError> {
    let folders = Folders {
        data: host.folders.path().join("data"),
        state: host.folders.path().join("state"),
    };
    let mut opening = Opening::new(
        &folders,
        TEST,
        drive,
        schema(),
        SPOKEN,
        Build::new("a1", "b1"),
    );
    opening.attached = Some(Attached {
        host_toml: host.host_toml.clone(),
        tokens: host.tokens.clone(),
    });
    open(opening, tasks, CancellationToken::new()).await
}

/// Opens `test_<drive>` for `host`, whose `host.toml` lists it, so the
/// store syncs.
async fn test_store(host: &Host, drive: &str, tasks: &TaskTracker) -> OpenStore {
    let store = opened(host, drive, tasks).await.unwrap();
    assert_eq!(
        store.backend(),
        &Backend::Cloud {
            origin: Origin::of_address(&origin()).unwrap(),
            host: host.host.clone(),
        }
    );
    store
}

/// The notes that `store`'s table holds, `(id, text)`.
fn notes(store: &OpenStore) -> Vec<(String, String)> {
    store
        .store()
        .unwrap()
        .query_raw(r#"select "id", "text" from "notes" order by "id""#, &[])
        .unwrap()
        .into_iter()
        .map(|row| {
            let text = |name: &str| row[name].as_str().unwrap().to_string();
            (text("id"), text("text"))
        })
        .collect()
}

/// Every file under `folder`, read whole.
fn files(folder: &Path, read: &mut Vec<(PathBuf, Vec<u8>)>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, read);
        } else {
            read.push((path.clone(), std::fs::read(&path).unwrap()));
        }
    }
}

/// The secret of a sync token: what follows its scheme's dot.
fn secret(token: &str) -> &str {
    token.split_once('.').map_or(token, |(_, secret)| secret)
}

#[test]
#[ignore = "needs the cloud in its local stage: cloud.sh runs it"]
fn a_note_reaches_a_second_host() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap();
    let (drive, first, second) = runtime.block_on(async {
        let drive = drive();
        let first = attached_host(&code().await, "studio").await;
        let second = attached_host(&code().await, "annex").await;
        (drive, first, second)
    });
    let note = (
        format!("note-{}", Uuid::new_v4().simple()),
        "Milk and bread.".to_string(),
    );
    let folders = runtime.block_on(async {
        let tasks = TaskTracker::new();
        let writer = test_store(&first, &drive, &tasks).await;
        let reader = test_store(&second, &drive, &tasks).await;
        writer
            .commit(vec![v1::NoteWritten {
                id: v1::NoteId(note.0.clone()),
                text: note.1.clone(),
            }
            .into()])
            .await
            .unwrap();
        let reached = tokio::time::timeout(Duration::from_secs(30), async {
            while !notes(&reader).contains(&note) {
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        })
        .await;
        assert!(
            reached.is_ok(),
            "the note did not reach the second host within 30 seconds: {:?}",
            notes(&reader)
        );
        let folders = [writer.folder().to_path_buf(), reader.folder().to_path_buf()];
        writer.shut().await.unwrap();
        reader.shut().await.unwrap();
        folders
    });
    let tokens: Vec<String> = [&first, &second]
        .iter()
        .flat_map(|host| host.tokens.given.lock().unwrap().clone())
        .collect();
    assert!(
        !first.tokens.given.lock().unwrap().is_empty()
            && !second.tokens.given.lock().unwrap().is_empty(),
        "a host was given no token"
    );
    let mut read = Vec::new();
    for folder in &folders {
        files(folder, &mut read);
    }
    for token in &tokens {
        let secret = secret(token).as_bytes();
        for (path, bytes) in &read {
            assert!(
                !bytes.windows(secret.len()).any(|window| window == secret),
                "{} holds a sync token",
                path.display()
            );
        }
    }
}

/// How long a test waits for the cloud to take a store's events.
const WITHIN: Duration = Duration::from_secs(30);

impl Host {
    /// Puts the test store's name on the list of each drive of the host's
    /// `host.toml`, or takes it off.
    fn lists_the_store(&self, listed: bool) {
        let mut attachment = read_attachment(&self.host_toml).unwrap().unwrap();
        for drive in &mut attachment.drives {
            drive.stores.retain(|store| store != TEST);
            if listed {
                drive.stores.push(TEST.to_string());
            }
        }
        write_attachment(&self.host_toml, &attachment).unwrap();
    }

    /// Takes every list of stores out of the host's `host.toml`, which is
    /// the file as the weir before the lists wrote it.
    fn has_no_list(&self) {
        let text = std::fs::read_to_string(&self.host_toml).unwrap();
        let kept: Vec<&str> = text
            .lines()
            .filter(|line| !line.starts_with("stores"))
            .collect();
        std::fs::write(&self.host_toml, kept.join("\n") + "\n").unwrap();
    }
}

/// A note of a test: its id and its text.
type Note = (String, String);

/// A new note of the text `text`.
fn note(text: &str) -> Note {
    (
        format!("note-{}", Uuid::new_v4().simple()),
        text.to_string(),
    )
}

/// Commits each of `written` to `store`, each as a commit of its own.
async fn write(store: &OpenStore, written: &[Note]) {
    for (id, text) in written {
        store
            .commit(vec![v1::NoteWritten {
                id: v1::NoteId(id.clone()),
                text: text.clone(),
            }
            .into()])
            .await
            .unwrap();
    }
}

/// The events of `store`'s log, each with its number, its name and its
/// note.
fn log(store: &OpenStore) -> Vec<(i64, String, Note)> {
    store
        .events(test_store::NAMES)
        .unwrap()
        .into_iter()
        .map(|event| {
            let text = |name: &str| event.args[name].as_str().unwrap_or_default().to_string();
            (event.number, event.name, (text("id"), text("text")))
        })
        .collect()
}

/// The log that holds each of `written` once, in order, numbered from 1.
fn log_of(written: &[Note]) -> Vec<(i64, String, Note)> {
    (1..)
        .zip(written)
        .map(|(number, note)| (number, "v1.NoteWritten".to_string(), note.clone()))
        .collect()
}

/// The sync of `store`, which has the cloud as its backend.
fn sync(store: &OpenStore) -> CloudSync {
    match store.health() {
        SyncHealth::Cloud(sync) => sync,
        SyncHealth::NoBackend => panic!("{} has no backend", store.id()),
    }
}

/// Waits until the cloud has confirmed every event of `store` and the
/// store holds the cloud's, or until [`WITHIN`] passes, and answers
/// whether it did.
async fn synced(store: &OpenStore) -> bool {
    tokio::time::timeout(WITHIN, async {
        while !(sync(store).caught_up && sync(store).waiting == 0) {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await
    .is_ok()
}

/// The events that the cloud holds of the drive's store, as the copy of a
/// fresh host reads them.
async fn in_the_cloud(drive: &str, tasks: &TaskTracker) -> Vec<(i64, String, Note)> {
    let fresh = attached_host(&code().await, "reader").await;
    let copy = test_store(&fresh, drive, tasks).await;
    copy.caught_up(WITHIN).await.unwrap();
    let held = log(&copy);
    copy.shut().await.unwrap();
    held
}

/// Opens the store of `host` with its name off the list, so with no
/// backend, commits each of `written`, and shuts it.
async fn written_off_the_list(host: &Host, drive: &str, written: &[Note], tasks: &TaskTracker) {
    let store = opened(host, drive, tasks).await.unwrap();
    assert_eq!(store.backend(), &Backend::None);
    write(&store, written).await;
    store.shut().await.unwrap();
}

/// Opens the store of `host`, whose list names it, commits each of
/// `written`, waits until the cloud holds them, and shuts it.
async fn written_and_synced(host: &Host, drive: &str, written: &[Note], tasks: &TaskTracker) {
    let store = test_store(host, drive, tasks).await;
    write(&store, written).await;
    assert!(synced(&store).await, "{:?}", store.health());
    store.shut().await.unwrap();
}

/// Puts the store's name back on `host`'s list, opens the store, and holds
/// the cloud's events and the host's, its log and its table, to `expected`,
/// each once and in order.
async fn comes_back_whole(host: &Host, drive: &str, expected: &[Note], tasks: &TaskTracker) {
    host.lists_the_store(true);
    let store = test_store(host, drive, tasks).await;
    let went = synced(&store).await;
    let cloud = in_the_cloud(drive, tasks).await;
    let (own, health) = (log(&store), store.health());
    let told = format!("the host's events: {own:#?}\nthe cloud's: {cloud:#?}\n{health:#?}");
    assert!(went, "the store did not sync within {WITHIN:?}\n{told}");
    assert_eq!(cloud, log_of(expected), "the cloud's events\n{told}");
    assert_eq!(own, cloud, "the host's events\n{told}");
    let mut rows = expected.to_vec();
    rows.sort();
    assert_eq!(notes(&store), rows, "the host's table\n{told}");
    store.shut().await.unwrap();
}

/// A drive, and a host attached to it whose list names the test store.
async fn a_drive_and_its_host() -> (String, Host) {
    let drive = drive();
    let host = attached_host(&code().await, "studio").await;
    (drive, host)
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the cloud in its local stage: cloud.sh runs it"]
async fn a_store_whose_name_comes_back_to_the_list_syncs_whole() {
    let tasks = TaskTracker::new();
    let (drive, host) = a_drive_and_its_host().await;
    let all = ["One.", "Two.", "Three.", "Four."].map(note);
    written_and_synced(&host, &drive, &all[..2], &tasks).await;
    host.lists_the_store(false);
    written_off_the_list(&host, &drive, &all[2..], &tasks).await;
    comes_back_whole(&host, &drive, &all, &tasks).await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the cloud in its local stage: cloud.sh runs it"]
async fn a_store_that_comes_back_puts_its_events_after_another_hosts() {
    let tasks = TaskTracker::new();
    let (drive, host) = a_drive_and_its_host().await;
    let other = attached_host(&code().await, "annex").await;
    let all = [
        "One.",
        "Two.",
        "Their three.",
        "Their four.",
        "Five.",
        "Six.",
    ]
    .map(note);
    written_and_synced(&host, &drive, &all[..2], &tasks).await;
    host.lists_the_store(false);
    written_off_the_list(&host, &drive, &all[4..], &tasks).await;
    written_and_synced(&other, &drive, &all[2..4], &tasks).await;
    comes_back_whole(&host, &drive, &all, &tasks).await;
}

/// Runs the earlier weir on `host`'s own state folder
/// and its `host.toml` with no list, with a sync token of the host's, and
/// has it commit and sync each of `written`.
async fn written_and_synced_by_the_old_weir(host: &Host, drive: &str, written: &[Note]) {
    host.has_no_list();
    let token = host
        .tokens
        .token(&format!("{TEST}_{drive}"), None, &Halt::default())
        .await
        .unwrap();
    let ran = tokio::process::Command::new(given("WEIR_RESIDENT_OLD_WRITER"))
        .arg(host.folders.path().join("state"))
        .arg(&host.host_toml)
        .arg(drive)
        .args(written.iter().map(|(id, text)| format!("{id}={text}")))
        .env("OLD_WEIR_TOKEN", token.token())
        .output()
        .await
        .unwrap();
    assert!(
        ran.status.success(),
        "the old weir: {}",
        String::from_utf8_lossy(&ran.stderr)
    );
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the cloud in its local stage: cloud.sh runs it"]
async fn a_store_of_the_old_weir_opened_with_no_list_comes_back_whole() {
    let tasks = TaskTracker::new();
    let (drive, host) = a_drive_and_its_host().await;
    let all = ["One.", "Two.", "Three.", "Four."].map(note);
    written_and_synced_by_the_old_weir(&host, &drive, &all[..2]).await;
    written_off_the_list(&host, &drive, &all[2..], &tasks).await;
    comes_back_whole(&host, &drive, &all, &tasks).await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the cloud in its local stage: cloud.sh runs it"]
async fn a_store_of_the_old_weir_puts_its_events_after_another_hosts() {
    let tasks = TaskTracker::new();
    let (drive, host) = a_drive_and_its_host().await;
    let other = attached_host(&code().await, "annex").await;
    let all = [
        "One.",
        "Two.",
        "Their three.",
        "Their four.",
        "Five.",
        "Six.",
    ]
    .map(note);
    written_and_synced_by_the_old_weir(&host, &drive, &all[..2]).await;
    written_off_the_list(&host, &drive, &all[4..], &tasks).await;
    written_and_synced(&other, &drive, &all[2..4], &tasks).await;
    comes_back_whole(&host, &drive, &all, &tasks).await;
}

/// The cloud refuses the archive of a note, whose permission no host holds,
/// whatever other host wrote before it, so it stands for each event that
/// the cloud refuses of those that a store took with no backend.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs the cloud in its local stage: cloud.sh runs it"]
async fn an_event_that_the_cloud_refuses_is_named_and_the_host_goes_on() {
    let tasks = TaskTracker::new();
    let (drive, host) = a_drive_and_its_host().await;
    let other = attached_host(&code().await, "annex").await;
    let [first, own, later, theirs, theirs_later] =
        ["One.", "Two.", "Three.", "Theirs.", "Their later."].map(note);
    written_and_synced(&host, &drive, std::slice::from_ref(&first), &tasks).await;
    host.lists_the_store(false);
    let store = opened(&host, &drive, &tasks).await.unwrap();
    assert_eq!(store.backend(), &Backend::None);
    let id = v1::NoteId(first.0.clone());
    store
        .commit(vec![v1::NoteArchived { id }.into()])
        .await
        .unwrap();
    write(&store, std::slice::from_ref(&own)).await;
    store.shut().await.unwrap();
    written_and_synced(&other, &drive, std::slice::from_ref(&theirs), &tasks).await;

    host.lists_the_store(true);
    let store = test_store(&host, &drive, &tasks).await;
    let refused = tokio::time::timeout(WITHIN, async {
        while sync(&store).push_refusal.is_none() {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await;
    assert!(refused.is_ok(), "no refusal: {:#?}", store.health());
    write(&store, std::slice::from_ref(&later)).await;
    written_and_synced(&other, &drive, std::slice::from_ref(&theirs_later), &tasks).await;
    let reached = tokio::time::timeout(WITHIN, async {
        while !notes(&store).contains(&theirs_later) {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await;

    let cloud = in_the_cloud(&drive, &tasks).await;
    let health = sync(&store);
    let told = format!(
        "the host's events: {:#?}\nthe cloud's: {cloud:#?}\n{health:#?}",
        log(&store)
    );
    assert!(
        reached.is_ok(),
        "the other host's note did not come\n{told}"
    );
    let refusal = health.push_refusal.as_ref().expect(&told);
    assert_eq!(refusal.event, "v1.NoteArchived", "{told}");
    assert!(refusal.reason.contains("does not hold"), "{told}");
    // The refused event and the host's two behind it wait, and are kept.
    assert_eq!(health.waiting, 3, "{told}");
    let synced = [first, theirs.clone(), theirs_later.clone()];
    assert_eq!(cloud, log_of(&synced), "the cloud's events\n{told}");
    let mut rows = vec![own, later, theirs, theirs_later];
    rows.sort();
    assert_eq!(notes(&store), rows, "the host's table\n{told}");
    store.shut().await.unwrap();
}
