//! The crate against the real cloud, run in the cloud's local stage from
//! a checkout of the cloud by `cloud.sh`, which the task `resident:cloud`
//! runs. It checks that a note written on one host reaches a second host
//! through the store's object
//! (a-store-syncs-with-its-object-while-host-toml-names-its-drive). The
//! test is ignored unless run by name. It reads the cloud's origin from
//! `WEIR_RESIDENT_ORIGIN`, and the statement prefix and auth scheme from
//! `WEIR_RESIDENT_WORD` and `WEIR_RESIDENT_SCHEME`, so the test names no
//! tool. The local stage's stand-in member creates a drive and two attach
//! codes through the cloud's own routes, and each host's key is kept in an
//! in-memory store, so the run needs no credential and touches no
//! keychain. The test awaits each call on its runtime, as a tool does.
//!
//! The cloud's attach names no test store among a drive's stores, and a
//! store of a drive syncs only where `host.toml` lists it, so each host
//! adds `test` to each drive's stores of the attachment that the attach
//! answers before it writes its `host.toml`; the cloud gives the token of
//! `test_<drive>` as it gives any store's
//! (a-store-syncs-with-its-object-while-host-toml-names-its-drive).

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
    attach, key_for_attach, write_attachment, CallError, CallLabels, HostKey, KeyError, KeyName,
    KeyStore, Origin, SyncToken,
};
use weir_bounded::Halt;
use weir_resident::check::Spoken;
use weir_resident::store::{open, Build, Folders, OpenStore, Opening};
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

/// A request of the stand-in member's page to the cloud's own route
/// `path`, from its origin, which must answer 201.
async fn as_member(path: &str, body: Value) -> Value {
    // The test's own client, with no proxy, over rustls on ring, which it
    // installs as the process's provider where none is.
    let _ = rustls::crypto::ring::default_provider().install_default();
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    let origin = origin();
    let response = client
        .post(format!("{origin}{path}"))
        .header("content-type", "application/json")
        .header("origin", &origin)
        .body(body.to_string())
        .send()
        .await
        .unwrap();
    let status = response.status().as_u16();
    let bytes = response.bytes().await.unwrap();
    assert_eq!(status, 201, "{path} answered {status}");
    serde_json::from_slice(&bytes).unwrap()
}

/// A drive the member makes, by its id.
async fn drive() -> String {
    let made = as_member(
        "/api/account/drives",
        json!({"messageId": Uuid::new_v4().to_string(), "name": "atlas"}),
    )
    .await;
    made["drive"].as_str().unwrap().to_string()
}

/// An attach code the member takes.
async fn code() -> String {
    let issued = as_member(
        "/api/account/attach-codes",
        json!({"messageId": Uuid::new_v4().to_string()}),
    )
    .await;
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

/// The test store as the cloud speaks it: each version of its generated
/// Rust, its generated check, and no event that names its maker.
const SPOKEN: Spoken = Spoken {
    versions: test_store::VERSIONS,
    check: test_store::check,
    makers: &[],
};

/// Opens `test_<drive>` for `host`, with its own data folder and state
/// folder, and the build the revision `a1` built by `b1`.
async fn test_store(host: &Host, drive: &str, tasks: &TaskTracker) -> OpenStore {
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
    let store = open(opening, tasks, CancellationToken::new())
        .await
        .unwrap();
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
        let drive = drive().await;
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
