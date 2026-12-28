//! A stop leaves every act to be checked at the next start
//! (resident-queues).

use std::sync::{mpsc, Mutex};

use super::super::commit::hold_database;
use super::*;
use crate::kit::{self, Setup};
use crate::queues::Unanswered;

/// What a decision runs: it says that it runs, and waits until the test lets
/// it go.
struct Gate {
    begun: tokio::sync::mpsc::UnboundedReceiver<()>,
    goes_on: mpsc::Sender<()>,
}

/// A gate, and what the decision runs for it.
fn gate() -> (Gate, Box<dyn Fn() + Send + Sync>) {
    let (begins, begun) = tokio::sync::mpsc::unbounded_channel();
    let (goes_on, waits) = mpsc::channel();
    let waits = Mutex::new(waits);
    let run = Box::new(move || {
        let _ = begins.send(());
        waits.lock().unwrap().recv().expect("the test goes on");
    });
    (Gate { begun, goes_on }, run)
}

/// Begins the stop of the queues of `tool`.
async fn stops(tool: &Tool) -> tokio::task::JoinHandle<()> {
    let tasks = tool.tasks.clone();
    let stop = tokio::spawn(async move {
        tasks.stop(STEP).await.expect("the queues stop");
    });
    tool.tasks.token().cancelled().await;
    stop
}

#[test]
fn a_stop_with_an_act_and_a_request() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let agents = Limit::new("agents", 1);
        let _taken = agents.take();
        let stores = Stores {
            store: store.clone(),
            host: None,
        };
        let limits = vec![agents];
        let mut tool = Tool::open(stores, Steps::default(), limits, kit.tasks()).await;
        tool.ask("a", Ask::Begin(act("push-1"))).await.unwrap();
        let agent = act("agent-1").counted("agents");
        tool.ask("a", Ask::Begin(agent)).await.unwrap();
        let run = tool.run().await;
        let (mut gate, runs) = gate();
        let turn = tool.queues.request("a".into(), new_id(), Ask::Run(runs));
        gate.begun.recv().await.expect("the turn begins");
        let waits = tool.queues.request("a".into(), new_id(), Ask::Count);
        let stop = stops(&tool).await;
        gate.goes_on.send(()).unwrap();
        assert!(turn.await.is_ok(), "the turn that has begun ends");
        assert_eq!(waits.await, Err(Unanswered::Stopped));
        run.halt.wait().await;
        tokio::time::sleep(Duration::from_secs(1)).await;
        assert!(!stop.is_finished(), "the run has not returned");
        run.done("pushed");
        stop.await.unwrap();
        assert!(tool.no_run(), "the act that waited ran");
        let kinds: Vec<_> = tool.steps("a").into_iter().map(|(kind, _)| kind).collect();
        assert_eq!(kinds, ["began", "began", "counted"]);
        let late = tool.ask("a", Ask::Count).await;
        assert_eq!(late, Err(Unanswered::Stopped));
    });
}

#[test]
fn a_stop_during_a_turn() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let mut tool = Tool::on(&store, kit.tasks()).await;
        let (mut gate, runs) = gate();
        let turn = tool
            .queues
            .request("a".into(), new_id(), Ask::RunAndBegin(runs, act("push-1")));
        gate.begun.recv().await.expect("the turn begins");
        let stop = stops(&tool).await;
        gate.goes_on.send(()).unwrap();
        stop.await.unwrap();
        let _ = turn.await;
        assert_eq!(tool.steps("a"), [step("began", "")]);
        assert!(tool.no_run(), "the act ran");
    });
}

/// The leader never confirms a commit whose event the tables hold, so the turn
/// of a request waits for the two to hold the same, and only a stop ends that.
#[test]
fn a_stop_while_a_commit_is_unconfirmed() {
    with_object(|_, store, tasks| async move {
        let tool = Tool::on(&store, &tasks).await;
        let release = hold_database(store.leader().unwrap());
        let ours = Stepped {
            id: "ours-1".to_string(),
            thing: "a".to_string(),
            after: String::new(),
            kind: "counted".to_string(),
            act: String::new(),
            words: String::new(),
            request: String::new(),
        };
        let commits = tokio::spawn({
            let store = store.clone();
            async move { store.commit(vec![ours.into()]).await }
        });
        until(|| tool.steps("a").len() == 1, "the event in the tables").await;
        let waits = tool.answers("a", Ask::Count);
        tokio::time::sleep(HELD).await;
        tool.stop().await;
        assert_eq!(answered(waits).await, Err(Unanswered::Stopped));
        assert_eq!(tool.steps.seen(), [""; 0]);
        drop(release);
        commits.await.unwrap().unwrap();
    });
}
