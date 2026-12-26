//! An act with no recorded end is handed back to the function, and never
//! run unasked (resident-queues).

use super::*;
use crate::kit::{self, Setup};
use crate::queues::Unanswered;
use crate::store::Fault;

#[test]
fn acts_of_two_things_after_a_restart() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let mut tool = Tool::on(&store, kit.tasks()).await;
        tool.ask("a", Ask::Begin(act("push-1"))).await.unwrap();
        tool.ask("b", Ask::Begin(act("push-2"))).await.unwrap();
        let _runs = (tool.run().await, tool.run().await);
        tool.stop().await;
        let mut tool = Tool::on(&store, kit.tasks()).await;
        tool.queues.idle().await;
        assert_eq!(tool.steps.count("a: push-1 unfinished"), 1);
        assert_eq!(tool.steps.count("b: push-2 unfinished"), 1);
        assert_eq!(tool.steps.seen().len(), 4, "those and the news of each");
        assert!(tool.no_run(), "an act ran unasked");
    });
}

#[test]
fn a_thing_that_a_host_takes_over() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let mut tool = Tool::on(&store, kit.tasks()).await;
        tool.ask("here-a", Ask::Begin(act("push-1"))).await.unwrap();
        let _run = tool.run().await;
        let other = Stepped {
            id: "theirs-1".to_string(),
            thing: "here-a".to_string(),
            after: String::new(),
            kind: "began".to_string(),
            act: "push-2".to_string(),
            words: String::new(),
            request: String::new(),
        };
        store.commit(vec![other.into()]).await.unwrap();
        tool.queues.recover("here-a".into());
        // A later message comes after each act that is handed back.
        tool.ask("here-a", Ask::Count).await.unwrap();
        assert_eq!(
            tool.steps.seen(),
            [
                "here-a: begin push-1",
                "here-a: push-2 unfinished",
                "here-a: count"
            ]
        );
    });
}

#[test]
fn a_commit_whose_write_is_unknown() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let mut tool = Tool::on(&store, kit.tasks()).await;
        *store.fault.lock().unwrap() = Some(Fault::Unheld);
        let failed = tool.ask("a", Ask::Begin(act("push-1"))).await;
        *store.fault.lock().unwrap() = None;
        assert!(matches!(failed, Err(Unanswered::Failed(_))), "{failed:?}");
        assert_eq!(tool.steps("a"), [step("began", "")]);
        tool.queues.idle().await;
        assert_eq!(
            tool.steps.seen(),
            ["a: begin push-1", "a: push-1 unfinished"]
        );
        assert!(tool.no_run(), "the act ran unasked");
    });
}

#[test]
fn news_at_a_start() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let mut tool = Tool::on(&store, kit.tasks()).await;
        tool.ask("a", Ask::Begin(act("push-1"))).await.unwrap();
        tool.ask("b", Ask::Count).await.unwrap();
        let _run = tool.run().await;
        tool.stop().await;
        let tool = Tool::on(&store, kit.tasks()).await;
        tool.queues.idle().await;
        let of = |thing: &str| {
            let mut seen = tool.steps.seen();
            seen.retain(|words| words.starts_with(thing));
            seen
        };
        assert_eq!(of("a"), ["a: push-1 unfinished", "a: news"]);
        assert_eq!(of("b"), ["b: news"]);
    });
}

/// The start finds no act unfinished, on a state whose end of `push-1` still
/// waits for the order. Another host's event then overtakes that end.
#[test]
fn an_end_that_falls_after_a_restart() {
    with_object(|object, store, tasks| async move {
        let step = |id: &str, after: &str, kind: &str| Stepped {
            id: id.to_string(),
            thing: "a".to_string(),
            after: after.to_string(),
            kind: kind.to_string(),
            act: "push-1".to_string(),
            words: String::new(),
            request: String::new(),
        };
        store
            .commit(vec![step("began-1", "", "began").into()])
            .await
            .unwrap();
        until(|| ordered(&object).len() == 1, "the begin's place").await;
        store.settled().await.unwrap();
        object.hold_pushes_of(TOKEN);
        let end = step("ended-1", "began-1", "ended");
        store.commit(vec![end.into()]).await.unwrap();
        let steps = Steps {
            retries: true,
            ..Steps::default()
        };
        let mut tool = Tool::of(&store, steps, &tasks).await;
        until(|| tool.steps.count("a: news") == 1, "the start's news").await;
        assert_eq!(tool.steps.seen(), ["a: news"]);
        another(&object, "a", "theirs-1", "began-1", "counted");
        object.let_pushes_go(TOKEN);
        let checking = tokio::time::timeout(STEP, tool.check()).await;
        let checking = checking.expect("the act is handed back");
        assert_eq!(checking.act, "push-1");
        let _ = checking.reply.send(Checked::Happened("pushed".to_string()));
        until(|| tool.steps("a").len() == 3, "the act's end").await;
        tool.queues.idle().await;
        assert_eq!(tool.steps("a")[2], ("ended".into(), "pushed".into()));
        assert_eq!(tool.steps.count("a: push-1 unfinished"), 1);
        assert!(tool.no_run(), "the act ran again");
        // It is handed back before every later message.
        assert_eq!(tool.steps.seen()[1], "a: push-1 unfinished");
    });
}
