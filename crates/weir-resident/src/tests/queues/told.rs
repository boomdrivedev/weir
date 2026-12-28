//! The function is told which events of its thing wait for the order, and
//! that events of the thing's own host got their place (resident-queues).

use super::*;
use crate::kit::{self, Setup};
use crate::queues::Why;

/// What the function was told with each message, in their order.
fn told(tool: &Tool) -> Vec<(String, Vec<String>)> {
    let told = tool.steps.told.lock().unwrap().clone();
    tool.steps.seen().into_iter().zip(told).collect()
}

/// Two requests of `thing` are decided while the object holds the pushes, and
/// then the object takes them.
fn is_told_of(thing: &'static str) {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let tool = Tool::on(&store, &tasks).await;
        // An event of another thing is told to that thing alone.
        let other = tool.answers("b", Ask::Count);
        until(|| tool.steps("b").len() == 1, "the other decision").await;
        let first = tool.answers(thing, Ask::Count);
        until(|| tool.steps(thing).len() == 1, "the first decision").await;
        let waits = first_step(&store, thing);
        let second = tool.answers(thing, Ask::Claim);
        until(|| tool.steps(thing).len() == 2, "the second decision").await;
        let (count, claim) = (format!("{thing}: count"), format!("{thing}: claim"));
        assert_eq!(
            told(&tool)[1..],
            [(count, vec![]), (claim, vec![waits.clone()])]
        );
        object.let_pushes_go(TOKEN);
        for answer in [other, first, second] {
            answered(answer).await.unwrap();
        }
        let confirmed = format!("{thing}: confirmed");
        let last = || {
            let told = told(&tool);
            let last = told.iter().rfind(|(words, _)| *words == confirmed);
            last.is_some_and(|(_, waiting)| waiting.is_empty())
        };
        until(last, "the word with no event that waits").await;
        assert!(
            tool.steps.count(&confirmed) <= 2,
            "one for each event at most"
        );
    });
}

#[test]
fn events_that_wait_of_a_thing_on_sync() {
    is_told_of("a");
}

#[test]
fn events_that_wait_of_a_thing_on_commit() {
    is_told_of("here");
}

/// One event of `thing` gets its place.
fn is_confirmed_of(thing: &'static str) {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let tool = Tool::on(&store, &tasks).await;
        let asked = tool.answers(thing, Ask::Count);
        until(|| tool.steps(thing).len() == 1, "the decision").await;
        tokio::time::sleep(HELD).await;
        let (count, confirmed) = (format!("{thing}: count"), format!("{thing}: confirmed"));
        assert_eq!(told(&tool), [(count.clone(), vec![])], "it has no place");
        object.let_pushes_go(TOKEN);
        answered(asked).await.unwrap();
        until(|| tool.steps.count(&confirmed) == 1, "the word").await;
        tokio::time::sleep(HELD).await;
        assert_eq!(told(&tool), [(count, vec![]), (confirmed, vec![])]);
    });
}

#[test]
fn an_own_event_that_gets_its_place_of_a_thing_on_sync() {
    is_confirmed_of("a");
}

#[test]
fn an_own_event_that_gets_its_place_of_a_thing_on_commit() {
    is_confirmed_of("here");
}

#[test]
fn an_event_on_a_store_with_no_backend() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let tool = Tool::on(&store, kit.tasks()).await;
        for thing in ["a", "here"] {
            tool.ask(thing, Ask::Count).await.unwrap();
            tool.ask(thing, Ask::Count).await.unwrap();
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
        tool.queues.idle().await;
        let seen = ["a: count", "a: count", "here: count", "here: count"];
        assert_eq!(tool.steps.seen(), seen, "no event waited");
        assert!(told(&tool).iter().all(|(_, waiting)| waiting.is_empty()));
    });
}

/// Three events of one commit get their place together, and news from outside
/// comes beside them.
fn a_batch_of(thing: &'static str) {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let tool = Tool::on(&store, &tasks).await;
        let words = ["one", "two", "three"].map(str::to_string);
        let asked = tool.answers(thing, Ask::Say(words.to_vec()));
        until(|| tool.steps(thing).len() == 3, "the decision").await;
        tool.queues.news(thing.to_string());
        let (news, confirmed) = (format!("{thing}: news"), format!("{thing}: confirmed"));
        until(|| tool.steps.count(&news) == 1, "the news").await;
        assert_eq!(told(&tool)[1].1.len(), 3, "each still waits");
        assert_eq!(tool.steps.count(&confirmed), 0);
        object.let_pushes_go(TOKEN);
        assert_eq!(answered(asked).await.unwrap().len(), 3);
        until(|| tool.steps.count(&confirmed) > 0, "the word").await;
        tokio::time::sleep(HELD).await;
        assert_eq!(told(&tool)[2..], [(confirmed, vec![])]);
        assert_eq!(tool.steps.count(&news), 1, "news is of the outside alone");
    });
}

#[test]
fn a_batch_of_a_thing_on_sync() {
    a_batch_of("a");
}

#[test]
fn a_batch_of_a_thing_on_commit() {
    a_batch_of("here");
}

/// News that decided nothing waits for the event that its state held. Later
/// news that rests on the same event adds no second wait.
#[test]
fn news_that_waits_already() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let tool = Tool::on(&store, &tasks).await;
        let asked = tool.answers("a", Ask::Count);
        until(|| tool.steps("a").len() == 1, "the decision").await;
        for at in 1..=3 {
            tool.queues.news("a".to_string());
            until(|| tool.steps.count("a: news") == at, "the news").await;
        }
        tokio::time::sleep(HELD).await;
        let waiting = tool.queues.waiting();
        assert!(waiting.iter().all(|waits| waits.why == Why::Order));
        assert_eq!(waiting.len(), 2, "the request and one news: {waiting:?}");
        // The one that waits stands for the others where their event falls.
        another(&object, "a", "theirs-1", "", "counted");
        object.let_pushes_go(TOKEN);
        assert_eq!(answered(asked).await.unwrap()[0].words, "2");
        // Nothing else is news here: the host's own events are confirmed.
        until(|| tool.steps.count("a: news") == 4, "the kept news again").await;
        until(|| tool.queues.waiting().is_empty(), "the rest").await;
        assert_eq!(tool.steps.count("a: news"), 4, "the others are not kept");
    });
}
