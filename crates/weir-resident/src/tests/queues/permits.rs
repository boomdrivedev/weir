//! An act counts only against a limit that it names, and a permit can
//! outlast its act (resident-queues).

use super::*;
use crate::kit::{self, Setup};

/// A tool on the kit's store with the limit `agents` of `count`, and the
/// limit.
async fn with_limit(kit: &Kit, count: usize) -> (Tool, Limit) {
    let agents = Limit::new("agents", count);
    let stores = Stores {
        store: kits(kit).await,
        host: None,
    };
    let limits = vec![agents.clone()];
    let tool = Tool::open(stores, Steps::default(), limits, kit.tasks()).await;
    (tool, agents)
}

/// The act `id` that counts against `agents`.
fn agent(id: &str) -> Act<Job> {
    act(id).counted("agents")
}

#[test]
fn a_limit_of_two() {
    kit::run(Setup::default(), |kit| async move {
        let (mut tool, _) = with_limit(&kit, 2).await;
        for (thing, id) in [("a", "agent-1"), ("a", "agent-2"), ("b", "agent-3")] {
            tool.ask(thing, Ask::Begin(agent(id))).await.unwrap();
        }
        let (first, second) = (tool.run().await, tool.run().await);
        tool.ask("b", Ask::Count).await.unwrap();
        tokio::time::sleep(Duration::from_secs(10)).await;
        assert!(tool.no_run(), "a third act runs");
        first.done("done");
        let third = tool.run().await;
        // Its timeout counts from its run.
        tokio::time::sleep(Duration::from_secs(25)).await;
        assert!(second.halt.halted() && !third.halt.halted());
        let unknown = tool.ask("a", Ask::Begin(act("x").counted("runs"))).await;
        let words = unknown.unwrap_err().to_string();
        assert!(words.contains("the limit `runs`"), "{words}");
    });
}

#[test]
fn acts_that_name_no_limit() {
    kit::run(Setup::default(), |kit| async move {
        let (mut tool, _) = with_limit(&kit, 1).await;
        let mut runs = Vec::new();
        for at in 0..200 {
            let thing = format!("thing-{}", at % 10);
            let begins = Ask::Begin(act(&format!("act-{at}")));
            tool.ask(&thing, begins).await.unwrap();
            runs.push(tool.run().await);
        }
        assert!(runs.iter().all(|run| !run.halt.halted()));
        for run in runs {
            run.done("done");
        }
        tool.queues.idle().await;
    });
}

#[test]
fn a_permit_kept_for_an_agent() {
    kit::run(Setup::default(), |kit| async move {
        let (mut tool, agents) = with_limit(&kit, 1).await;
        let keeps = Act::new("agent-1", TIMEOUT, Job::KeepPermit).counted("agents");
        tool.ask("a", Ask::Begin(keeps)).await.unwrap();
        let mut run = tool.run().await;
        let permit = run.permit.take().expect("the act has a permit");
        run.done("started");
        tool.ask("a", Ask::Begin(agent("agent-2"))).await.unwrap();
        tokio::time::sleep(Duration::from_secs(60)).await;
        assert_eq!(tool.steps.count("a: agent-1 ended: started"), 1);
        assert!(tool.no_run(), "the second act runs");
        assert_eq!(agents.held(), 1);
        drop(permit);
        tool.run().await.done("started");
        tool.queues.idle().await;
        assert_eq!(agents.held(), 0, "a permit that no run kept came back");
    });
}

#[test]
fn agents_that_outlived_a_restart() {
    kit::run(Setup::default(), |kit| async move {
        let (mut tool, agents) = with_limit(&kit, 1).await;
        let (first, second) = (agents.take(), agents.take());
        tool.ask("a", Ask::Begin(agent("agent-1"))).await.unwrap();
        drop(first);
        tokio::time::sleep(Duration::from_secs(60)).await;
        assert!(tool.no_run(), "the act runs beside an agent");
        drop(second);
        tool.run().await.done("started");
    });
}
