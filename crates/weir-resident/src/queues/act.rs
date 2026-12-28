//! The run of an act beside its queue: its check where it is a retry, its
//! permit, its timeout, and its end, which goes back to the queue
//! (a-call-that-can-wait-never-holds-a-queue).

use std::future::Future;
use std::panic::AssertUnwindSafe;
use std::sync::Arc;
use std::time::Duration;

use futures::FutureExt;
use tokio::time::Instant;
use weir_bounded::{span, GRACE, KILLED_FOR};

use super::engine::{again_after, panicked, Engine, Key, Slot, Unread};
use super::probe::StopPoint;
use super::waiting::Why;
use super::{Act, Boxed, Checked, Decide, End, Permit, Running};
use crate::children::Halt;
use crate::tasks::{Panicked, Tasks};

/// How long a run has to return in once its halt is set, at its timeout or
/// at a stop: the time that a child has to end, from its first signal to the
/// last look at its group.
const RETURNS_WITHIN: Duration = GRACE.saturating_add(KILLED_FOR);

/// How a call to its timeout ended.
enum Bounded<T> {
    /// It answered.
    Done(T),
    /// It panicked, with these words.
    Panicked(String),
    /// Its timeout passed. It answered this in the time that it had to
    /// return in, and a part of it still runs or not.
    TimedOut {
        late: Option<T>,
        still_running: bool,
    },
}

impl<D: Decide> Engine<D> {
    /// Runs `act`, whose event stands and whose place is kept.
    pub(super) fn begin(self: &Arc<Self>, thing: &D::Thing, act: Act<D::Job>) {
        let (engine, thing, busy) = (self.clone(), thing.clone(), self.busy.token());
        self.spawn(async move {
            if let Some(end) = engine.runs(&thing, &act, true).await {
                engine.ended(&thing, act, end, false);
            }
            drop(busy);
        });
    }

    /// Checks `act`, and runs it where it did not happen. An act that is
    /// under way stays as it is.
    pub(super) fn retry(self: &Arc<Self>, thing: &D::Thing, act: Act<D::Job>, on_sync: bool) {
        let key = (thing.clone(), act.id().to_string());
        {
            let mut state = self.state();
            if state.acts.contains_key(&key) {
                return;
            }
            state.acts.insert(key.clone(), Slot::Begun);
        }
        let (engine, thing, busy) = (self.clone(), thing.clone(), self.busy.token());
        self.spawn(async move {
            engine.earlier_run_ends(&key).await;
            if on_sync && !engine.holds(&thing, &act).await {
                engine.state().acts.remove(&key);
                return;
            }
            let end = match engine.checks(&thing, &act).await {
                Some(Checked::Happened(outcome)) => Some(End::Done(outcome)),
                Some(Checked::Unknown(why)) => Some(End::Unknown(why)),
                Some(Checked::NotDone) => engine.runs(&thing, &act, true).await,
                None => None,
            };
            if let Some(end) = end {
                engine.ended(&thing, act, end, false);
            }
            drop(busy);
        });
    }

    /// Runs `act`, which changes nothing, or, where a read with its id runs,
    /// has it run once more after that one.
    pub(super) fn read(self: &Arc<Self>, thing: &D::Thing, act: Act<D::Job>) {
        let key = (thing.clone(), act.id().to_string());
        {
            let mut state = self.state();
            match state.acts.get_mut(&key) {
                Some(Slot::Read(again)) => {
                    *again = Some(act);
                    return;
                }
                Some(Slot::Begun) => return,
                None => state.acts.insert(key.clone(), Slot::Read(None)),
            };
        }
        let (engine, thing, busy) = (self.clone(), thing.clone(), self.busy.token());
        self.spawn(async move {
            let mut next = Some(act);
            while let Some(act) = next {
                let Some(end) = engine.runs(&thing, &act, false).await else {
                    return;
                };
                engine.ended(&thing, act, end, true);
                // Only news that came before this can have asked for one more.
                let mut state = engine.state();
                next = match state.acts.get_mut(&key) {
                    Some(Slot::Read(again)) => again.take(),
                    _ => None,
                };
                if next.is_none() {
                    state.acts.remove(&key);
                }
            }
            drop(busy);
        });
    }

    /// Returns once nothing of an earlier run of the act `key` still runs, or
    /// the queues stop.
    async fn earlier_run_ends(&self, key: &Key<D>) {
        let left = self.state().left.remove(key).unwrap_or_default();
        if left.iter().all(|tasks| tasks.running() == 0) {
            return;
        }
        let (thing, act) = key;
        let _waits = self.waits.add(Some(thing), Some(act), Why::EarlierRun);
        for tasks in left {
            tokio::select! {
                biased;
                () = self.tasks.token().cancelled() => return,
                () = tasks.ended() => {}
            }
        }
    }

    /// Whether the thing's state still holds `act` as begun with no recorded
    /// end, once all that the state rests on has its place in the order.
    async fn holds(self: &Arc<Self>, thing: &D::Thing, act: &Act<D::Job>) -> bool {
        let waits = self.waits.add(Some(thing), Some(act.id()), Why::Order);
        let mut failures = 0;
        while !self.stops() {
            let id = act.id().to_string();
            let looked = self
                .look(thing, None, Vec::new(), None, move |engine, state, _, _| {
                    let unfinished = engine.decide.unfinished(state);
                    Ok(unfinished.iter().any(|act| act.id() == id))
                })
                .await;
            match looked {
                Ok(looked) => match looked.rests.last() {
                    None => return looked.found,
                    Some((last, _)) => {
                        let settles = tokio::select! {
                            biased;
                            () = self.tasks.token().cancelled() => return false,
                            settles = self.store.settles(last) => settles,
                        };
                        if settles.is_err() {
                            return false;
                        }
                    }
                },
                Err(Unread::Stops) => return false,
                Err(Unread::Failed(_)) if self.store.ending().is_cancelled() => return false,
                Err(Unread::Failed(words)) => {
                    failures += 1;
                    waits.now_for(Why::Failed(words));
                    self.sleeps(again_after(failures)).await;
                }
            }
        }
        false
    }

    /// What the tool's check of `act` finds within the act's timeout, or none
    /// where the queues stop.
    async fn checks(
        self: &Arc<Self>,
        thing: &D::Thing,
        act: &Act<D::Job>,
    ) -> Option<Checked<D::Outcome>> {
        let checked = self
            .bounded(thing, act, None, |running| {
                self.acts.check(thing, act, running)
            })
            .await?;
        Some(match checked {
            Bounded::Done(checked) => checked,
            Bounded::Panicked(words) => Checked::Unknown(words),
            Bounded::TimedOut { .. } => Checked::Unknown(format!(
                "the check of whether it happened did not answer within {}",
                span(act.timeout())
            )),
        })
    }

    /// Runs `act` once its limit has room, and gives its end, or none where
    /// the queues stop, which leaves it with no recorded end.
    async fn runs(
        self: &Arc<Self>,
        thing: &D::Thing,
        act: &Act<D::Job>,
        begun: bool,
    ) -> Option<End<D::Outcome>> {
        let permit = match act.limit() {
            None => None,
            Some(name) => Some(self.permit(thing, act, name).await?),
        };
        if begun {
            self.probe.at(StopPoint::BeforeRun).await;
        }
        let ended = self
            .bounded(thing, act, permit, |running| {
                self.acts.run(thing, act, running)
            })
            .await?;
        Some(match ended {
            Bounded::Done(outcome) => End::Done(outcome),
            Bounded::Panicked(words) => End::Panicked(words),
            Bounded::TimedOut {
                late,
                still_running,
            } => End::TimedOut {
                after: act.timeout(),
                late,
                still_running,
            },
        })
    }

    /// A permit of the limit `name`, or none where the queues stop first.
    async fn permit(&self, thing: &D::Thing, act: &Act<D::Job>, name: &str) -> Option<Permit> {
        let limit = self.limits.get(name)?;
        let _waits = self
            .waits
            .add(Some(thing), Some(act.id()), Why::Limit(name.to_string()));
        tokio::select! {
            biased;
            () = self.tasks.token().cancelled() => None,
            permit = limit.permit() => Some(permit),
        }
    }

    /// Runs `call` to the act's timeout, counted from now, on tasks of its
    /// own. At the timeout, and at a stop of the queues, it sets the call's
    /// halt and gives it [`RETURNS_WITHIN`] to return in. Gives none at a
    /// stop.
    async fn bounded<'a, T>(
        &self,
        thing: &D::Thing,
        act: &Act<D::Job>,
        permit: Option<Permit>,
        call: impl FnOnce(Running) -> Boxed<'a, T>,
    ) -> Option<Bounded<T>> {
        if self.stops() {
            return None;
        }
        let tasks = self.tasks.scope();
        let halt = Halt::default();
        let running = Running {
            tasks: tasks.clone(),
            halt: halt.clone(),
            permit,
        };
        // The call begins inside, so that a panic as it begins is caught too.
        let mut run = Box::pin(AssertUnwindSafe(async move { call(running).await }).catch_unwind());
        let first = tokio::select! {
            biased;
            answer = &mut run => Some(answer),
            () = self.tasks.token().cancelled() => {
                halt.halt();
                let _ = tokio::time::timeout(RETURNS_WITHIN, &mut run).await;
                return None;
            }
            () = passes(act.timeout()) => None,
        };
        let ended = match first {
            Some(Ok(answer)) => return Some(Bounded::Done(answer)),
            Some(Err(payload)) => Bounded::Panicked(panicked(&Panicked::of(payload))),
            None => {
                halt.halt();
                tasks.token().cancel();
                let late = tokio::time::timeout(RETURNS_WITHIN, &mut run).await;
                // What does not return is dropped here. A core call goes on.
                drop(run);
                Bounded::TimedOut {
                    late: late.ok().and_then(Result::ok),
                    still_running: tasks.running() > 0,
                }
            }
        };
        self.keeps(thing, act, tasks);
        Some(ended)
    }

    /// Keeps `tasks`, where a part of an act that ended still runs on them,
    /// so that a retry of it waits for them.
    fn keeps(&self, thing: &D::Thing, act: &Act<D::Job>, tasks: Tasks) {
        let mut state = self.state();
        state.left.retain(|_, left| {
            left.retain(|tasks| tasks.running() > 0);
            !left.is_empty()
        });
        if tasks.running() > 0 {
            let key = (thing.clone(), act.id().to_string());
            state.left.entry(key).or_default().push(tasks);
        }
    }
}

/// Returns once `timeout` has passed on tokio's clock. One past the clock's
/// end never comes.
fn passes(timeout: Duration) -> impl Future<Output = ()> {
    let at = Instant::now().checked_add(timeout);
    async move {
        match at {
            Some(at) => tokio::time::sleep_until(at).await,
            None => std::future::pending().await,
        }
    }
}
