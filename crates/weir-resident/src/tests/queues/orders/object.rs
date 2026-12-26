//! The cloud's object of one store, in the test's own process, so that it
//! needs no socket and runs on the paused clock. It keeps one log. A script
//! says how long it takes over each push, and whether it takes the push,
//! loses it, or takes it and leaves the client with no answer.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use futures::future::BoxFuture;
use futures::stream::{self, StreamExt};
use livestore_core::GlobalEvent;
use livestore_sync::{
    constructor, BackendMetadata, ConnectError, IsOfflineError, PageInfo, PingError, PullCursor,
    PullItem, PullOptions, PullResItem, PullStream, PushError, ServerAheadError, Supports,
    SyncBackend, SyncBackendConstructor,
};
use tokio::sync::{mpsc, oneshot, watch};

use super::super::Stepped;
use super::model::standing;

/// What the object does with one push.
#[derive(Clone, Copy, Debug)]
pub(super) struct Push {
    /// How many milliseconds it takes over it. Other events can come first.
    pub(super) after: u64,
    pub(super) goes: Goes,
}

/// How a push ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Goes {
    /// The object takes it and says so.
    Taken,
    /// The object takes it, and the client gets no answer.
    Unanswered,
    /// It never reaches the object.
    Lost,
}

/// The object. Its clones are one object.
#[derive(Clone)]
pub(super) struct Object(Arc<Shared>);

struct Shared {
    held: Mutex<Held>,
    connected: watch::Sender<bool>,
}

struct Held {
    log: Vec<GlobalEvent>,
    /// What it does with each next push. It takes each one after the last at
    /// once.
    pushes: VecDeque<Push>,
    pulls: Vec<mpsc::UnboundedSender<Vec<GlobalEvent>>>,
}

fn offline() -> IsOfflineError {
    IsOfflineError {
        cause: "the test's object gave no answer".to_string(),
    }
}

fn page(events: Vec<GlobalEvent>) -> PullResItem {
    PullResItem {
        batch: events
            .into_iter()
            .map(|event_encoded| PullItem {
                event_encoded,
                metadata: None,
            })
            .collect(),
        page_info: PageInfo::NoMore,
    }
}

impl Held {
    fn head(&self) -> i64 {
        self.log.last().map_or(0, |event| event.seq_num)
    }

    fn append(&mut self, events: Vec<GlobalEvent>) {
        self.pulls.retain(|pull| pull.send(events.clone()).is_ok());
        self.log.extend(events);
    }

    fn takes(&mut self, batch: Vec<GlobalEvent>, goes: Goes) -> Result<(), PushError> {
        if goes == Goes::Lost {
            return Err(offline().into());
        }
        let head = self.head();
        if let Some(first) = batch.first().filter(|first| first.seq_num != head + 1) {
            return Err(ServerAheadError {
                minimum_expected_num: head + 1,
                provided_num: first.seq_num,
            }
            .into());
        }
        self.append(batch);
        match goes {
            Goes::Unanswered => Err(offline().into()),
            Goes::Taken | Goes::Lost => Ok(()),
        }
    }
}

impl Object {
    pub(super) fn new(pushes: Vec<Push>) -> Object {
        Object(Arc::new(Shared {
            held: Mutex::new(Held {
                log: Vec::new(),
                pushes: pushes.into(),
                pulls: Vec::new(),
            }),
            connected: watch::Sender::new(true),
        }))
    }

    fn held(&self) -> MutexGuard<'_, Held> {
        self.0.held.lock().unwrap()
    }

    /// The number of its last event.
    pub(super) fn head(&self) -> i64 {
        self.held().head()
    }

    /// Its events, in its order.
    pub(super) fn log(&self) -> Vec<Stepped> {
        let held = self.held();
        let steps = held.log.iter().map(|event| event.args.clone());
        steps
            .map(|args| serde_json::from_value(args).unwrap())
            .collect()
    }

    /// Another host writes a step of `thing`, with `id`, after the last step
    /// of the thing that stands here, or, where it is `late`, after one that
    /// does not exist, so that each host's tables pass over it.
    pub(super) fn another(&self, thing: &str, id: &str, late: bool) {
        let after = if late {
            "gone".to_string()
        } else {
            let standing = standing(&self.log(), thing);
            standing.last().cloned().unwrap_or_default()
        };
        let step = Stepped {
            id: id.to_string(),
            thing: thing.to_string(),
            after,
            kind: "counted".to_string(),
            act: String::new(),
            words: String::new(),
            request: String::new(),
        };
        let mut held = self.held();
        let head = held.head();
        held.append(vec![GlobalEvent {
            name: "v1.Stepped".to_string(),
            args: serde_json::to_value(step).unwrap(),
            seq_num: head + 1,
            parent_seq_num: head,
            client_id: "another".to_string(),
            session_id: "another".to_string(),
        }]);
    }

    pub(super) fn constructor(&self) -> SyncBackendConstructor {
        let object = self.clone();
        constructor(move |_| {
            let object: Arc<dyn SyncBackend> = Arc::new(object.clone());
            async move { Ok(object) }
        })
    }
}

impl SyncBackend for Object {
    fn connect(&self) -> BoxFuture<'static, Result<(), ConnectError>> {
        Box::pin(async { Ok(()) })
    }

    fn pull(&self, cursor: Option<PullCursor>, options: PullOptions) -> PullStream {
        let after = cursor.map_or(0, |cursor| cursor.event_sequence_number);
        let mut held = self.held();
        let log = held.log.iter().filter(|event| event.seq_num > after);
        let first = stream::iter([Ok(page(log.cloned().collect()))]);
        if !options.live {
            return first.boxed();
        }
        let (pull, pulled) = mpsc::unbounded_channel();
        held.pulls.push(pull);
        let next = stream::unfold(pulled, |mut pulled| async move {
            let events = pulled.recv().await?;
            Some((Ok(page(events)), pulled))
        });
        first.chain(next).boxed()
    }

    /// The object goes on with a push whose client has left.
    fn push(&self, batch: Vec<GlobalEvent>) -> BoxFuture<'static, Result<(), PushError>> {
        let object = self.clone();
        Box::pin(async move {
            let push = object.held().pushes.pop_front().unwrap_or(Push {
                after: 0,
                goes: Goes::Taken,
            });
            let (answer, answered) = oneshot::channel();
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_millis(push.after)).await;
                let taken = object.held().takes(batch, push.goes);
                let _ = answer.send(taken);
            });
            answered.await.unwrap_or(Err(offline().into()))
        })
    }

    fn ping(&self) -> BoxFuture<'static, Result<(), PingError>> {
        Box::pin(async { Ok(()) })
    }

    fn is_connected(&self) -> watch::Receiver<bool> {
        self.0.connected.subscribe()
    }

    fn metadata(&self) -> BackendMetadata {
        BackendMetadata {
            name: "test".to_string(),
            description: "the test's object".to_string(),
            extra: serde_json::Map::new(),
        }
    }

    fn supports(&self) -> Supports {
        Supports {
            pull_page_info_known: true,
            pull_live: true,
        }
    }
}
