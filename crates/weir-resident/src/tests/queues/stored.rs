//! Another writer's event wakes its thing's queue (resident-queues).

use super::*;

#[test]
fn a_submission_from_another_host() {
    with_object(|object, store, tasks| async move {
        let tool = Tool::on(&store, &tasks).await;
        another(&object, "a", "theirs-1", "", "counted");
        another(&object, "b", "theirs-2", "", "counted");
        let last = || tool.steps.count("b: stored theirs-2, held true") == 1;
        until(last, "the second event").await;
        tool.queues.idle().await;
        assert_eq!(tool.steps.count("a: stored theirs-1, held true"), 1);
        assert_eq!(tool.steps.seen().len(), 2);
    });
}

#[test]
fn an_event_of_this_host() {
    with_object(|object, store, tasks| async move {
        let tool = Tool::on(&store, &tasks).await;
        tool.ask("a", Ask::Count).await.unwrap();
        tool.ask("here", Ask::Count).await.unwrap();
        until(|| ordered(&object).len() == 2, "the order").await;
        // The follower reads this event after those two.
        another(&object, "b", "theirs-1", "", "counted");
        let last = || tool.steps.count("b: stored theirs-1, held true") == 1;
        until(last, "the other host's event").await;
        tool.queues.idle().await;
        let mut seen = tool.steps.seen();
        // The word of one thing comes beside the messages of the others.
        seen.sort();
        assert_eq!(
            seen,
            [
                "a: confirmed",
                "a: count",
                "b: stored theirs-1, held true",
                "here: confirmed",
                "here: count"
            ]
        );
    });
}
