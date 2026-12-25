//! The wait until what a turn wrote, or rests on, stands. It runs beside the
//! thing's queue, so the queue takes its next message meanwhile
//! (a-call-that-can-wait-never-holds-a-queue).

use std::sync::Arc;

use super::engine::{again_after, panicked, Engine, Queued};
use super::waiting::{Waited, Why};
use super::{Decide, Decision, Step};
use crate::settled::Known;

/// A turn that is done but for its answer and its acts.
pub(super) struct Turned<D: Decide> {
    pub(super) queued: Queued<D>,
    /// The function's decision, or its refusal.
    pub(super) answer: Result<Decision<D>, D::Refusal>,
    /// Its events in the thing's store.
    pub(super) events: Vec<D::Event>,
    /// The last of them, as the store knows it.
    pub(super) last: Option<Known>,
    /// Whether the thing's events stand only on sync, on a store that syncs.
    pub(super) on_sync: bool,
    /// The events that the state held and that waited for their place.
    pub(super) rests: Vec<(Known, D::Event)>,
    /// Its places on the list of what waits.
    pub(super) waits: Vec<Waited<D::Thing>>,
}

impl<D: Decide> Turned<D> {
    /// What must stand before its answer: the last event as the store knows
    /// it, and each one that the tables must have applied. A turn that wrote
    /// asks for its own events alone, as each names the write that it was
    /// decided on.
    pub(super) fn rests_on(&self) -> Option<(Known, Vec<D::Event>)> {
        if !self.on_sync {
            return None;
        }
        match (&self.last, self.rests.last()) {
            (Some(last), _) => Some((last.clone(), self.events.clone())),
            (None, Some((last, _))) => Some((
                last.clone(),
                self.rests.iter().map(|(_, event)| event.clone()).collect(),
            )),
            (None, None) => None,
        }
    }
}

impl<D: Decide> Engine<D> {
    /// Concludes `turned`, at once where all that it rests on stands, and else
    /// once it does, after each earlier turn of its thing that waits.
    pub(super) fn confirm(self: &Arc<Self>, thing: &D::Thing, mut turned: Turned<D>) {
        if turned.rests_on().is_none() {
            return self.conclude(thing, turned);
        }
        let act = turned.queued.act().map(|act| act.id());
        let mut waits = vec![self.waits.add(Some(thing), act, Why::Order)];
        if let Ok(decision) = &turned.answer {
            for step in decision.steps() {
                if let Step::Begin(_, act) | Step::Retry(act) | Step::Read(act) = step {
                    waits.push(self.waits.add(Some(thing), Some(act.id()), Why::Order));
                }
            }
        }
        turned.waits = waits;
        let mut state = self.state();
        if let Some(turns) = state.unconfirmed.get_mut(thing) {
            turns.push_back(turned);
            return;
        }
        state
            .unconfirmed
            .insert(thing.clone(), [turned].into_iter().collect());
        drop(state);
        self.spawn(self.clone().confirms(thing.clone()));
    }

    /// The task that concludes the turns of one thing that wait, in their
    /// order, or puts each whose events fell back into the queue.
    async fn confirms(self: Arc<Self>, thing: D::Thing) {
        let mut failures = 0;
        loop {
            let rests_on = {
                let mut state = self.state();
                let first = state
                    .unconfirmed
                    .get(&thing)
                    .and_then(|turns| turns.front());
                match first.and_then(Turned::rests_on) {
                    Some(rests_on) => rests_on,
                    None => {
                        state.unconfirmed.remove(&thing);
                        return;
                    }
                }
            };
            let applied = tokio::select! {
                biased;
                () = self.tasks.token().cancelled() => None,
                applied = self.applied(&thing, rests_on) => applied,
            };
            let stands = match applied {
                Some(Ok(stands)) => stands,
                Some(Err(words)) => {
                    failures += 1;
                    self.first_failed(&thing, &words);
                    if self.sleeps(again_after(failures)).await {
                        continue;
                    }
                    self.leaves(&thing);
                    return;
                }
                // The queues stop, or the store is shut: nobody is answered.
                None => {
                    self.leaves(&thing);
                    return;
                }
            };
            failures = 0;
            let mut state = self.state();
            let turns = state.unconfirmed.get_mut(&thing);
            let Some(mut turned) = turns.and_then(|turns| turns.pop_front()) else {
                return;
            };
            turned.waits.clear();
            if stands {
                state.moved(&thing);
                drop(state);
                self.conclude(&thing, turned);
                continue;
            }
            if let Ok(decision) = &turned.answer {
                state.release(&thing, decision);
            }
            // Under the same lock, so the thing's queue finds the message
            // among the turns that wait or in its inbox, and never in neither.
            self.enqueue_in(state, &thing, turned.queued);
        }
    }

    /// Whether the tables applied `events`, once the last of them, `last`, has
    /// its place, or none where the store shut first.
    async fn applied(
        self: &Arc<Self>,
        thing: &D::Thing,
        (last, events): (Known, Vec<D::Event>),
    ) -> Option<Result<bool, String>> {
        self.store.settles(&last).await.ok()?;
        Some(self.asks_applied(thing, events).await)
    }

    /// Whether the tables applied `events` of `thing`, as the tool says.
    pub(super) async fn asks_applied(
        self: &Arc<Self>,
        thing: &D::Thing,
        events: Vec<D::Event>,
    ) -> Result<bool, String> {
        let (engine, thing) = (self.clone(), thing.clone());
        self.tasks
            .core_caught(move |_| {
                let tables = engine.store.tables().ok_or("the store is shut")?;
                engine.records.applied(&tables, &thing, &events)
            })
            .await
            .map_err(|panic| panicked(&panic))?
    }

    /// Says of the first turn of `thing` that waits that it is asked again,
    /// as the tool's answer failed with `words`.
    fn first_failed(&self, thing: &D::Thing, words: &str) {
        let state = self.state();
        let first = state.unconfirmed.get(thing).and_then(|turns| turns.front());
        for waits in first.iter().flat_map(|turned| &turned.waits) {
            waits.now_for(Why::Failed(words.to_string()));
        }
    }

    /// Drops each turn of `thing` that waits, whose callers then hear that
    /// the queues stop.
    fn leaves(&self, thing: &D::Thing) {
        let left = {
            let mut state = self.state();
            state.moved(thing);
            state.unconfirmed.remove(thing)
        };
        drop(left);
    }
}
