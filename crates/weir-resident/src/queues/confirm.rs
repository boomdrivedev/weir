//! The wait until what a turn wrote, or rests on, stands. It runs beside the
//! thing's queue, so the queue takes its next message meanwhile
//! (a-call-that-can-wait-never-holds-a-queue).

use std::sync::Arc;

use super::engine::{again_after, panicked, Engine, Queued};
use super::waiting::{Waited, Why};
use super::{Decide, Decision, Step, Unanswered};
use crate::settled::Known;

/// A turn that is done but for its answer and its acts.
pub(super) struct Turned<D: Decide> {
    pub(super) queued: Queued<D>,
    /// The function's decision, its refusal, or the words of weir's own
    /// refusal of a decision that begins an act which is begun already.
    pub(super) answer: Result<Decision<D>, Unanswered<D::Refusal>>,
    /// Its events in the thing's store.
    pub(super) events: Vec<D::Event>,
    /// The last of them, as the store knows it.
    pub(super) last: Option<Known>,
    /// Whether the thing's events stand only on sync, on a store that syncs.
    pub(super) on_sync: bool,
    /// The events that the state held and that waited for their place.
    pub(super) rests: Vec<Rest<D>>,
    /// Its places on the list of what waits.
    pub(super) waits: Vec<Waited<D::Thing>>,
}

/// An event that waits for its place and that a turn's state held, as the
/// store knows it, and the tool's own event of it. There is none of one whose
/// thing nobody can tell, which can be any thing's.
pub(super) type Rest<D> = (Known, Option<<D as Decide>::Event>);

/// What must stand before the answer of a turn.
pub(super) struct RestsOn<D: Decide> {
    /// The last event, as the store knows it.
    last: Known,
    /// Each one that the tables must have applied.
    pub(super) events: Vec<D::Event>,
    /// Each one of which nobody can tell whether the tables applied it. Once
    /// they have their place the turn is made again, on what the order left.
    pub(super) untold: Vec<Known>,
}

impl<D: Decide> Turned<D> {
    /// What must stand before its answer. A turn that wrote asks for its own
    /// events alone, as each names the write that it was decided on.
    pub(super) fn rests_on(&self) -> Option<RestsOn<D>> {
        if !self.on_sync {
            return None;
        }
        match (&self.last, self.rests.last()) {
            (Some(last), _) => Some(RestsOn {
                last: last.clone(),
                events: self.events.clone(),
                untold: Vec::new(),
            }),
            (None, Some((last, _))) => Some(RestsOn {
                last: last.clone(),
                events: (self.rests.iter())
                    .filter_map(|(_, event)| event.clone())
                    .collect(),
                untold: (self.rests.iter())
                    .filter(|(_, event)| event.is_none())
                    .map(|(known, _)| known.clone())
                    .collect(),
            }),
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
        if self.state().holds_wake(thing, &turned) {
            return;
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
        let first = self.state().puts_on(thing, turned);
        if first {
            self.spawn(self.clone().confirms(thing.clone()));
        }
    }

    /// The task that concludes the turns of one thing that wait, in their
    /// order, or puts each whose events fell back into the queue.
    async fn confirms(self: Arc<Self>, thing: D::Thing) {
        let mut failures = 0;
        loop {
            let rests_on = {
                let mut state = self.state();
                match state.first_on(&thing).and_then(Turned::rests_on) {
                    Some(rests_on) => rests_on,
                    None => {
                        state.takes_all_off(&thing);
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
                // The queues stop, or the store is shut.
                None => {
                    self.leaves(&thing);
                    return;
                }
            };
            failures = 0;
            let mut state = self.state();
            let Some(mut turned) = state.takes_off(&thing, 1).pop_front() else {
                continue;
            };
            turned.waits.clear();
            if stands {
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

    /// Whether all that a turn rests on stands, once the last of it has its
    /// place, or none where the store shut first. What nobody can tell of does
    /// not.
    async fn applied(
        self: &Arc<Self>,
        thing: &D::Thing,
        rests_on: RestsOn<D>,
    ) -> Option<Result<bool, String>> {
        self.store.settles(&rests_on.last).await.ok()?;
        if !rests_on.untold.is_empty() {
            return Some(Ok(false));
        }
        Some(self.asks_applied(thing, rests_on.events).await)
    }

    /// Whether the tables applied `events` of `thing`, as the tool says.
    async fn asks_applied(
        self: &Arc<Self>,
        thing: &D::Thing,
        events: Vec<D::Event>,
    ) -> Result<bool, String> {
        let (engine, thing) = (self.clone(), thing.clone());
        let applied = self.tasks.core_caught(move |_| {
            let tables = engine.store.tables().ok_or_else(|| engine.shut())?;
            engine.records.applied(&tables, &thing, &events)
        });
        tokio::select! {
            biased;
            applied = applied => applied.map_err(|panic| panicked(&panic))?,
            // Acts can hold each thread for long.
            () = self.store.closes() => Err(self.shut()),
        }
    }

    /// Says of the first turn of `thing` that waits that it is asked again,
    /// as the tool's answer failed with `words`.
    fn first_failed(&self, thing: &D::Thing, words: &str) {
        let state = self.state();
        for waits in state
            .first_on(thing)
            .iter()
            .flat_map(|turned| &turned.waits)
        {
            waits.now_for(Why::Failed(words.to_string()));
        }
    }

    /// Drops each turn of `thing` that waits, whose callers then hear that
    /// the queues stop, or why the store is closed where LiveStore shut it by
    /// itself.
    fn leaves(&self, thing: &D::Thing) {
        // Dropped once the lock is free.
        let left = self.state().takes_all_off(thing);
        if self.store.closed().is_some() && !self.stops() {
            for mut turned in left {
                (turned.queued).answer(Err(Unanswered::Failed(self.shut())));
            }
        }
    }
}
