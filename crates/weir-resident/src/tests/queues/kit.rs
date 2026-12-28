//! The kit runs a tool's queues with fake acts, and kills them at a point
//! (resident-test-kit).

use super::*;
use crate::kit::{self, Effect, FakeActs, KitQueues, Setup};
use crate::queues::StopPoint;

/// The tests' function, which retries and reads as a tool's does.
fn tool() -> Steps {
    Steps {
        retries: true,
        reads: true,
        ..Steps::default()
    }
}

/// The queues of `steps` on `store` with `acts`.
async fn opened(
    kit: &Kit,
    store: &Arc<OpenStore>,
    steps: &Steps,
    acts: &FakeActs<Steps>,
) -> KitQueues<Steps> {
    let stores = Stores {
        store: store.clone(),
        host: None,
    };
    kit.queues(stores, steps.clone(), StepRecords, acts.clone(), vec![])
        .await
}

mod scripted {
    use super::*;

    #[test]
    fn a_slow_act() {
        kit::run(Setup::default(), |kit| async move {
            let (store, steps) = (kits(&kit).await, tool());
            let acts = FakeActs::of(&kit);
            acts.reply("push-1", "pushed".to_string())
                .after(Duration::from_secs(20));
            let queues = opened(&kit, &store, &steps, &acts).await;
            let began = tokio::time::Instant::now();
            let begin = Ask::Begin(act("push-1"));
            queues.request("a".into(), new_id(), begin).await.unwrap();
            queues.idle().await;
            assert_eq!(began.elapsed().as_secs(), 20);
            assert_eq!(steps.count("a: push-1 ended: pushed"), 1);
            assert_eq!(acts.runs(), ["push-1"]);
            assert_eq!(acts.effects(), ["push-1"]);
        });
    }

    #[test]
    fn a_late_act() {
        kit::run(Setup::default(), |kit| async move {
            let (store, steps) = (kits(&kit).await, tool());
            let acts = FakeActs::of(&kit);
            acts.hold("push-1", "pushed".to_string());
            let queues = opened(&kit, &store, &steps, &acts).await;
            let begin = Ask::Begin(act("push-1"));
            queues.request("a".into(), new_id(), begin).await.unwrap();
            until(|| acts.runs() == ["push-1"], "the run").await;
            queues
                .request("a".into(), new_id(), Ask::Count)
                .await
                .unwrap();
            assert!(acts.effects().is_empty(), "the reply is held");
            acts.let_go("push-1");
            queues.idle().await;
            assert_eq!(
                steps.seen(),
                ["a: begin push-1", "a: count", "a: push-1 ended: pushed"]
            );
        });
    }

    #[test]
    #[should_panic(expected = "the act `push-3` ran, and the test scripted no reply of it")]
    fn an_act_the_test_did_not_script() {
        kit::run(Setup::default(), |kit| async move {
            let (store, steps) = (kits(&kit).await, tool());
            let acts = FakeActs::of(&kit);
            let queues = opened(&kit, &store, &steps, &acts).await;
            let begin = Ask::Begin(act("push-3"));
            queues.request("a".into(), new_id(), begin).await.unwrap();
            until(|| acts.runs() == ["push-3"], "the run").await;
        });
    }

    #[test]
    fn queues_that_are_idle() {
        kit::run(Setup::default(), |kit| async move {
            let (store, steps) = (kits(&kit).await, tool());
            let acts = FakeActs::of(&kit);
            acts.panic("push-1", "no route")
                .after(Duration::from_secs(20))
                .effect(Effect::Never);
            let queues = opened(&kit, &store, &steps, &acts).await;
            queues.idle().await;
            let begin = Ask::Begin(act("push-1"));
            queues.request("a".into(), new_id(), begin).await.unwrap();
            queues.idle().await;
            assert_eq!(
                super::super::steps(&store, "a"),
                [step("began", ""), step("ended", "panicked: no route")]
            );
            assert!(acts.effects().is_empty());
            assert!(!queues.killed().await, "nothing killed them");
        });
    }
}

mod killed {
    use super::*;
    use crate::queues::Unanswered;

    #[test]
    fn a_kill_before_a_commit() {
        kit::run(Setup::default(), |kit| async move {
            let (store, steps) = (kits(&kit).await, tool());
            let acts = FakeActs::of(&kit);
            let queues = opened(&kit, &store, &steps, &acts).await;
            queues.kill_at(StopPoint::BeforeCommit);
            let begin = Ask::Begin(act("push-1"));
            let answer = queues.request("a".into(), new_id(), begin);
            assert!(queues.killed().await);
            assert_eq!(answer.await, Err(Unanswered::Stopped));
            assert_eq!(steps.count("a: begin push-1"), 1);
            assert_eq!(store.head().unwrap().size, 0);
            assert!(acts.runs().is_empty());
        });
    }

    #[test]
    fn a_kill_before_an_act_runs() {
        kit::run(Setup::default(), |kit| async move {
            let (store, steps) = (kits(&kit).await, tool());
            let acts = FakeActs::of(&kit);
            acts.reply("push-1", "pushed".to_string());
            acts.reply("read", "4".to_string());
            let queues = opened(&kit, &store, &steps, &acts).await;
            queues.kill_at(StopPoint::BeforeRun);
            let begin = Ask::Begin(act("push-1"));
            queues.request("a".into(), new_id(), begin).await.unwrap();
            assert!(queues.killed().await);
            assert_eq!(super::super::steps(&store, "a"), [step("began", "")]);
            assert!(acts.runs().is_empty());
            let queues = opened(&kit, &store, &steps, &acts).await;
            queues.idle().await;
            assert_eq!(steps.count("a: push-1 unfinished"), 1);
            assert_eq!(steps.count("a: push-1 ended: pushed"), 1);
            assert_eq!(
                acts.effects().iter().filter(|id| *id == "push-1").count(),
                1
            );
        });
    }

    #[test]
    fn a_kill_before_an_ends_commit() {
        kit::run(Setup::default(), |kit| async move {
            let (store, steps) = (kits(&kit).await, tool());
            let acts = FakeActs::of(&kit);
            acts.reply("push-1", "pushed".to_string());
            acts.reply("read", "4".to_string());
            let queues = opened(&kit, &store, &steps, &acts).await;
            queues.kill_at(StopPoint::BeforeEndCommit);
            let begin = Ask::Begin(act("push-1"));
            queues.request("a".into(), new_id(), begin).await.unwrap();
            assert!(queues.killed().await);
            assert_eq!(super::super::steps(&store, "a"), [step("began", "")]);
            assert_eq!(acts.effects(), ["push-1"]);
            let queues = opened(&kit, &store, &steps, &acts).await;
            queues.idle().await;
            assert_eq!(acts.runs().iter().filter(|id| *id == "push-1").count(), 1);
            let ended = super::super::steps(&store, "a");
            assert!(ended.contains(&step("ended", "pushed")), "{ended:?}");
        });
    }

    #[test]
    fn a_kill_before_news_is_read() {
        kit::run(Setup::default(), |kit| async move {
            let (store, steps) = (kits(&kit).await, tool());
            let acts = FakeActs::of(&kit);
            acts.reply("read", "4".to_string());
            let queues = opened(&kit, &store, &steps, &acts).await;
            queues
                .request("a".into(), new_id(), Ask::Count)
                .await
                .unwrap();
            queues.kill_at(StopPoint::BeforeNews);
            queues.news("a".into());
            assert!(queues.killed().await);
            assert_eq!(steps.count("a: news"), 0);
            assert!(acts.runs().is_empty());
            let queues = opened(&kit, &store, &steps, &acts).await;
            queues.idle().await;
            assert_eq!(steps.count("a: news"), 1);
            assert_eq!(
                super::super::steps(&store, "a"),
                [step("counted", "1"), step("fact", "4")]
            );
        });
    }
}
