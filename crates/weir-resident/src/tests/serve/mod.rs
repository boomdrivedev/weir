//! The resident's serving of its open stores to the callers of its user on
//! its host (store-serving), each part in a file of its own.

mod after;
mod asks;
mod client;
mod commit;
mod connection;
mod follow;
mod socket;
mod stop;
mod subscribe;
mod wire;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use futures::{SinkExt, StreamExt};
use livestore_schema::SchemaBuilder;
use serde_json::{json, Value};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::UnixStream;
use tokio_util::codec::{Framed, LinesCodec};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use super::ahead::{client_until, within};
use super::{build, folders, schema, spoken};
use crate::check::Spoken;
use crate::kit::Cloud;
use crate::serve::{About, Serving};
use crate::store::{open, OpenStore, Opening};
use crate::tasks::Tasks;

/// How long a test waits for a step of its order.
const STEP: Duration = Duration::from_secs(10);

/// The name of the tests' one event.
const WRITTEN: &str = "v1.NoteWritten";

/// The token of a store that syncs.
const TOKEN: &str = "token-served";

/// Returns once `store` has taken the object's events up to `count`.
async fn taken(store: &OpenStore, count: i64) {
    let leader = store.leader().expect("the store is open");
    within(
        STEP,
        || leader.sync_state().borrow().upstream_head.global >= count,
        "the object's events",
    )
    .await;
}

/// The caller's event that writes the note `id`.
fn a_note(id: &str) -> (String, Value) {
    (WRITTEN.to_string(), json!({"id": id, "text": "Milk."}))
}

/// Opens the store `<name>_local`, with no backend, with the folders of
/// `root`.
async fn local(root: &Path, name: &str, tasks: &TaskTracker) -> OpenStore {
    open(
        Opening::new(&folders(root), name, "local", schema(), spoken(), build()),
        tasks,
        CancellationToken::new(),
    )
    .await
    .expect("the store opens")
}

/// Commits a note of each of `ids` to `store` as one.
async fn put(store: &OpenStore, ids: &[&str]) -> Vec<i64> {
    let events = ids.iter().map(|id| a_note(id)).collect();
    store
        .commit_at(events, None)
        .await
        .expect("the notes are written")
}

/// The tool of the tests' resident.
fn about() -> About {
    About {
        version: "1.3.0".to_string(),
        revision: "revision-1".to_string(),
        build: "a test".to_string(),
        protocol: 4,
    }
}

/// A caller at one end of a connection.
struct Talk<S = UnixStream>(Framed<S, LinesCodec>);

impl<S: AsyncRead + AsyncWrite + Unpin> Talk<S> {
    fn over(stream: S) -> Talk<S> {
        Talk(Framed::new(stream, LinesCodec::new()))
    }

    /// Sends the text `line` as one line.
    async fn send(&mut self, line: &str) {
        self.0.send(line).await.expect("the line goes");
    }

    /// Sends `line` as one line.
    async fn say(&mut self, line: Value) {
        self.send(&line.to_string()).await;
    }

    /// The next line, or none where the connection has ended.
    async fn hear(&mut self) -> Option<Value> {
        let line = tokio::time::timeout(STEP, self.0.next())
            .await
            .expect("a line or the end comes in time");
        let line = line?.ok()?;
        Some(serde_json::from_str(&line).expect("a line of JSON"))
    }

    /// Sends the hello and hears its answer.
    async fn greet(&mut self) -> Value {
        self.say(json!({"hello": "notes/1.2.0"})).await;
        self.hear().await.expect("the hello's answer")
    }

    /// Sends `ask` and hears one line.
    async fn ask(&mut self, ask: Value) -> Value {
        self.say(ask).await;
        self.hear().await.expect("an answer")
    }

    /// The lines of an answer up to its line of the last and the settled
    /// number: the number and the note's id of each event, and the two
    /// numbers.
    async fn events(&mut self) -> (Vec<(u64, String)>, (u64, u64)) {
        let mut events = Vec::new();
        loop {
            let line = self.hear().await.expect("a line of the answer");
            if let Some(at) = line.get("at") {
                let ends = (at["last"].as_u64(), at["settled"].as_u64());
                return (events, (ends.0.unwrap(), ends.1.unwrap()));
            }
            events.push(event_of(&line));
        }
    }
}

/// The number and the note's id of the event in `line`.
fn event_of(line: &Value) -> (u64, String) {
    let event = line
        .get("event")
        .unwrap_or_else(|| panic!("no event: {line}"));
    let id = event["args"]["id"].as_str().expect("an id");
    (event["number"].as_u64().expect("a number"), id.to_string())
}

/// The numbers from `first`, each with its id of `ids`.
fn numbered(first: u64, ids: &[&str]) -> Vec<(u64, String)> {
    (first..).zip(ids.iter().map(|id| id.to_string())).collect()
}

/// The code of the refusal in `line`.
fn code_of(line: &Value) -> &str {
    line["refused"]["code"]
        .as_str()
        .unwrap_or_else(|| panic!("no refusal: {line}"))
}

/// The commit of the note `id` to `notes_local`.
fn commit_of(id: &str) -> Value {
    let (name, args) = a_note(id);
    json!({"op": "commit", "store": "notes_local", "event": {"name": name, "args": args}})
}

/// The ask for the events of `store` after `after`.
fn after(store: &str, after: u64) -> Value {
    json!({"op": "after", "store": store, "after": after})
}

/// A resident that serves on a socket of its own.
struct Resident {
    root: tempfile::TempDir,
    tasks: Tasks,
    serving: Serving,
}

impl Resident {
    /// A resident that serves no store yet.
    async fn new() -> Resident {
        Resident::made(|serving| serving).await
    }

    /// A resident whose serving is what `made` makes of a new one.
    async fn made(made: impl FnOnce(Serving) -> Serving) -> Resident {
        let root = tempfile::tempdir().unwrap();
        let tasks = Tasks::new();
        let serving = made(Serving::new(about(), &tasks));
        let resident = Resident {
            root,
            tasks,
            serving,
        };
        resident
            .serving
            .listen(&resident.path())
            .await
            .expect("the resident listens");
        resident
    }

    /// The socket's path.
    fn path(&self) -> PathBuf {
        self.root.path().join("r.sock")
    }

    /// Opens the store `<name>_local` with no backend, which shuts at the
    /// tasks' stop, and serves it.
    async fn store(&self, name: &str) -> Arc<OpenStore> {
        self.serve(self.opened(name, schema(), spoken()).await)
    }

    /// Opens the store `<name>_local` of `schema`, as the cloud speaks it
    /// `spoken`, and does not serve it.
    async fn opened(&self, name: &str, schema: SchemaBuilder, spoken: Spoken) -> OpenStore {
        open(
            Opening::new(
                &folders(self.root.path()),
                name,
                "local",
                schema,
                spoken,
                build(),
            ),
            self.tasks.tracker(),
            self.tasks.token().child_token(),
        )
        .await
        .expect("the store opens")
    }

    /// Opens a store that syncs with `object`, on which another host wrote
    /// `count` events that it has taken, and serves it.
    async fn synced(&self, object: &Cloud, count: i64) -> Arc<OpenStore> {
        for number in 1..=count {
            object.write(WRITTEN, a_note(&format!("cloud-{number}")).1);
        }
        let store = self.client(object, spoken()).await;
        taken(&store, count).await;
        self.serve(store)
    }

    /// Opens a store that syncs with `object`, as the cloud speaks it
    /// `spoken`, and does not serve it. It shuts at the tasks' stop.
    async fn client(&self, object: &Cloud, spoken: Spoken) -> OpenStore {
        client_until(
            self.root.path(),
            object,
            TOKEN,
            spoken,
            self.tasks.tracker(),
            self.tasks.token().child_token(),
        )
        .await
    }

    /// Serves `store`.
    fn serve(&self, store: OpenStore) -> Arc<OpenStore> {
        let store = Arc::new(store);
        self.serving.store(&store);
        store
    }

    /// A caller that has sent its hello.
    async fn caller(&self) -> Talk {
        let mut caller = self.stranger().await;
        caller.greet().await;
        caller
    }

    /// A caller that has sent nothing.
    async fn stranger(&self) -> Talk {
        Talk::over(
            UnixStream::connect(self.path())
                .await
                .expect("the caller connects"),
        )
    }

    /// Stops the resident, and fails where a task is left.
    async fn end(self) {
        self.tasks.stop(STEP).await.expect("no task is left");
    }
}
