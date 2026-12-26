//! The task that follows the store's log from the opening: it hands each
//! event of another writer to its thing's queue, and gives the tool's feeds
//! each event that stood.
//!
//! It wakes where the leader's sync state moves, and reads the events that
//! got their place in the order since the last look. The host's own events
//! that wait for their place keep their order, so the follower counts them:
//! the event with the count of the last one that it saw is that event,
//! whatever its number is by now. So it gives an event that stood at its
//! commit once, there, and not again as the cloud orders it. Each thing whose
//! own events got their place in one look is told so once.
//!
//! Where the tool's words on an event fail, the follower keeps the event's
//! thing aside, with its later events behind that one, tries it again on its
//! own, and goes on with every other thing. Where the words panic before they
//! give the thing, it keeps the event alone aside.

use std::collections::VecDeque;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;

use livestore_core::SeqNum;
use livestore_sqlite::EventQuery;
use tokio::sync::watch;
use tokio::time::Instant;

use super::engine::{again_after, panicked, Engine, Token};
use super::waiting::{Waited, Why};
use super::{Confirm, Decide, Message};
use crate::settled::Ahead;
use crate::store::{Logged, OpenStore, PAGE};
use crate::tasks::Panicked;

/// An event of the store's log, and whether this host wrote it.
struct Written {
    event: Logged,
    own: bool,
}

/// An event that the follower hands on, or keeps until it can.
struct Met {
    event: Logged,
    /// Its place among all that the follower met.
    at: u64,
    /// Its count among the host's own events since the opening, or none for
    /// another writer's.
    own: Option<usize>,
    /// Whether it has its place in the order.
    placed: bool,
    /// Whether no look met it before, so that one that stands at its commit is
    /// still to be given to the feeds.
    new: bool,
    /// Whether its thing is told that it got its place.
    told: bool,
}

/// The tool's words on one event.
struct Known<D: Decide> {
    thing: D::Thing,
    event: D::Event,
    /// Whether the feeds get it.
    stood: bool,
}

/// Why the tool's words on one event failed, and its thing, where they gave
/// it before.
struct Unknown<D: Decide> {
    thing: Option<D::Thing>,
    words: String,
}

/// The events that wait until the first of them reads.
struct Aside<D: Decide> {
    /// Their thing, or none for one event whose thing is not known.
    thing: Option<D::Thing>,
    events: VecDeque<Met>,
    failures: u32,
    /// When the first is tried again.
    again: Instant,
    waits: Waited<D::Thing>,
    _busy: Token,
}

/// How far the follower has read.
pub(super) struct Follower<D: Decide> {
    states: watch::Receiver<livestore_core::SyncState>,
    /// The number of the last event with its place in the order that it read.
    placed: i64,
    /// How many of the host's own events got their place since the opening.
    own_placed: usize,
    /// How many of the host's own events it has seen since the opening, with
    /// their place or without, those that waited at the opening among them.
    own_seen: usize,
    /// How many events it met, one that it met before its place and with it
    /// counted twice.
    met: u64,
    /// The things whose own events got their place in this look, each once.
    confirmed: Vec<D::Thing>,
    /// What it keeps aside, each thing once.
    aside: Vec<Aside<D>>,
}

impl<D: Decide> Follower<D> {
    /// A follower from the store's last event on, or none where the store is
    /// shut.
    pub(super) fn start(store: &OpenStore) -> Option<Follower<D>> {
        let mut states = store.states()?;
        states.borrow_and_update();
        let now = store.ahead()?;
        Some(Follower {
            states,
            placed: now.placed,
            own_placed: 0,
            own_seen: now.pending.len(),
            met: 0,
            confirmed: Vec::new(),
            aside: Vec::new(),
        })
    }

    /// Follows the log until the queues stop or the store shuts.
    pub(super) async fn follow(mut self, engine: Arc<Engine<D>>) {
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
            // Also of a look that failed, which goes on after these.
            for thing in self.confirmed.drain(..) {
                engine.message(&thing, Message::EventsConfirmed);
            }
            if let Err(words) = looked {
                failures += 1;
                let _waits = engine.waits.add(None, None, Why::Failed(words));
                if !engine.sleeps(again_after(failures)).await {
                    return;
                }
                continue;
            }
            failures = 0;
            let again = self.aside.iter().map(|aside| aside.again).min();
            tokio::select! {
                biased;
                () = engine.tasks.token().cancelled() => return,
                () = ending.cancelled() => return,
                moved = self.states.changed() => if moved.is_err() {
                    return;
                },
                () = comes(again) => {}
            }
        }
    }

    /// Reads each event since the last look, in the log's order: first those
    /// that got their place, and then the host's own that wait for it. Then it
    /// tries again what is aside and due. It keeps its place after each event,
    /// so that a look after a failure goes on where that one stopped. Fails
    /// only with what concerns every thing.
    async fn look(&mut self, engine: &Arc<Engine<D>>) -> Result<(), String> {
        let Ahead {
            placed, pending, ..
        } = engine.store.ahead().ok_or_else(shut)?;
        // Once the tables hold what the leader holds now, they hold these.
        engine.store.follows().await.map_err(|_| shut())?;
        while self.placed < placed {
            for Written { event, own } in page(engine, self.placed, placed).await? {
                let number = event.number;
                let count = self.own_placed + usize::from(own);
                // Where the look that first met it could not tell its thing,
                // nobody was given it, and this meeting stands for that one.
                let unread = |aside: &Aside<D>| {
                    own && aside.thing.is_none()
                        && (aside.events.iter()).any(|met| !met.placed && met.own == Some(count))
                };
                let unread = self.aside.iter().position(unread);
                let replaced = unread.and_then(|unread| self.aside[unread].events.front());
                let met = Met {
                    event,
                    at: replaced.map_or(self.met, |met| met.at),
                    own: own.then_some(count),
                    placed: true,
                    new: count > self.own_seen || unread.is_some(),
                    told: false,
                };
                let known = own.then(|| (met.event.name.clone(), met.event.args.clone()));
                self.takes(engine, met).await?;
                if let Some(unread) = unread {
                    self.aside.remove(unread);
                }
                if let Some(known) = known {
                    engine.state().waits_no_more(&known);
                }
                self.own_placed = count;
                self.own_seen = self.own_seen.max(count);
                self.placed = number;
            }
        }
        for (place, event) in pending.into_iter().enumerate() {
            let count = self.own_placed + place + 1;
            if count <= self.own_seen {
                continue;
            }
            let met = Met {
                event: Logged {
                    number: event.seq_num.global,
                    name: event.name,
                    args: event.args,
                },
                at: self.met,
                own: Some(count),
                placed: false,
                new: true,
                told: false,
            };
            self.takes(engine, met).await?;
            self.own_seen = count;
        }
        let now = Instant::now();
        while let Some(due) = self.aside.iter().position(|aside| aside.again <= now) {
            self.tries(engine, due).await?;
        }
        Ok(())
    }

    /// Hands on `met`, the newest event, or keeps it where its thing is aside
    /// or it does not read. The thing of an own event that got its place is
    /// told so all the same, as the function may hold off for it.
    async fn takes(&mut self, engine: &Arc<Engine<D>>, mut met: Met) -> Result<(), String> {
        let known = known(engine, &met).await?;
        self.met += 1;
        let thing = match &known {
            Ok(None) => return Ok(()),
            Ok(Some(known)) => Some(known.thing.clone()),
            Err(unknown) => unknown.thing.clone(),
        };
        if met.own.is_some() && met.placed {
            let wrote = || {
                let event = (met.event.name.clone(), met.event.args.clone());
                let written = engine.state().written(&event);
                written.map(|(thing, _)| thing)
            };
            if let Some(thing) = thing.clone().or_else(wrote) {
                self.confirms(engine, thing);
                met.told = true;
            }
        }
        if let Some(aside) = self.of(thing.as_ref()) {
            let events = &mut self.aside[aside].events;
            let place = events.partition_point(|other| other.at < met.at);
            events.insert(place, met);
            return Ok(());
        }
        match known {
            Ok(known) => self.hands(engine, &met, known),
            Err(Unknown { thing, words }) => self.aside.push(Aside {
                waits: engine
                    .waits
                    .add(thing.as_ref(), None, why(thing.is_some(), &met, words)),
                thing,
                events: VecDeque::from([met]),
                failures: 1,
                again: Instant::now() + again_after(1),
                _busy: engine.busy.token(),
            }),
        }
        Ok(())
    }

    /// Has `thing` told as the look ends that events of it got their place.
    fn confirms(&mut self, engine: &Engine<D>, thing: D::Thing) {
        // With no backend no event ever waited.
        if engine.store.syncs() && !self.confirmed.contains(&thing) {
            self.confirmed.push(thing);
        }
    }

    /// Where `thing` is aside.
    fn of(&self, thing: Option<&D::Thing>) -> Option<usize> {
        let thing = thing?;
        self.aside
            .iter()
            .position(|aside| aside.thing.as_ref() == Some(thing))
    }

    /// Tries the events at the place `due` of what is aside again, in their
    /// order, until none is left or one fails. Before it hands one on, it tries
    /// each earlier event that names no thing yet, so that of two events that
    /// read by now the first goes first.
    async fn tries(&mut self, engine: &Arc<Engine<D>>, mut due: usize) -> Result<(), String> {
        while let Some(met) = self.aside[due].events.front() {
            let known = known(engine, met).await?;
            let thing = match &known {
                Ok(known) => known.as_ref().map(|known| &known.thing),
                Err(unknown) => unknown.thing.as_ref(),
            };
            // An event whose thing was not known goes among those of its thing.
            if self.aside[due].thing.is_none() {
                if let Some(of) = self.of(thing) {
                    let events = std::mem::take(&mut self.aside[due].events);
                    let behind = &mut self.aside[of].events;
                    for met in events {
                        let place = behind.partition_point(|other| other.at < met.at);
                        behind.insert(place, met);
                    }
                    break;
                }
            }
            if let Ok(Some(Known { thing, .. })) = &known {
                if self.brings_earlier(engine, &mut due, thing).await? {
                    continue;
                }
            }
            let aside = &mut self.aside[due];
            match known {
                Ok(known) => {
                    aside.failures = 0;
                    if let Some(met) = aside.events.pop_front() {
                        self.hands(engine, &met, known);
                    }
                }
                Err(Unknown { thing, words }) => {
                    aside.failures += 1;
                    aside.again = Instant::now() + again_after(aside.failures);
                    if aside.thing.is_none() && thing.is_some() {
                        aside.waits = (engine.waits).add(thing.as_ref(), None, Why::Failed(words));
                        aside.thing = thing;
                    } else if let Some(met) = aside.events.front() {
                        aside.waits.now_for(why(aside.thing.is_some(), met, words));
                    }
                    return Ok(());
                }
            }
        }
        self.aside.remove(due);
        Ok(())
    }

    /// Tries each event that is aside with no thing and that came before the
    /// first of those at `due`, which is of `thing`, and puts each that names
    /// `thing` among those. Says whether there was one. Any other stays as it
    /// is, until its own next try.
    async fn brings_earlier(
        &mut self,
        engine: &Arc<Engine<D>>,
        due: &mut usize,
        thing: &D::Thing,
    ) -> Result<bool, String> {
        let first = self.aside[*due].events.front().map(|met| met.at);
        let (mut brought, mut at) = (VecDeque::new(), 0);
        while let Some(aside) = self.aside.get(at) {
            let earlier = (aside.events.front())
                .filter(|met| at != *due && aside.thing.is_none() && Some(met.at) < first);
            let names = match earlier {
                None => false,
                Some(met) => match known(engine, met).await? {
                    Ok(known) => known.is_some_and(|known| known.thing == *thing),
                    Err(unknown) => unknown.thing.as_ref() == Some(thing),
                },
            };
            if !names {
                at += 1;
                continue;
            }
            brought.extend(self.aside.remove(at).events);
            if at < *due {
                *due -= 1;
            }
        }
        if brought.is_empty() {
            return Ok(false);
        }
        let aside = &mut self.aside[*due];
        if aside.thing.is_none() {
            let words = "an earlier event of it is read first".to_string();
            aside.waits = (engine.waits).add(Some(thing), None, Why::Failed(words));
            aside.thing = Some(thing.clone());
        }
        aside.events.extend(brought);
        (aside.events.make_contiguous()).sort_by_key(|met| met.at);
        Ok(true)
    }

    /// Hands on `met`, of which the tool said `known`: to the feeds where it
    /// stood, and another writer's to its thing's queue. The thing of one of
    /// the host's own that has its place is told so, where nobody knew it
    /// before. An event of no thing is nobody's.
    fn hands(&mut self, engine: &Arc<Engine<D>>, met: &Met, known: Option<Known<D>>) {
        let Some(Known {
            thing,
            event,
            stood,
        }) = known
        else {
            return;
        };
        if stood {
            engine.feeds(&thing, &event);
        }
        if !met.placed {
            return;
        }
        if met.own.is_none() {
            engine.message(&thing, Message::Stored(event));
        } else if !met.told {
            self.confirms(engine, thing);
        }
    }
}

/// The words of a look at a store that is shut.
fn shut() -> String {
    "the store is shut".to_string()
}

/// Returns at `again`, or never where there is none.
async fn comes(again: Option<Instant>) {
    match again {
        Some(again) => tokio::time::sleep_until(again).await,
        None => std::future::pending().await,
    }
}

/// Why `met` waits, as the tool's words on it failed with `words`. Where its
/// thing is not `known`, the event's own number says which it is.
fn why(known: bool, met: &Met, words: String) -> Why {
    Why::Failed(if known {
        words
    } else {
        format!(
            "the event {} of the store's log names no thing: {words}",
            met.event.number
        )
    })
}

/// The tool's words on `met`, none for an event of no thing, or why they
/// failed. Fails itself where the store is shut.
async fn known<D: Decide>(
    engine: &Arc<Engine<D>>,
    met: &Met,
) -> Result<Result<Option<Known<D>>, Unknown<D>>, String> {
    let asked = engine.clone();
    let (logged, own, placed, new) = (met.event.clone(), met.own.is_some(), met.placed, met.new);
    let known = engine
        .tasks
        .core_caught(move |_| {
            let tables = asked.store.tables().ok_or_else(shut)?;
            let records = &asked.records;
            let Some((thing, event)) = records.stored(&logged) else {
                return Ok(Ok(None));
            };
            let stood = catch_unwind(AssertUnwindSafe(|| {
                if own && records.confirm(&thing) == Confirm::OnCommit {
                    // The look that first met it gave it.
                    return Ok(new);
                }
                Ok(placed && records.applied(&tables, &thing, std::slice::from_ref(&event))?)
            }))
            .unwrap_or_else(|payload| Err(panicked(&Panicked::of(payload))));
            Ok(match stood {
                Ok(stood) => Ok(Some(Known {
                    thing,
                    event,
                    stood,
                })),
                Err(words) => Err(Unknown {
                    thing: Some(thing),
                    words,
                }),
            })
        })
        .await;
    known.unwrap_or_else(|panic| {
        Ok(Err(Unknown {
            thing: None,
            words: panicked(&panic),
        }))
    })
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
        .ok_or_else(shut)?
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
