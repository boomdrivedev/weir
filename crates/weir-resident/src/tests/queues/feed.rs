//! A tool has one feed of the events that stood (resident-queues).

use super::*;
use crate::kit::{self, Setup};
use crate::queues::Feed;

/// The thing, the kind and the words of the next event of `feed`.
async fn next(feed: &mut Feed<Steps>) -> (String, String, String) {
    let stood = tokio::time::timeout(STEP, feed.next())
        .await
        .expect("the feed gives an event")
        .expect("the queues run");
    (stood.thing, stood.event.kind, stood.event.words)
}

/// `thing`, a count and `words`, as [`next`] gives an event.
fn counted(thing: &str, words: &str) -> (String, String, String) {
    let of = |text: &str| text.to_string();
    (of(thing), of("counted"), of(words))
}

#[test]
fn events_of_two_writers() {
    with_object(|object, store, tasks| async move {
        let tool = Tool::on(&store, &tasks).await;
        let mut feed = tool.queues.feed();
        let ours = tool.ask("a", Ask::Count).await.unwrap().remove(0);
        another(&object, "a", "theirs-1", &ours.id, "counted");
        assert_eq!(next(&mut feed).await, counted("a", "1"));
        assert_eq!(next(&mut feed).await, counted("a", "theirs"));
        tool.ask("a", Ask::Count).await.unwrap();
        assert_eq!(next(&mut feed).await, counted("a", "3"), "each comes once");
    });
}

#[test]
fn an_event_that_has_not_stood() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let tool = Tool::on(&store, &tasks).await;
        let mut feed = tool.queues.feed();
        let first = tool.answers("a", Ask::Count);
        until(|| tool.steps("a").len() == 1, "the decision").await;
        assert!(
            tokio::time::timeout(HELD, feed.next()).await.is_err(),
            "the event can still fall"
        );
        another(&object, "a", "theirs-1", "", "counted");
        object.let_pushes_go(TOKEN);
        answered(first).await.unwrap();
        assert_eq!(next(&mut feed).await, counted("a", "theirs"));
        assert_eq!(next(&mut feed).await, counted("a", "2"));
        tool.ask("a", Ask::Count).await.unwrap();
        assert_eq!(next(&mut feed).await, counted("a", "3"));
    });
}

#[test]
fn an_event_that_stands_on_commit() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let tool = Tool::on(&store, &tasks).await;
        let mut feed = tool.queues.feed();
        tool.ask("here", Ask::Count).await.unwrap();
        assert_eq!(next(&mut feed).await, counted("here", "1"));
        assert!(ordered(&object).is_empty());
        another(&object, "here", "theirs-1", "", "counted");
        object.let_pushes_go(TOKEN);
        until(|| ordered(&object).len() == 2, "the order").await;
        assert_eq!(next(&mut feed).await, counted("here", "theirs"));
        tool.ask("here", Ask::Count).await.unwrap();
        assert_eq!(next(&mut feed).await, counted("here", "3"));
    });
}

#[test]
fn a_feed_on_a_store_with_no_backend() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let tool = Tool::on(&store, kit.tasks()).await;
        let mut feed = tool.queues.feed();
        for thing in ["a", "here"] {
            tool.ask(thing, Ask::Count).await.unwrap();
            assert_eq!(next(&mut feed).await, counted(thing, "1"));
        }
        tool.stop().await;
        assert!(feed.next().await.is_none(), "it ends with the queues");
    });
}
