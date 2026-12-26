//! The wait until the events of an open store have their place in the order
//! of the store's object
//! (a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend).
//!
//! A commit is written on the host at once, and the cloud orders its events
//! later. Another host's event can come first, and then LiveStore takes the
//! host's events back, gives them later numbers and applies them again. The
//! leader's sync state lists the events that wait for their place, in order,
//! so an event has its place once the list no longer holds it. The wait knows
//! an event by its name and its arguments, as its number can change.

use livestore_core::{Event, SeqNum, SyncState};
use serde_json::Value;

use crate::store::{moved, OpenStore};
use crate::wait::Ended;

/// An event as the wait knows it: its name and its arguments.
pub(crate) type Known = (String, Value);

/// Whether `event` is the one that `known` names.
pub(crate) fn is(event: &Event, known: &Known) -> bool {
    event.name == known.0 && event.args == known.1
}

/// The leader's sync state at one moment.
pub(crate) struct Ahead {
    /// The place of its last event.
    pub(crate) head: SeqNum,
    /// The number of the last event that has its place: the last that the
    /// object ordered, or the last of the log for a store with no backend.
    pub(crate) placed: i64,
    /// Each event that waits for its place, in order, which a store with no
    /// backend has none of.
    pub(crate) pending: Vec<Event>,
}

impl Ahead {
    /// Whether the event `known` waits for its place.
    pub(crate) fn waits(&self, known: &Known) -> bool {
        self.pending.iter().any(|event| is(event, known))
    }

    /// Whether an event of another writer can have got its place between this
    /// moment and `later`. LiveStore then takes back each event that waited and
    /// applies it again after that one, so tables read between the two can lack
    /// some of them. Without such an event, those that got their place are the
    /// first that waited here.
    pub(crate) fn overtaken_by(&self, later: &Ahead) -> bool {
        let placed = usize::try_from(later.placed - self.placed).unwrap_or(usize::MAX);
        let Some(ordered) = self.pending.get(..placed) else {
            return true;
        };
        later.pending.first().is_some_and(|first| {
            (ordered.iter()).any(|event| event.name == first.name && event.args == first.args)
        })
    }
}

impl OpenStore {
    /// The leader's sync state now, or none once the store's shut has begun.
    pub(crate) fn ahead(&self) -> Option<Ahead> {
        let states = self.states()?;
        let state = states.borrow();
        Some(if self.syncs() {
            Ahead {
                head: state.local_head,
                placed: state.upstream_head.global,
                pending: state.pending.clone(),
            }
        } else {
            Ahead {
                head: state.local_head,
                placed: state.local_head.global,
                pending: Vec::new(),
            }
        })
    }

    /// Each event that the store's tables hold and that waits for its place at
    /// this call, those that the leader does not hold yet among them, or none
    /// once the store's shut has begun. A store with no backend has none.
    pub(crate) fn waiting(&self) -> Option<Vec<Event>> {
        if !self.syncs() {
            return Some(Vec::new());
        }
        // The session first, as an event goes from there to the leader.
        let session = self.store()?.sync_processor().sync_state().pending;
        let mut waiting = self.ahead()?.pending;
        let held = waiting.len();
        for event in session {
            let known = (event.name.clone(), event.args.clone());
            if !waiting[..held].iter().any(|other| is(other, &known)) {
                waiting.push(event);
            }
        }
        Some(waiting)
    }

    /// Returns once each event that the store holds at this call has its
    /// place in the order of the store's object, whatever its number is by
    /// then, and the tables that the tool reads have followed. On a store
    /// with no backend it returns at once.
    ///
    /// It waits for the last of those events, since the object takes them in
    /// their order. An event that comes during the wait does not hold it, but
    /// for one with the same name and the same arguments. It has no bound of
    /// its own, as the events can still get their place after any time: a
    /// caller with a limit drops it. Where the store shuts first, it ends
    /// with [`Ended::Shut`].
    pub async fn settled(&self) -> Result<(), Ended> {
        let last = {
            let states = self.states().ok_or(Ended::Shut)?;
            let state = states.borrow();
            let last = state.pending.last();
            last.map(|event| (event.name.clone(), event.args.clone()))
        };
        match last {
            Some(last) => self.settles(&last).await,
            None => self.follows().await,
        }
    }

    /// Whether the store has a backend, so that its events wait for their
    /// place in its order.
    pub(crate) fn syncs(&self) -> bool {
        !matches!(self.backend(), crate::sync::Backend::None)
    }

    /// Returns once no event that waits for its place is `known`, and the
    /// session has followed.
    pub(crate) async fn settles(&self, known: &Known) -> Result<(), Ended> {
        if self.syncs() {
            let mut states = self.states().ok_or(Ended::Shut)?;
            let waits = |state: &SyncState| state.pending.iter().any(|event| is(event, known));
            let ending = self.ending();
            let placed = tokio::select! {
                biased;
                () = ending.cancelled() => return Err(Ended::Shut),
                placed = states.wait_for(|state| !waits(state)) => placed.is_ok(),
            };
            // Where the leader is gone, no event gets its place any more, and
            // the store's shut ends the wait.
            if !placed {
                ending.cancelled().await;
                return Err(Ended::Shut);
            }
        }
        self.follows().await
    }

    /// Returns once the session, whose tables the tool reads, holds all that
    /// the leader holds at this call. The session follows in the process, so
    /// this waits for no network. The leader's head only ever moves on where
    /// it takes an event or numbers its waiting events again, so a session
    /// at that place has applied both.
    pub(crate) async fn follows(&self) -> Result<(), Ended> {
        let head = self.states().ok_or(Ended::Shut)?.borrow().local_head;
        let ending = self.ending();
        let mut moves = self.moves();
        loop {
            moves.borrow_and_update();
            if self.at(head)? {
                return Ok(());
            }
            tokio::select! {
                () = ending.cancelled() => return Err(Ended::Shut),
                () = moved(&mut moves) => {}
            }
        }
    }

    /// Whether the session holds events that the leader does not hold yet, as
    /// while a commit is under way or after one that was not held in time.
    pub(crate) fn session_waits(&self) -> Result<bool, Ended> {
        Ok(!self.session_ahead()?.is_empty())
    }

    /// The events that the session holds and the leader may not hold yet, in
    /// order. The leader takes them in this order.
    pub(crate) fn session_ahead(&self) -> Result<Vec<Event>, Ended> {
        let store = self.store().ok_or(Ended::Shut)?;
        Ok(store.sync_processor().sync_state().pending)
    }

    /// Whether the session holds the leader's events up to `head`.
    pub(crate) fn at(&self, head: SeqNum) -> Result<bool, Ended> {
        let store = self.store().ok_or(Ended::Shut)?;
        if store.is_shutdown() {
            return Err(Ended::Shut);
        }
        let session = store.sync_processor().sync_state().upstream_head;
        Ok(session.is_greater_than_or_equal(&head))
    }
}
