//! The read of a store's log for a caller that follows it, one look at a
//! time, with no event left out and none given twice at one number
//! (each-resident-serves-its-stores-to-a-caller-on-the-host).
//!
//! The leader's log and its backend head lie in one database and change in
//! one transaction, so one look under the leader's database lock sees both
//! as of one moment. An event of this host that waits to go to the store's
//! object can get a later number, where the object holds another host's
//! event at its own. The follower keeps the leaf of each such event that
//! its caller holds, as the tree's crate makes it, and compares it once the
//! object's events reach its number. The cloud's log and this host's first
//! differ at a number that the object's events have reached, so the first
//! leaf that differs is where the numbering began again. LiveStore's own
//! count of its rebases gives two in a row one number, so it cannot tell.

use livestore_core::SeqNum;
use livestore_sqlite::{eventlog, EventQuery, LeaderDb};
use weir_tree::TreeHash;

use super::wire::{At, Event};
use crate::store::{OpenStore, PAGE};

/// Why a look gave nothing.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Unfollowed {
    /// The store is shut, or its shut has begun.
    Shut,
    /// The store's log does not read.
    Log,
    /// The caller's number is past the store's last event.
    PastEnd {
        /// The number of the store's last event.
        last: u64,
    },
}

/// The place of one caller in a store's log.
#[derive(Debug)]
pub(crate) struct Follower {
    /// The number of the last event that the caller holds.
    place: i64,
    /// Each event that the caller holds and that waited to go at the last
    /// look: its number and its leaf, in the log's order.
    waiting: Vec<(i64, TreeHash)>,
}

/// What one look found.
#[derive(Debug, PartialEq)]
pub(crate) struct Look {
    /// The number up to which what the caller holds still stands, where
    /// events after it were numbered again.
    pub(crate) renumbered: Option<u64>,
    /// The next events, at most a page.
    pub(crate) events: Vec<Event>,
    /// The store's last and settled number.
    pub(crate) at: At,
    /// Whether the caller now holds each event of the log.
    pub(crate) ended: bool,
}

/// A number of the log as a line gives it.
fn number(at: i64) -> u64 {
    u64::try_from(at).unwrap_or_default()
}

/// The last number of the log in `db` and its settled number. `synced`
/// says whether the store has a backend; with none, each number is final.
fn ends(db: &LeaderDb, synced: bool) -> Result<(i64, i64), livestore_sqlite::Error> {
    let last = eventlog::client_head(db.eventlog_conn())?.global;
    let settled = if synced {
        eventlog::backend_head(db.eventlog_conn())?
    } else {
        last
    };
    Ok((last, settled))
}

/// At most a page of the events of the log in `db` after `since`, up to
/// `until` where it is given.
fn page(
    db: &LeaderDb,
    since: i64,
    until: Option<i64>,
) -> Result<Vec<weir_tree::Event>, livestore_sqlite::Error> {
    let events = db.query_events(&EventQuery {
        since: Some(SeqNum::new(since, 0, 0)),
        until: until.map(|until| SeqNum::new(until, 0, 0)),
        batch_size: Some(PAGE),
        include_client_only: false,
        ..EventQuery::default()
    })?;
    Ok(events
        .into_iter()
        .map(|event| weir_tree::Event {
            number: number(event.seq_num.global),
            parent: number(event.parent_seq_num.global),
            name: event.name,
            args: event.args,
            client: event.client_id,
            session: event.session_id,
        })
        .collect())
}

/// The number and the leaf of each event of the log in `db` after `since`
/// up to `until`.
fn leaves(
    db: &LeaderDb,
    since: i64,
    until: i64,
) -> Result<Vec<(i64, TreeHash)>, livestore_sqlite::Error> {
    let mut leaves: Vec<(i64, TreeHash)> = Vec::new();
    loop {
        let from = leaves.last().map_or(since, |(at, _)| *at);
        let read = page(db, from, Some(until))?;
        let short = read.len() < PAGE;
        leaves.extend(read.iter().map(leaf_of));
        if short {
            return Ok(leaves);
        }
    }
}

/// The number and the leaf of `event`.
fn leaf_of(event: &weir_tree::Event) -> (i64, TreeHash) {
    let at = i64::try_from(event.number).unwrap_or(i64::MAX);
    (at, weir_tree::leaf(event))
}

impl Follower {
    /// A follower of `store` for a caller that holds its events up to
    /// `after`, or that asks only for those that come from now on. It reads
    /// the leaf of each event up to there that waits to go, so that the
    /// caller learns of a new number of an event that it read before it
    /// asked, or that lay in the log before it.
    pub(crate) fn start(store: &OpenStore, after: Option<u64>) -> Result<Follower, Unfollowed> {
        let read = |db: &LeaderDb, synced: bool| {
            let (last, settled) = ends(db, synced)?;
            let place = after.map_or(last, |after| i64::try_from(after).unwrap_or(i64::MAX));
            if place > last {
                return Ok(Err(Unfollowed::PastEnd { last: number(last) }));
            }
            Ok(Ok(Follower {
                place,
                waiting: leaves(db, settled, place)?,
            }))
        };
        looked(store.reads_log(read))?
    }

    /// The next look at the log of `store`.
    pub(crate) fn look(&mut self, store: &OpenStore) -> Result<Look, Unfollowed> {
        looked(store.reads_log(|db, synced| self.looks(db, synced)))
    }

    /// The next look, at the log in `db`.
    fn looks(&mut self, db: &LeaderDb, synced: bool) -> Result<Look, livestore_sqlite::Error> {
        let (last, settled) = ends(db, synced)?;
        let reached = self.waiting.partition_point(|(at, _)| *at <= settled);
        let mut renumbered = None;
        if let (Some((first, _)), Some((end, _))) =
            (self.waiting.first(), self.waiting[..reached].last())
        {
            let now = leaves(db, first - 1, *end)?;
            let differs = (0..reached).find(|at| now.get(*at) != self.waiting.get(*at));
            match differs {
                Some(at) => {
                    self.place = self.waiting[at].0 - 1;
                    renumbered = Some(number(self.place));
                    self.waiting.clear();
                }
                None => {
                    self.waiting.drain(..reached);
                }
            }
        }
        let read = page(db, self.place, None)?;
        let ended = read.len() < PAGE;
        if let Some(event) = read.last() {
            self.place = i64::try_from(event.number).unwrap_or(i64::MAX);
        }
        self.waiting.extend(
            read.iter()
                .filter(|event| event.number > number(settled))
                .map(leaf_of),
        );
        Ok(Look {
            renumbered,
            events: read
                .into_iter()
                .map(|event| Event {
                    number: event.number,
                    parent: event.parent,
                    name: event.name,
                    args: event.args,
                    client: event.client,
                    session: event.session,
                })
                .collect(),
            at: At {
                last: number(last),
                settled: number(settled),
            },
            ended,
        })
    }
}

/// What a read of the log gave, or why it gave nothing.
fn looked<T>(read: Option<Result<T, livestore_sqlite::Error>>) -> Result<T, Unfollowed> {
    match read {
        None => Err(Unfollowed::Shut),
        Some(Err(_)) => Err(Unfollowed::Log),
        Some(Ok(answer)) => Ok(answer),
    }
}
