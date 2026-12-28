//! An act runs beside its queue, each end of one comes back to it, and none
//! begins twice (resident-queues).

use super::*;
use crate::kit::{self, Setup};
use crate::queues::Unanswered;

#[test]
fn a_request_during_a_slow_act() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let mut tool = Tool::on(&store, kit.tasks()).await;
        tool.ask("a", Ask::Begin(act("push-1"))).await.unwrap();
        let run = tool.run().await;
        tokio::time::sleep(Duration::from_secs(1)).await;
        tool.ask("a", Ask::Count).await.unwrap();
        assert_eq!(tool.steps("a"), [step("began", ""), step("counted", "1")]);
        tokio::time::sleep(Duration::from_secs(19)).await;
        run.done("pushed");
        tool.queues.idle().await;
        assert_eq!(tool.steps("a").last(), Some(&step("ended", "pushed")));
    });
}

#[test]
fn a_run_that_fails() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let mut tool = Tool::on(&store, kit.tasks()).await;
        tool.ask("a", Ask::Begin(act("push-1"))).await.unwrap();
        tool.run().await.done("refused");
        tool.queues.idle().await;
        tool.ask("a", Ask::Begin(act("push-2"))).await.unwrap();
        tool.run().await.panic("no route");
        tool.queues.idle().await;
        assert_eq!(tool.steps.count("a: push-1 ended: refused"), 1);
        assert_eq!(tool.steps.count("a: push-2 ended: panicked: no route"), 1);
    });
}

#[test]
fn a_withdrawal_before_the_end() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let mut tool = Tool::on(&store, kit.tasks()).await;
        tool.ask("a", Ask::Begin(act("push-1"))).await.unwrap();
        let run = tool.run().await;
        tool.ask("a", Ask::Withdraw).await.unwrap();
        run.done("the branch moved");
        tool.queues.idle().await;
        assert_eq!(
            tool.steps("a"),
            [
                step("began", ""),
                step("withdrew", ""),
                step("ended", "the branch moved")
            ]
        );
    });
}

#[test]
fn a_second_begin_of_one_act() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let mut tool = Tool::on(&store, kit.tasks()).await;
        tool.ask("a", Ask::Begin(act("push-1"))).await.unwrap();
        let _run = tool.run().await;
        let failed = tool.ask("a", Ask::Begin(act("push-1"))).await;
        let Err(Unanswered::Failed(words)) = failed else {
            panic!("the act began twice");
        };
        assert!(words.contains("`push-1`"), "{words}");
        assert!(words.contains("its end did not stand"), "{words}");
        assert_eq!(tool.steps("a"), [step("began", "")]);
        assert!(tool.no_run(), "the act runs twice");
        // Nor where it is unfinished and does not run.
        tool.stop().await;
        let mut tool = Tool::on(&store, kit.tasks()).await;
        let failed = tool.ask("a", Ask::Begin(act("push-1"))).await;
        assert!(matches!(failed, Err(Unanswered::Failed(_))));
        assert!(tool.no_run(), "the act runs twice");
    });
}
