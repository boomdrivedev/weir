//! A retry checks first whether the act happened, and no act runs twice at
//! one time (resident-queues).

use super::*;
use crate::kit::{self, Setup};
use crate::queues::Why;

/// A tool whose function retries, on `store`.
async fn retrier(store: &Arc<OpenStore>, tasks: &Tasks) -> Tool {
    let steps = Steps {
        retries: true,
        ..Steps::default()
    };
    Tool::of(store, steps, tasks).await
}

/// A tool whose function retries, opened on a store that holds each of
/// `acts` of the thing `a` as unfinished.
async fn after_a_restart(kit: &Kit, acts: &[&str]) -> Tool {
    let store = kits(kit).await;
    let tool = Tool::on(&store, kit.tasks()).await;
    for id in acts {
        tool.ask("a", Ask::Begin(act(id))).await.unwrap();
    }
    tool.stop().await;
    retrier(&store, kit.tasks()).await
}

#[test]
fn an_act_that_happened() {
    kit::run(Setup::default(), |kit| async move {
        let mut tool = after_a_restart(&kit, &["push-1"]).await;
        let check = tool.check().await;
        assert_eq!(check.act, "push-1");
        check
            .reply
            .send(Checked::Happened("pushed".to_string()))
            .unwrap();
        tool.queues.idle().await;
        assert!(tool.no_run(), "the act ran again");
        assert_eq!(tool.steps.count("a: push-1 ended: pushed"), 1);
        assert_eq!(tool.steps("a").last(), Some(&step("ended", "pushed")));
    });
}

#[test]
fn an_act_that_did_not_happen() {
    kit::run(Setup::default(), |kit| async move {
        let mut tool = after_a_restart(&kit, &["push-1"]).await;
        let check = tool.check().await;
        assert!(tool.no_run(), "the act ran before its check answered");
        check.reply.send(Checked::NotDone).unwrap();
        tool.run().await.done("pushed");
        tool.queues.idle().await;
        assert!(tool.no_run(), "the act ran twice");
        assert_eq!(tool.steps("a").last(), Some(&step("ended", "pushed")));
    });
}

#[test]
fn an_act_that_cannot_be_checked() {
    kit::run(Setup::default(), |kit| async move {
        let mut tool = after_a_restart(&kit, &["push-1", "push-2"]).await;
        let mut held = Vec::new();
        for _ in 0..2 {
            let check = tool.check().await;
            if check.act == "push-1" {
                let why = "the service does not say".to_string();
                check.reply.send(Checked::Unknown(why)).unwrap();
            } else {
                held.push(check);
            }
        }
        tool.queues.idle().await;
        assert!(tool.no_run(), "an act ran");
        let first = "a: push-1 ended: unknown: the service does not say";
        assert_eq!(tool.steps.count(first), 1);
        let second =
            "a: push-2 ended: unknown: the check of whether it happened did not answer within 30s";
        assert_eq!(tool.steps.count(second), 1, "{:?}", tool.steps.seen());
    });
}

#[test]
fn a_retry_while_a_part_still_runs() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let mut tool = retrier(&store, kit.tasks()).await;
        tool.ask("a", Ask::Begin(act("push-1"))).await.unwrap();
        let run = tool.run().await;
        // A task stands for a core call that ignores its halt.
        let (ends, ended) = oneshot::channel::<()>();
        run.tasks.spawn(|_| async move {
            let _ = ended.await;
        });
        tokio::time::sleep(Duration::from_secs(120)).await;
        assert!(tool.checks.try_recv().is_err(), "the check began");
        let waiting = tool.queues.waiting();
        assert_eq!(waiting.len(), 1, "{waiting:?}");
        assert_eq!(waiting[0].why, Why::EarlierRun);
        drop(ends);
        tool.check().await.reply.send(Checked::NotDone).unwrap();
        tool.run().await.done("pushed");
        tool.queues.idle().await;
        assert_eq!(tool.steps("a").last(), Some(&step("ended", "pushed")));
    });
}

#[test]
fn a_retry_of_an_act_that_runs() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let mut tool = Tool::on(&store, kit.tasks()).await;
        tool.ask("a", Ask::Begin(act("push-1"))).await.unwrap();
        let run = tool.run().await;
        tool.ask("a", Ask::Retry(act("push-1"))).await.unwrap();
        tokio::time::sleep(Duration::from_secs(1)).await;
        assert!(tool.checks.try_recv().is_err(), "the act is checked");
        assert!(tool.no_run(), "the act runs twice");
        run.done("pushed");
        tool.queues.idle().await;
        assert_eq!(
            tool.steps("a"),
            [
                step("began", ""),
                step("asked", "retry"),
                step("ended", "pushed")
            ]
        );
    });
}
