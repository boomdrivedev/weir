//! The task that follows the store's log from the opening: it hands each
//! event of another writer to its thing's queue, and gives the tool's feeds
//! each event that stood.
//!
//! It wakes where the leader's sync state moves, and reads the events that
//! got their place in the order since the last look. The host's own events
//! that wait for their place keep their order, so the follower counts them:
//! the event with the count of the last one that it saw is that event,
//! whatever its number is by now. So it gives an event that stood at its
//! commit once, there, and not again as the cloud orders it.

use std::sync::Arc;

use livestore_core::SeqNum;
use livestore_sqlite::EventQuery;
use tokio::sync::watch;

use super::engine::{again_after, panicked, Engine};
use super::waiting::Why;
use super::{Confirm, Decide, Message};
use crate::settled::Ahead;
use crate::store::{Logged, OpenStore, PAGE};

/// An event of the store's log, and whether this host wrote it.
struct Written {
    event: Logged,
    own: bool,
}

/// How far the follower has read.
pub(super) struct Follower {
    states: watch::Receiver<livestore_core::SyncState>,
    /// The number of the last event with its place in the order that it read.
    placed: i64,
    /// How many of the host's own events got their place since the opening.
    own_placed: usize,
    /// How many of the host's own events it has seen since the opening, with
    /// their place or without, those that waited at the opening among them.
    own_seen: usize,
}

/// The tool's word on one event.
struct Known<D: Decide> {
    thing: D::Thing,
    event: D::Event,
    confirm: Confirm,
}

impl Follower {
    /// A follower from the store's last event on, or none where the store is
    /// shut.
    pub(super) fn start(store: &OpenStore) -> Option<Follower> {
        let mut states = store.states()?;
        states.borrow_and_update();
        let now = store.ahead()?;
        Some(Follower {
            states,
            placed: now.placed,
            own_placed: 0,
            own_seen: now.pending.len(),
        })
    }

    /// Follows the log until the queues stop or the store shuts.
    pub(super) async fn follow<D: Decide>(mut self, engine: Arc<Engine<D>>) {
        let _ends = Ends(engine.clone());
        let ending = engine.store.ending();
        let mut failures = 0;
        loop {
            // A change after this wakes the next wait.
            self.states.borrow_and_update();
            let looked = tokio::select! {
                biased;
                () = engine.tasks.token().cancelled() => return,
                () = ending.cancelled() => return,
                looked = self.look(&engine) => looked,
            };
            if let Err(words) = looked {
                failures += 1;
                let _waits = engine.waits.add(None, None, Why::Failed(words));
                if !engine.sleeps(again_after(failures)).await {
                    return;
                }
                continue;
            }
            failures = 0;
            tokio::select! {
                biased;
                () = engine.tasks.token().cancelled() => return,
                () = ending.cancelled() => return,
                moved = self.states.changed() => if moved.is_err() {
                    return;
                },
            }
        }
    }

    /// Reads each event since the last look, in the log's order: first those
    /// that got their place, and then the host's own that wait for it. It
    /// keeps its place after each, so that a look after a failure goes on
    /// where that one stopped.
    async fn look<D: Decide>(&mut self, engine: &Arc<Engine<D>>) -> Result<(), String> {
        let shut = || "the store is shut".to_string();
        let Ahead {
            placed, pending, ..
        } = engine.store.ahead().ok_or_else(shut)?;
        // Once the tables hold what the leader holds now, they hold these.
        engine.store.follows().await.map_err(|_| shut())?;
        while self.placed < placed {
            for written in page(engine, self.placed, placed).await? {
                let number = written.event.number;
                self.takes(engine, written).await?;
                self.placed = number;
            }
        }
        for (place, event) in pending.into_iter().enumerate() {
            let count = self.own_placed + place + 1;
            if count <= self.own_seen {
                continue;
            }
            let event = Logged {
                number: event.seq_num.global,
                name: event.name,
                args: event.args,
            };
            if let Some(known) = known(engine, event).await? {
                if known.confirm == Confirm::OnCommit {
                    engine.feeds(&known.thing, &known.event);
                }
            }
            self.own_seen = count;
        }
        Ok(())
    }

    /// Takes one event that has its place in the order.
    async fn takes<D: Decide>(
        &mut self,
        engine: &Arc<Engine<D>>,
        Written { event, own }: Written,
    ) -> Result<(), String> {
        let known = known(engine, event).await?;
        let count = self.own_placed + usize::from(own);
        if let Some(Known {
            thing,
            event,
            confirm,
        }) = known
        {
            let on_commit = own && confirm == Confirm::OnCommit;
            let stood = if on_commit {
                // The look that first saw it gave it.
                count > self.own_seen
            } else {
                engine.asks_applied(&thing, vec![event.clone()]).await?
            };
            if stood {
                engine.feeds(&thing, &event);
            }
            if !own {
                engine.message(&thing, Message::Stored(event));
            }
        }
        self.own_placed = count;
        self.own_seen = self.own_seen.max(count);
        Ok(())
    }
}

/// The tool's word on `event`, or none for an event of no thing.
async fn known<D: Decide>(
    engine: &Arc<Engine<D>>,
    event: Logged,
) -> Result<Option<Known<D>>, String> {
    let asked = engine.clone();
    engine
        .tasks
        .core_caught(move |_| {
            let (thing, event) = asked.records.stored(&event)?;
            let confirm = asked.records.confirm(&thing);
            Some(Known {
                thing,
                event,
                confirm,
            })
        })
        .await
        .map_err(|panic| panicked(&panic))
}

/// A page of the events of the store's log after the number `after` up to
/// `until`.
async fn page<D: Decide>(
    engine: &Arc<Engine<D>>,
    after: i64,
    until: i64,
) -> Result<Vec<Written>, String> {
    let asked = engine.clone();
    let read = engine
        .tasks
        .core_caught(move |_| {
            let store = &asked.store;
            store.reads_log(|db, _| {
                db.query_events(&EventQuery {
                    since: Some(SeqNum::new(after, 0, 0)),
                    until: Some(SeqNum::new(until, 0, 0)),
                    batch_size: Some(PAGE),
                    include_client_only: false,
                    ..EventQuery::default()
                })
            })
        })
        .await
        .map_err(|panic| panicked(&panic))?
        .ok_or("the store is shut")?
        .map_err(|error| error.to_string())?;
    if read.is_empty() {
        return Err(format!(
            "the store's log gave no event after the number {after}, and holds {until}"
        ));
    }
    let host = engine.store.client_id();
    Ok(read
        .into_iter()
        .map(|event| Written {
            own: event.client_id == host,
            event: Logged {
                number: event.seq_num.global,
                name: event.name,
                args: event.args,
            },
        })
        .collect())
}

/// Ends the tool's feeds as the follower ends, also where it is dropped.
struct Ends<D: Decide>(Arc<Engine<D>>);

impl<D: Decide> Drop for Ends<D> {
    fn drop(&mut self) {
        self.0.end_feeds();
    }
}
