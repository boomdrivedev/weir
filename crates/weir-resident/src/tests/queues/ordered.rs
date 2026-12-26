//! A tool says for each thing when its events stand (resident-queues).

use super::*;
use crate::kit::{self, Setup};
use crate::queues::Why;

#[test]
fn events_that_stand_on_commit() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let mut tool = Tool::on(&store, &tasks).await;
        tool.ask("here", Ask::Begin(act("push-1"))).await.unwrap();
        assert_eq!(tool.run().await.act, "push-1");
        assert!(object.log().is_empty());
    });
}

#[test]
fn events_that_stand_on_sync() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let mut tool = Tool::on(&store, &tasks).await;
        let first = tool.answers("a", Ask::Begin(act("push-1")));
        let second = tool.answers("a", Ask::Count);
        until(|| tool.steps("a").len() == 2, "both decisions").await;
        tokio::time::sleep(HELD).await;
        assert!(!first.is_finished() && !second.is_finished());
        assert!(tool.no_run(), "the act runs before its event stands");
        let waiting = tool.queues.waiting();
        assert!(!waiting.is_empty() && waiting.iter().all(|waits| waits.why == Why::Order));
        assert!(waiting
            .iter()
            .any(|waits| waits.act.as_deref() == Some("push-1")));
        object.let_pushes_go(TOKEN);
        assert_eq!(answered(first).await.unwrap().len(), 1);
        assert_eq!(answered(second).await.unwrap()[0].words, "1");
        assert_eq!(tool.run().await.act, "push-1");
        assert_eq!(object.log().len(), 2);
        // The word that the first has its place can wait for the second's.
        until(|| tool.queues.waiting().is_empty(), "the rest").await;
    });
}

#[test]
fn two_sorts_of_thing_in_one_store() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let mut tool = Tool::on(&store, &tasks).await;
        let first = tool.answers("a", Ask::Begin(act("push-1")));
        until(|| tool.steps("a").len() == 1, "the first decision").await;
        tool.ask("here", Ask::Begin(act("push-2"))).await.unwrap();
        assert_eq!(tool.run().await.act, "push-2");
        tokio::time::sleep(HELD).await;
        assert!(!first.is_finished());
        assert!(tool.no_run(), "the act runs before its event stands");
        object.let_pushes_go(TOKEN);
        answered(first).await.unwrap();
        assert_eq!(tool.run().await.act, "push-1");
    });
}

#[test]
fn a_store_with_no_backend() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let mut tool = Tool::on(&store, kit.tasks()).await;
        for (thing, id) in [("a", "push-1"), ("here", "push-2")] {
            tool.ask(thing, Ask::Begin(act(id))).await.unwrap();
            tool.run().await.done("pushed");
        }
        tool.queues.idle().await;
        assert_eq!(tool.steps("a"), tool.steps("here"));
    });
}

#[test]
fn a_retry_waits_for_the_order() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let tool = Tool::on(&store, &tasks).await;
        let begins = tool.answers("a", Ask::Begin(act("push-1")));
        until(|| tool.steps("a").len() == 1, "the decision").await;
        tool.stop().await;
        assert!(answered(begins).await.is_err(), "nobody hears a yes");
        let steps = Steps {
            retries: true,
            ..Steps::default()
        };
        let mut tool = Tool::of(&store, steps, &tasks).await;
        until(
            || tool.steps.count("a: push-1 unfinished") == 1,
            "the act handed back",
        )
        .await;
        tokio::time::sleep(HELD).await;
        assert!(tool.checks.try_recv().is_err(), "the check began");
        object.let_pushes_go(TOKEN);
        assert_eq!(tool.check().await.act, "push-1");
    });
}
