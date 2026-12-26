//! One thing that does not read holds back no other (resident-queues).

use std::collections::BTreeSet;

use tokio::time::Instant;

use super::*;
use crate::kit::{self, Setup};
use crate::queues::{Feed, Why};

/// [`StepRecords`], but that the words on the events of some things fail.
#[derive(Clone, Default)]
struct Broken(Arc<Mutex<Breaks>>);

#[derive(Default)]
struct Breaks {
    /// The things whose events do not read.
    unread: BTreeSet<String>,
    /// The things whose events panic before they give their thing.
    unknown: BTreeSet<String>,
    /// When each event of a thing that does not read was tried.
    tried: Vec<(String, Instant)>,
}

impl Broken {
    /// Has the events of `thing` read from now on.
    fn mends(&self, thing: &str) {
        let mut breaks = self.0.lock().unwrap();
        breaks.unread.remove(thing);
        breaks.unknown.remove(thing);
    }

    fn unread(&self, thing: &str) {
        self.0.lock().unwrap().unread.insert(thing.to_string());
    }

    fn unknown(&self, thing: &str) {
        self.0.lock().unwrap().unknown.insert(thing.to_string());
    }

    /// How many milliseconds after `began` each try of `thing` came.
    fn tried(&self, thing: &str, began: Instant) -> Vec<u128> {
        let breaks = self.0.lock().unwrap();
        let of_thing = breaks.tried.iter().filter(|(of, _)| of == thing);
        of_thing
            .map(|(_, at)| at.duration_since(began).as_millis())
            .collect()
    }
}

impl Records<Steps> for Broken {
    fn things(&self, tables: &Tables) -> Result<Vec<String>, String> {
        StepRecords.things(tables)
    }

    fn state(&self, tables: &Tables, thing: &String) -> Result<State, String> {
        StepRecords.state(tables, thing)
    }

    fn event(&self, event: &Stepped) -> Result<EventInput, String> {
        StepRecords.event(event)
    }

    fn stored(&self, event: &Logged) -> Option<(String, Stepped)> {
        let stored = StepRecords.stored(event);
        let of = stored.as_ref().map(|(thing, _)| thing.clone());
        let unknown = of.is_some_and(|thing| self.0.lock().unwrap().unknown.contains(&thing));
        assert!(!unknown, "no such form");
        stored
    }

    fn confirm(&self, thing: &String) -> Confirm {
        StepRecords.confirm(thing)
    }

    fn applied(&self, tables: &Tables, of: &String, events: &[Stepped]) -> Result<bool, String> {
        let mut breaks = self.0.lock().unwrap();
        if breaks.unread.contains(of) {
            breaks.tried.push((of.clone(), Instant::now()));
            return Err(format!("{of} does not read"));
        }
        drop(breaks);
        StepRecords.applied(tables, of, events)
    }

    fn cause(&self, event: &Stepped) -> Option<String> {
        StepRecords.cause(event)
    }

    fn answered(
        &self,
        tables: &Tables,
        host: Option<&Tables>,
        thing: &String,
        id: &str,
    ) -> Result<Vec<Stepped>, String> {
        StepRecords.answered(tables, host, thing, id)
    }
}

/// Queues whose records are `broken`, on a store.
struct Opened {
    queues: Queues<Steps>,
    steps: Steps,
    broken: Broken,
    feed: Feed<Steps>,
}

async fn opened(store: &Arc<OpenStore>, tasks: &Tasks) -> Opened {
    let (steps, broken) = (Steps::default(), Broken::default());
    let hands = Hands {
        runs: mpsc::unbounded_channel().0,
        checks: mpsc::unbounded_channel().0,
    };
    let stores = Stores {
        store: store.clone(),
        host: None,
    };
    let queues = Queues::open(stores, steps.clone(), broken.clone(), hands, vec![], tasks)
        .await
        .expect("the queues open");
    let feed = queues.feed();
    Opened {
        queues,
        steps,
        broken,
        feed,
    }
}

impl Opened {
    /// The id of the next event of the feed.
    async fn next(&mut self) -> String {
        tokio::time::timeout(STEP, self.feed.next())
            .await
            .expect("the feed gives an event")
            .expect("the queues run")
            .event
            .id
    }

    /// Whether the feed gives nothing for [`HELD`].
    async fn is_still(&mut self) -> bool {
        let next = tokio::time::timeout(HELD, self.feed.next());
        next.await.is_err()
    }

    /// The things and the words of what failed and waits.
    fn failed(&self) -> Vec<(Option<String>, String)> {
        let waiting = self.queues.waiting().into_iter();
        waiting
            .filter_map(|waits| match waits.why {
                Why::Failed(words) => Some((waits.thing, words)),
                _ => None,
            })
            .collect()
    }

    /// Counts in `thing`, and gives the id of the event.
    async fn counts(&self, thing: &str) -> String {
        let asked = self.queues.request(thing.to_string(), new_id(), Ask::Count);
        asked.await.unwrap().remove(0).id
    }
}

/// How [`Opened::failed`] says that `thing` does not read.
fn unread(thing: &str) -> (Option<String>, String) {
    (Some(thing.to_string()), format!("{thing} does not read"))
}

#[test]
fn another_thing_while_one_does_not_read() {
    with_object(|object, store, tasks| async move {
        let mut tool = opened(&store, &tasks).await;
        tool.broken.unread("x");
        another(&object, "x", "x-1", "", "counted");
        another(&object, "y", "y-1", "", "counted");
        assert_eq!(tool.next().await, "y-1");
        another(&object, "x", "x-2", "x-1", "counted");
        another(&object, "x", "x-3", "x-2", "counted");
        another(&object, "y", "y-2", "y-1", "counted");
        assert_eq!(tool.next().await, "y-2");
        until(
            || tool.steps.count("y: stored y-2, held true") == 1,
            "the event of y",
        )
        .await;
        assert_eq!(tool.failed(), [unread("x")]);
        assert_eq!(tool.steps.count("x: stored x-1, held true"), 0);
        tool.broken.mends("x");
        for id in ["x-1", "x-2", "x-3"] {
            assert_eq!(tool.next().await, id);
        }
        another(&object, "x", "x-4", "x-3", "counted");
        assert_eq!(tool.next().await, "x-4");
        assert!(tool.is_still().await, "an event came twice");
        tool.queues.idle().await;
        assert_eq!(tool.queues.waiting(), []);
        let mut seen = tool.steps.seen();
        seen.retain(|words| words.starts_with("x: "));
        let stored = |id| format!("x: stored {id}, held true");
        assert_eq!(seen, ["x-1", "x-2", "x-3", "x-4"].map(stored));
    });
}

/// The host's own events of the thing come behind the one that failed too, and
/// the counts of the own events stay right.
#[test]
fn own_events_behind_one_that_does_not_read() {
    with_object(|object, store, tasks| async move {
        let mut tool = opened(&store, &tasks).await;
        tool.broken.unread("here-x");
        another(&object, "here-x", "x-1", "", "counted");
        until(|| tool.failed() == [unread("here-x")], "the wait").await;
        object.hold_pushes_of(TOKEN);
        let waits = tool.counts("here-x").await;
        let other = tool.counts("here-y").await;
        assert_eq!(tool.next().await, other, "the other thing's, at its commit");
        object.let_pushes_go(TOKEN);
        until(|| ordered(&object).len() == 3, "the order").await;
        let placed = tool.counts("here-x").await;
        let last = tool.counts("here-y").await;
        assert_eq!(tool.next().await, last);
        assert!(tool.is_still().await, "the thing is aside");
        tool.broken.mends("here-x");
        for id in ["x-1", &waits, &placed] {
            assert_eq!(tool.next().await, id);
        }
        let news = || tool.steps.count("here-x: news");
        until(|| news() > 0, "the news of its own events").await;
        let last = tool.counts("here-x").await;
        assert_eq!(tool.next().await, last);
        assert!(tool.is_still().await, "an event came twice");
        assert_eq!(tool.steps.count("here-x: stored x-1, held true"), 1);
    });
}

/// The words on the thing's own event panic while it waits for the order, and
/// after it got its place, so no thing is known to be aside.
#[test]
fn an_event_whose_thing_is_not_known() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let mut tool = opened(&store, &tasks).await;
        tool.broken.unknown("here-x");
        let first = tool.counts("here-x").await;
        let other = tool.counts("here-y").await;
        assert_eq!(tool.next().await, other);
        let waits = |tool: &Opened, number: i64| {
            let words = format!("the event {number} of the store's log names no thing");
            matches!(&tool.failed()[..], [(None, why)] if why.starts_with(&words))
        };
        assert!(waits(&tool, 1), "{:?}", tool.failed());
        // Another host's event moves its number.
        another(&object, "y", "y-1", "", "counted");
        object.let_pushes_go(TOKEN);
        assert_eq!(tool.next().await, "y-1");
        until(|| waits(&tool, 2), "one wait, with the event's place").await;
        tool.broken.mends("here-x");
        assert_eq!(tool.next().await, first);
        until(|| tool.steps.count("here-x: news") == 1, "the news").await;
        let last = tool.counts("here-x").await;
        assert_eq!(tool.next().await, last);
        assert!(tool.is_still().await, "an event came twice");
        assert_eq!(tool.queues.waiting(), []);
    });
}

/// The thing of the first event is not known, and a later event of the same
/// thing does not read. The first then goes before the later one.
#[test]
fn an_event_that_comes_to_name_a_thing_that_is_aside() {
    with_object(|object, store, tasks| async move {
        let mut tool = opened(&store, &tasks).await;
        tool.broken.unknown("x");
        another(&object, "x", "x-1", "", "counted");
        until(|| tool.failed().len() == 1, "the first wait").await;
        tool.broken.unread("x");
        tool.broken.0.lock().unwrap().unknown.clear();
        another(&object, "x", "x-2", "x-1", "counted");
        until(|| tool.failed() == [unread("x")], "one wait of the thing").await;
        tool.broken.mends("x");
        for id in ["x-1", "x-2"] {
            assert_eq!(tool.next().await, id);
        }
        assert!(tool.is_still().await, "an event came twice");
    });
}

#[test]
fn two_things_aside_at_once() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let mut tool = opened(&store, kit.tasks()).await;
        let began = Instant::now();
        tool.broken.unread("a");
        tool.broken.unread("b");
        let first = tool.counts("a").await;
        tokio::time::sleep(Duration::from_millis(500)).await;
        let second = tool.counts("b").await;
        let other = tool.counts("c").await;
        assert_eq!(tool.next().await, other);
        assert_eq!(tool.failed(), [unread("a"), unread("b")]);
        tokio::time::sleep(Duration::from_secs(4)).await;
        tool.broken.mends("b");
        assert_eq!(tool.next().await, second);
        assert_eq!(began.elapsed().as_millis(), 7500);
        assert_eq!(tool.broken.tried("a", began), [0, 1000, 3000, 7000]);
        assert_eq!(tool.broken.tried("b", began), [500, 1500, 3500]);
        assert_eq!(tool.failed(), [unread("a")]);
        tool.broken.mends("a");
        assert_eq!(tool.next().await, first);
        assert_eq!(began.elapsed().as_millis(), 15000);
        assert_eq!(tool.queues.waiting(), []);
    });
}

#[test]
fn a_store_that_shuts_while_a_thing_is_aside() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let tasks = kit.tasks().scope();
        let mut tool = opened(&store, &tasks).await;
        tool.broken.unread("a");
        tool.counts("a").await;
        until(|| tool.failed() == [unread("a")], "the wait").await;
        store.shut().await.unwrap();
        let ended = tokio::time::timeout(STEP, tool.feed.next()).await;
        assert!(ended.expect("the feed ends").is_none());
        tool.queues.idle().await;
        assert_eq!(tool.queues.waiting(), []);
        tasks.stop(STEP).await.expect("the queues end");
    });
}
