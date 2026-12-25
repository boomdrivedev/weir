//! Each thing has one queue that takes one message at a time, a decision's
//! events are written before anything follows, and no request ends its
//! thing's queue (resident-queues).

use std::sync::{mpsc, Mutex};

use super::*;
use crate::kit::{self, Setup};
use crate::queues::Unanswered;

#[test]
fn many_requests_of_one_thing_at_once() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let tool = Tool::on(&store, kit.tasks()).await;
        let callers: Vec<_> = (0..4)
            .map(|_| {
                let queues = tool.queues.clone();
                tokio::spawn(async move {
                    for _ in 0..5 {
                        queues
                            .request("a".into(), new_id(), Ask::Count)
                            .await
                            .unwrap();
                    }
                })
            })
            .collect();
        for caller in callers {
            caller.await.unwrap();
        }
        let counts: Vec<_> = (1..=20)
            .map(|at| step("counted", &at.to_string()))
            .collect();
        assert_eq!(tool.steps("a"), counts);
    });
}

#[test]
fn two_things_side_by_side() {
    let root = tempfile::tempdir().unwrap();
    crate::tests::runtime().block_on(async {
        let tasks = Tasks::new();
        let opening = Opening::new(
            &folders(root.path()),
            "steps",
            "local",
            schema(),
            spoken(),
            build(),
        );
        let store = open(opening, tasks.tracker(), CancellationToken::new());
        let store = Arc::new(store.await.expect("the store opens"));
        let tool = Tool::on(&store, &tasks).await;
        let (ran, runs) = mpsc::channel();
        let runs = Mutex::new(runs);
        let first = tool.queues.request(
            "a".into(),
            new_id(),
            Ask::Run(Box::new(move || {
                runs.lock()
                    .unwrap()
                    .recv_timeout(STEP)
                    .expect("b's decision runs");
            })),
        );
        let second = tool.queues.request(
            "b".into(),
            new_id(),
            Ask::Run(Box::new(move || {
                let _ = ran.send(());
            })),
        );
        let (first, second) = tokio::join!(first, second);
        assert_eq!((first.unwrap().len(), second.unwrap().len()), (1, 1));
        tool.stop().await;
        store.shut().await.unwrap();
    });
}

#[test]
fn a_request_that_is_answered() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let tool = Tool::on(&store, kit.tasks()).await;
        let events = tool.ask("a", Ask::Twice).await.unwrap();
        let words: Vec<_> = events.iter().map(|event| event.words.as_str()).collect();
        assert_eq!(words, ["1", "2"]);
        assert_eq!(
            tool.steps("a"),
            [step("counted", "1"), step("counted", "2")]
        );
        assert_eq!(
            store.head().unwrap().size,
            2,
            "the store holds no other event"
        );
    });
}

#[test]
fn a_request_that_is_refused() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let tool = Tool::on(&store, kit.tasks()).await;
        let claim = tool.ask("a", Ask::Claim).await.unwrap().remove(0);
        let refused = tool.ask("a", Ask::Claim).await.unwrap_err();
        let why = format!("a is claimed by {}", claim.id);
        assert_eq!(refused, Unanswered::Refused(why));
        assert_eq!(store.head().unwrap().size, 1);
    });
}

#[test]
fn a_commit_that_fails() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let mut tool = Tool::on(&store, kit.tasks()).await;
        let failed = tool.ask("a", Ask::BeginUnfit(act("push-1"))).await;
        let Err(Unanswered::Failed(words)) = failed else {
            panic!("the commit did not fail");
        };
        assert!(words.contains("refused the commit"), "{words}");
        assert_eq!(store.head().unwrap().size, 0);
        tool.queues.idle().await;
        assert!(tool.no_run(), "the act ran");
        // The act's id is free again.
        tool.ask("a", Ask::Begin(act("push-1"))).await.unwrap();
        assert_eq!(tool.run().await.act, "push-1");
    });
}

#[test]
fn a_decision_that_panics() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let tool = Tool::on(&store, kit.tasks()).await;
        let panics = tool.queues.request(
            "a".into(),
            new_id(),
            Ask::Run(Box::new(|| panic!("no such door"))),
        );
        let second = tool.queues.request("a".into(), new_id(), Ask::Count);
        assert_eq!(
            panics.await.unwrap_err(),
            Unanswered::Failed("no such door".to_string())
        );
        assert_eq!(second.await.unwrap()[0].words, "1");
    });
}

#[test]
fn a_caller_that_leaves() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let tool = Tool::on(&store, kit.tasks()).await;
        drop(tool.queues.request("a".into(), new_id(), Ask::Count));
        tool.queues.idle().await;
        assert_eq!(tool.steps("a"), [step("counted", "1")]);
    });
}

#[test]
fn a_message_as_the_queue_ends() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let tool = Tool::on(&store, kit.tasks()).await;
        // Each request comes as the task of the last one ends.
        for at in 1..=50 {
            let events = tool.ask("a", Ask::Count).await.unwrap();
            assert_eq!(events[0].words, at.to_string());
        }
    });
}
