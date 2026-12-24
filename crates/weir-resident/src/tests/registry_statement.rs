//! A resident's registry statements: an ask on a tool's own socket, the
//! time that each ask signs, the key's read of each, and an ask's halt.

use std::collections::BTreeMap;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};
use time::OffsetDateTime;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tokio::sync::Notify;
use weir_attach::{
    registry_statement, write_attachment, CallError, CallLabels, HostKey, KeyError, KeyName,
    KeyStore, Origin,
};
use weir_bounded::Halt;

use super::backend::attachment;
use super::runtime;
use crate::registry_statement::RegistryStatements;

/// The origin that the tests ask a statement for, which no `host.toml` of
/// theirs names.
const PACKAGES: &str = "https://packages.example";

/// A store in memory, each key by its name's account, which counts its
/// reads.
#[derive(Default)]
struct MemoryStore {
    keys: Mutex<BTreeMap<String, HostKey>>,
    reads: AtomicUsize,
}

impl KeyStore for MemoryStore {
    fn keep(&self, name: &KeyName, key: &HostKey) -> Result<(), KeyError> {
        self.keys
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
        self.reads.fetch_add(1, Ordering::SeqCst);
        let kept = self.keys.lock().unwrap().get(name.account()).cloned();
        Box::pin(std::future::ready(Ok(kept)))
    }
}

/// A store whose read ends only at its halt, and which says once a read has
/// begun.
#[derive(Default)]
struct HeldStore {
    begun: Notify,
}

impl KeyStore for HeldStore {
    fn keep(&self, _: &KeyName, _: &HostKey) -> Result<(), KeyError> {
        Ok(())
    }

    fn read<'a>(
        &'a self,
        _: &'a KeyName,
        halt: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<Option<HostKey>, KeyError>> + Send + 'a>> {
        Box::pin(async move {
            self.begun.notify_one();
            halt.wait().await;
            Err(KeyError::Halted {
                run: "the test's read".to_string(),
            })
        })
    }
}

/// The labels that the tests use, which name no tool.
fn example() -> CallLabels {
    CallLabels::new("example", "ExampleHost").unwrap()
}

/// The origin [`PACKAGES`].
fn packages() -> Origin {
    Origin::read(PACKAGES).unwrap()
}

/// Writes a `host.toml` in `scratch` that attaches a host of a new key,
/// which it keeps in a store in memory, and gives the path and the store.
fn attached(scratch: &Path) -> (PathBuf, Arc<MemoryStore>) {
    let path = scratch.join("host.toml");
    let key = HostKey::make().unwrap();
    let mut attachment = attachment("https://cloud.example", &[]);
    attachment.host_id = key.id();
    write_attachment(&path, &attachment).unwrap();
    let store = Arc::new(MemoryStore::default());
    store.keep(&KeyName::of(&path).unwrap(), &key).unwrap();
    (path, store)
}

/// The tool's own socket code: reads one ask, a JSON line that names an
/// origin, and writes one answer, a JSON line that holds the statement.
async fn answer(socket: UnixStream, statements: &RegistryStatements, host_toml: &Path) {
    let mut socket = BufReader::new(socket);
    let mut line = String::new();
    socket.read_line(&mut line).await.unwrap();
    let ask: Value = serde_json::from_str(&line).unwrap();
    let origin = Origin::of_address(ask["origin"].as_str().unwrap()).unwrap();
    let statement = statements
        .statement(host_toml, &origin, &Halt::default())
        .await
        .unwrap();
    let answer = json!({ "statement": statement.as_str() });
    socket
        .write_all(format!("{answer}\n").as_bytes())
        .await
        .unwrap();
}

/// The program that asks: writes its one line and reads the statement of
/// the answer.
async fn program(socket: UnixStream) -> String {
    let mut socket = BufReader::new(socket);
    let ask = json!({ "origin": PACKAGES });
    socket
        .write_all(format!("{ask}\n").as_bytes())
        .await
        .unwrap();
    let mut line = String::new();
    socket.read_line(&mut line).await.unwrap();
    let answer: Value = serde_json::from_str(&line).unwrap();
    answer["statement"].as_str().unwrap().to_string()
}

#[test]
fn an_ask_on_a_tools_socket() {
    let scratch = tempfile::tempdir().unwrap();
    let (path, store) = attached(scratch.path());
    let statements = RegistryStatements::new(store.clone(), example());
    runtime().block_on(async {
        let (asks, answers) = UnixStream::pair().unwrap();
        let (given, ()) = tokio::join!(program(asks), answer(answers, &statements, &path));
        let time: i64 = given.split('.').nth(2).unwrap().parse().unwrap();
        let formed = registry_statement(
            &example(),
            &path,
            store.as_ref(),
            &packages(),
            OffsetDateTime::from_unix_timestamp(time).unwrap(),
            &Halt::default(),
        )
        .await
        .unwrap();
        assert_eq!(given, formed.as_str());
    });
}

#[test]
fn an_ask_of_a_resident_on_a_host_not_attached() {
    let scratch = tempfile::tempdir().unwrap();
    let statements = RegistryStatements::new(Arc::new(MemoryStore::default()), example());
    let error = runtime()
        .block_on(statements.statement(
            &scratch.path().join("host.toml"),
            &packages(),
            &Halt::default(),
        ))
        .unwrap_err();
    assert!(matches!(error, CallError::NotAttached(_)), "{error:?}");
    assert!(
        error.to_string().contains("the host is not attached"),
        "{error}"
    );
}

#[test]
fn two_asks() {
    let scratch = tempfile::tempdir().unwrap();
    let (path, store) = attached(scratch.path());
    let statements = RegistryStatements::new(store.clone(), example());
    let runtime = runtime();
    for (asked, time) in [1_796_000_000, 1_796_000_400].into_iter().enumerate() {
        let statement = runtime
            .block_on(statements.statement_at(
                &path,
                &packages(),
                OffsetDateTime::from_unix_timestamp(time).unwrap(),
                &Halt::default(),
            ))
            .unwrap();
        assert_eq!(statement.time(), time);
        assert_eq!(
            statement.as_str().split('.').nth(2),
            Some(time.to_string().as_str())
        );
        assert_eq!(store.reads.load(Ordering::SeqCst), asked + 1);
    }
}

#[test]
fn the_systems_time() {
    let scratch = tempfile::tempdir().unwrap();
    let (path, store) = attached(scratch.path());
    let statements = RegistryStatements::new(store, example());
    let before = OffsetDateTime::now_utc().unix_timestamp();
    let statement = runtime()
        .block_on(statements.statement(&path, &packages(), &Halt::default()))
        .unwrap();
    let after = OffsetDateTime::now_utc().unix_timestamp();
    assert!(
        (before..=after).contains(&statement.time()),
        "{} is not from {before} to {after}",
        statement.time()
    );
}

/// Asks for a statement on a runtime of one thread, with a key store whose
/// read ends only at its halt. Once the read has begun, runs `during` to its
/// end and then sets the halt. Gives the ask's error.
fn halted(during: impl Future<Output = ()>) -> CallError {
    let scratch = tempfile::tempdir().unwrap();
    let (path, _) = attached(scratch.path());
    let store = Arc::new(HeldStore::default());
    let statements = RegistryStatements::new(store.clone(), example());
    let halt = Halt::default();
    let origin = packages();
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let (asked, ()) = tokio::join!(statements.statement(&path, &origin, &halt), async {
                store.begun.notified().await;
                during.await;
                halt.halt();
            });
            asked.unwrap_err()
        })
}

#[test]
fn a_halt_while_the_key_is_read() {
    let error = halted(async {});
    assert!(
        matches!(error, CallError::Key(KeyError::Halted { .. })),
        "{error:?}"
    );
    assert!(
        error
            .to_string()
            .contains("was stopped as its caller asked"),
        "{error}"
    );
}

#[test]
fn another_task_during_the_read() {
    let ran = Arc::new(AtomicBool::new(false));
    let task = {
        let ran = Arc::clone(&ran);
        async move {
            tokio::task::yield_now().await;
            ran.store(true, Ordering::SeqCst);
        }
    };
    let error = halted(async { tokio::spawn(task).await.unwrap() });
    assert!(
        ran.load(Ordering::SeqCst),
        "the other task did not run to its end before the halt"
    );
    assert!(
        matches!(error, CallError::Key(KeyError::Halted { .. })),
        "{error:?}"
    );
}
