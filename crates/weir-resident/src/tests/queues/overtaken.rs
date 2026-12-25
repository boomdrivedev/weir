//! A decision that another writer overtook is made again (resident-queues).

use super::*;

#[test]
fn another_writers_event_comes_first() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let mut tool = Tool::on(&store, &tasks).await;
        let first = tool.answers("a", Ask::Count);
        let second = tool.answers("a", Ask::Begin(act("push-1")));
        until(|| tool.steps("a").len() == 2, "both decisions").await;
        another(&object, "a", "theirs-1", "", "counted");
        object.let_pushes_go(TOKEN);
        assert_eq!(answered(first).await.unwrap()[0].words, "2");
        assert_eq!(answered(second).await.unwrap().len(), 1);
        tool.run().await.done("pushed");
        tool.queues.idle().await;
        let mut seen = tool.steps.seen();
        seen.retain(|words| !words.contains("stored") && !words.contains("ended"));
        assert_eq!(
            seen,
            ["a: count", "a: begin push-1", "a: count", "a: begin push-1"]
        );
        assert!(tool.no_run(), "the act ran twice");
        assert_eq!(
            tool.steps("a"),
            [
                step("counted", "theirs"),
                step("counted", "2"),
                step("began", ""),
                step("ended", "pushed")
            ]
        );
    });
}

#[test]
fn another_writers_event_where_events_stand_on_commit() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let mut tool = Tool::on(&store, &tasks).await;
        tool.ask("here", Ask::Begin(act("push-1"))).await.unwrap();
        let run = tool.run().await;
        another(&object, "here", "theirs-1", "", "counted");
        object.let_pushes_go(TOKEN);
        until(|| ordered(&object).len() == 2, "the order").await;
        until(|| tool.steps("here").len() == 2, "both in the tables").await;
        run.done("pushed");
        let events = tool.ask("here", Ask::Count).await.unwrap();
        assert_eq!(events[0].words, "2");
        tool.queues.idle().await;
        assert!(tool.no_run(), "the act ran twice");
        assert_eq!(tool.steps.count("here: begin push-1"), 1);
    });
}
