//! An end is tried until it is recorded, and the queues say what waits and
//! why (resident-queues).

use super::*;
use crate::kit::{self, Setup};
use crate::queues::Why;
use crate::store::Fault;

/// Has each commit to `store` fail as `fault` says, or none fail.
fn fails(store: &OpenStore, fault: Option<Fault>) {
    *store.fault.lock().unwrap() = fault;
}

#[test]
fn a_store_that_is_busy_as_an_act_ends() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let mut tool = Tool::on(&store, kit.tasks()).await;
        tool.ask("a", Ask::Begin(act("push-1"))).await.unwrap();
        let run = tool.run().await;
        fails(&store, Some(Fault::Busy));
        let began = tokio::time::Instant::now();
        run.done("pushed");
        tokio::time::sleep(Duration::from_secs(20)).await;
        let between = tool.ask("a", Ask::Claimed).await;
        assert!(between.is_err(), "it is decided, and the store refuses it");
        tokio::time::sleep(Duration::from_secs(40)).await;
        // The tries come after 1, 3, 7, 15 and 31 seconds, and the next after 63.
        assert_eq!(tool.steps.count("a: push-1 ended: pushed"), 6);
        fails(&store, None);
        tool.queues.idle().await;
        assert_eq!(began.elapsed().as_secs(), 63);
        assert_eq!(
            tool.steps("a"),
            [step("began", ""), step("ended", "pushed")]
        );
        assert!(tool.no_run(), "the act ran twice");
    });
}

#[test]
fn a_write_that_stood_though_it_failed() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let mut tool = Tool::on(&store, kit.tasks()).await;
        tool.ask("a", Ask::Begin(act("push-1"))).await.unwrap();
        tool.ask("a", Ask::Read(act("read"))).await.unwrap();
        for _ in 0..2 {
            let run = tool.run().await;
            let (id, held) = (run.act.clone(), tool.steps("a").len() + 1);
            fails(&store, Some(Fault::Unheld));
            run.done("done");
            let failed = || {
                let failed = |waits: &Waiting<String>| matches!(waits.why, Why::Failed(_));
                tool.queues.waiting().iter().any(failed)
            };
            until(failed, "the end's failure").await;
            assert_eq!(tool.steps("a").len(), held, "the end of {id} is written");
            fails(&store, None);
            tokio::time::sleep(Duration::from_secs(5)).await;
            assert_eq!(
                tool.steps("a").len(),
                held,
                "the end of {id} is written twice"
            );
        }
        tool.queues.idle().await;
        assert!(tool.queues.waiting().is_empty());
        assert!(tool.no_run(), "an act ran twice");
    });
}

#[test]
fn an_act_and_an_end_that_wait() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let agents = Limit::new("agents", 1);
        let taken = agents.take();
        let stores = Stores {
            store: store.clone(),
            host: None,
        };
        let limits = vec![agents];
        let mut tool = Tool::open(stores, Steps::default(), limits, kit.tasks()).await;
        let agent = act("agent-1").counted("agents");
        tool.ask("a", Ask::Begin(agent)).await.unwrap();
        tool.ask("b", Ask::Begin(act("push-1"))).await.unwrap();
        let run = tool.run().await;
        fails(&store, Some(Fault::Busy));
        run.done("pushed");
        tokio::time::sleep(Duration::from_millis(500)).await;
        let waiting = tool.queues.waiting();
        assert_eq!(waiting.len(), 2, "{waiting:?}");
        assert_eq!(waiting[0].thing.as_deref(), Some("a"));
        assert_eq!(waiting[0].act.as_deref(), Some("agent-1"));
        assert_eq!(waiting[0].why, Why::Limit("agents".to_string()));
        assert_eq!(waiting[1].thing.as_deref(), Some("b"));
        assert_eq!(waiting[1].act.as_deref(), Some("push-1"));
        let words = waiting[1].why.to_string();
        assert!(words.contains("still writing another commit"), "{words}");
        fails(&store, None);
        drop(taken);
        tool.run().await.done("started");
        tool.queues.idle().await;
        assert_eq!(tool.queues.waiting(), []);
    });
}
