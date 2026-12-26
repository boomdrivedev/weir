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
    /// The things and the ids whose events panic before they give their thing.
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
        let unknown = stored.as_ref().is_some_and(|(thing, step)| {
            let unknown = &self.0.lock().unwrap().unknown;
            unknown.contains(thing) || unknown.contains(&step.id)
        });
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
    opened_with(store, Broken::default(), tasks).await
}

async fn opened_with(store: &Arc<OpenStore>, broken: Broken, tasks: &Tasks) -> Opened {
    let steps = Steps::default();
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
        let confirmed = || tool.steps.count("here-x: confirmed");
        until(|| confirmed() > 0, "the word of its own events").await;
        tool.broken.mends("here-x");
        for id in ["x-1", &waits, &placed] {
            assert_eq!(tool.next().await, id);
        }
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
        until(
            || tool.steps.count("here-x: confirmed") == 1,
            "the word of its place",
        )
        .await;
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

/// A step of `thing` that no queue writes.
fn alone(thing: &str, id: &str, after: &str, kind: &str) -> Stepped {
    Stepped {
        id: id.to_string(),
        thing: thing.to_string(),
        after: after.to_string(),
        kind: kind.to_string(),
        act: String::new(),
        words: String::new(),
        request: String::new(),
    }
}

/// The first event names no thing and is tried at 7 and 15 seconds. The second
/// fails at 8, by `breaks`, and is tried at 9, when both read.
fn goes_in_order(breaks: fn(&Broken)) {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let mut tool = opened(&store, kit.tasks()).await;
        let began = Instant::now();
        tool.broken.unknown("x-1");
        let first = alone("x", "x-1", "", "counted");
        store.commit(vec![first.into()]).await.unwrap();
        tokio::time::sleep(Duration::from_secs(8)).await;
        breaks(&tool.broken);
        let second = alone("x", "x-2", "x-1", "counted");
        store.commit(vec![second.into()]).await.unwrap();
        until(|| tool.failed().len() == 2, "both waits").await;
        tokio::time::sleep(Duration::from_millis(500)).await;
        for name in ["x", "x-1", "x-2"] {
            tool.broken.mends(name);
        }
        assert_eq!(tool.next().await, "x-1");
        assert_eq!(tool.next().await, "x-2");
        assert_eq!(began.elapsed().as_secs(), 9);
        tool.queues.idle().await;
        assert_eq!(tool.queues.waiting(), []);
        assert!(tool.is_still().await, "an event came twice");
    });
}

#[test]
fn an_event_with_no_thing_before_one_that_does_not_read() {
    goes_in_order(|broken| broken.unread("x"));
}

#[test]
fn two_events_of_one_thing_that_name_none() {
    goes_in_order(|broken| broken.unknown("x-2"));
}

/// A second claim is refused for the first one's event, which waits, falls and
/// names no thing.
#[test]
fn a_refusal_that_rests_on_an_own_event_that_names_no_thing() {
    with_object(|object, store, tasks| async move {
        let tool = opened(&store, &tasks).await;
        let ask = |thing: &str| {
            let asked = tool.queues.request(thing.to_string(), new_id(), Ask::Claim);
            tokio::spawn(asked)
        };
        answered(ask("b")).await.unwrap();
        object.hold_pushes_of(TOKEN);
        tool.broken.unknown("x");
        let first = ask("x");
        until(|| steps(&store, "x").len() == 1, "the first decision").await;
        let fell = first_step(&store, "x");
        let second = ask("x");
        until(|| tool.steps.count("x: claim") == 2, "the second decision").await;
        assert_eq!(tool.steps.told.lock().unwrap().last(), Some(&vec![fell]));
        assert!(answered(ask("b")).await.is_err(), "another thing's refusal");
        tokio::time::sleep(HELD).await;
        assert!(!second.is_finished(), "the claim can still fall");
        another(&object, "x", "theirs-1", "", "counted");
        object.let_pushes_go(TOKEN);
        let claim = answered(first).await.unwrap().remove(0);
        let why = format!("x is claimed by {}", claim.id);
        let refused = Err(crate::queues::Unanswered::Refused(why));
        assert_eq!(answered(second).await, refused);
        assert_eq!(tool.steps.count("x: claim"), 4);
    });
}

/// An answer with no event rests on a claim from before the queues opened,
/// which falls, and nobody can tell its thing.
#[test]
fn an_answer_that_rests_on_an_earlier_event_that_names_no_thing() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let claimed = alone("x", "ours-1", "", "claimed");
        store.commit(vec![claimed.into()]).await.unwrap();
        let broken = Broken::default();
        broken.unknown("ours-1");
        let tool = opened_with(&store, broken, &tasks).await;
        let ask = |thing: &str, ask: Ask| {
            tokio::spawn(tool.queues.request(thing.to_string(), new_id(), ask))
        };
        let first = ask("x", Ask::Claimed);
        until(|| tool.steps.count("x: claim") == 1, "the decision").await;
        tokio::time::sleep(HELD).await;
        assert!(!first.is_finished(), "the claim can still fall");
        another(&object, "x", "theirs-1", "", "counted");
        object.let_pushes_go(TOKEN);
        let wrote = answered(first).await.unwrap();
        assert_eq!(wrote.len(), 1, "the claim fell, so it claims");
        assert_eq!(tool.steps.count("x: claim"), 2);
        answered(ask("x", Ask::Count)).await.unwrap();
        until(|| tool.queues.waiting().len() <= 1, "the rest").await;
        assert_eq!(
            steps(&store, "x"),
            [
                step("counted", "theirs"),
                step("claimed", ""),
                step("counted", "2")
            ]
        );
    });
}

/// The function holds off for its own event, on which the words then panic. It
/// is told of the event's place though the event never reads, and once.
#[test]
fn an_own_event_that_gets_its_place_and_names_no_thing() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let mut tool = opened(&store, &tasks).await;
        tool.broken.unknown("x");
        let asked = tool.queues.request("x".to_string(), new_id(), Ask::Count);
        let asked = tokio::spawn(asked);
        until(|| steps(&store, "x").len() == 1, "the decision").await;
        object.let_pushes_go(TOKEN);
        let wrote = answered(asked).await.unwrap().remove(0).id;
        let confirmed = |tool: &Opened| tool.steps.count("x: confirmed");
        until(|| confirmed(&tool) == 1, "the word of its place").await;
        assert_eq!(tool.steps.told.lock().unwrap().last(), Some(&vec![]));
        assert!(tool.is_still().await, "the event does not read");
        tool.broken.mends("x");
        assert_eq!(tool.next().await, wrote);
        assert!(tool.is_still().await, "an event came twice");
        assert_eq!(confirmed(&tool), 1, "the word came twice");
    });
}

/// The thing is aside for another host's event. The first own event names no
/// thing, before its place and after it, and the second waits behind the
/// other host's.
#[test]
fn own_events_whose_first_names_no_thing_past_its_place() {
    with_object(|object, store, tasks| async move {
        let mut tool = opened(&store, &tasks).await;
        tool.broken.unread("here-x");
        another(&object, "here-x", "x-1", "", "counted");
        until(|| tool.failed() == [unread("here-x")], "the wait").await;
        object.hold_pushes_of(TOKEN);
        tool.broken.unknown("here-x");
        let first = tool.counts("here-x").await;
        until(|| tool.failed().len() == 2, "the first own event").await;
        tool.broken.unknown(&first);
        tool.broken.0.lock().unwrap().unknown.remove("here-x");
        let second = tool.counts("here-x").await;
        let other = tool.counts("here-y").await;
        assert_eq!(tool.next().await, other, "the second own event is met");
        object.let_pushes_go(TOKEN);
        until(|| ordered(&object).len() == 4, "the order").await;
        until(
            || tool.steps.count("here-y: confirmed") == 1,
            "the look at the last",
        )
        .await;
        for name in ["here-x", &first] {
            tool.broken.mends(name);
        }
        for id in ["x-1", &first, &second] {
            assert_eq!(tool.next().await, id);
        }
        assert!(tool.is_still().await, "an event came twice");
    });
}
