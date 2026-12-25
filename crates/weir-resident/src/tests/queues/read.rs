//! A read changes nothing and needs no event (resident-queues).

use super::*;
use crate::kit::{self, Setup};
use crate::queues::Unanswered;
use crate::store::Fault;

/// A tool whose function answers news with a read, on `store`.
async fn reader(store: &Arc<OpenStore>, tasks: &Tasks) -> Tool {
    let steps = Steps {
        reads: true,
        ..Steps::default()
    };
    Tool::of(store, steps, tasks).await
}

#[test]
fn a_fact_read_from_outside() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let mut tool = reader(&store, kit.tasks()).await;
        tool.queues.news("a".into());
        tool.run().await.done("the branch is at 4");
        tool.queues.idle().await;
        assert_eq!(tool.steps("a"), [step("fact", "the branch is at 4")]);
        assert_eq!(store.head().unwrap().size, 1);
    });
}

#[test]
fn a_change_during_a_read() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let mut tool = reader(&store, kit.tasks()).await;
        tool.queues.news("a".into());
        let first = tool.run().await;
        for at in 2..=4 {
            tool.queues.news("a".into());
            until(|| tool.steps.count("a: news") == at, "the news").await;
        }
        assert!(tool.no_run(), "two reads run at one time");
        first.done("4");
        tool.run().await.done("5");
        tool.queues.idle().await;
        assert!(tool.no_run(), "a third read ran");
        assert_eq!(tool.steps("a"), [step("fact", "4"), step("fact", "5")]);
    });
}

/// No event begins a read, and a repeat of the request would start none, so
/// the thing gets news.
#[test]
fn a_read_whose_write_is_unknown() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let mut tool = reader(&store, kit.tasks()).await;
        *store.fault.lock().unwrap() = Some(Fault::Unheld);
        let failed = tool.ask("a", Ask::Read(act("read"))).await;
        *store.fault.lock().unwrap() = None;
        assert!(matches!(failed, Err(Unanswered::Failed(_))), "{failed:?}");
        let run = tokio::time::timeout(STEP, tool.run()).await;
        run.expect("the read runs").done("4");
        tool.queues.idle().await;
        assert_eq!(tool.steps.count("a: news"), 1);
        assert_eq!(tool.steps("a"), [step("asked", "read"), step("fact", "4")]);
    });
}

#[test]
fn a_restart_during_a_read() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let mut tool = reader(&store, kit.tasks()).await;
        tool.ask("a", Ask::Count).await.unwrap();
        tool.queues.news("a".into());
        let _run = tool.run().await;
        tool.stop().await;
        let tool = Tool::on(&store, kit.tasks()).await;
        tool.queues.idle().await;
        assert_eq!(
            tool.steps.seen(),
            ["a: news"],
            "the read is handed to nobody"
        );
        assert_eq!(tool.steps("a"), [step("counted", "1")]);
    });
}
