//! A request that comes again gets the first answer, and one that wrote
//! nothing is decided anew (resident-queues).

use super::*;
use crate::kit::{self, Setup};
use crate::queues::Unanswered;

mod answered {
    use super::super::answered;
    use super::super::both_stores::with_host;
    use super::*;

    #[test]
    fn a_request_made_twice() {
        kit::run(Setup::default(), |kit| async move {
            let store = kits(&kit).await;
            let mut tool = Tool::on(&store, kit.tasks()).await;
            let begin = || Ask::Begin(act("push-1"));
            let first = tool.ask_as("a", "press-1", begin()).await.unwrap();
            tool.run().await.done("pushed");
            tool.queues.idle().await;
            let again = tool.ask_as("a", "press-1", begin()).await.unwrap();
            assert_eq!(ids(&again), ids(&first));
            assert_eq!(tool.steps.count("a: begin push-1"), 1);
            assert_eq!(store.head().unwrap().size, 2);
            tool.queues.idle().await;
            assert!(tool.no_run(), "the act ran twice");
        });
    }

    #[test]
    fn a_request_for_both_stores_made_twice() {
        kit::run(Setup::default(), |kit| async move {
            let (mut tool, host) = with_host(&kit).await;
            let ask = || Ask::BeginOnHost(act("push-1"));
            let first = tool.ask_as("a", "press-1", ask()).await.unwrap();
            assert_eq!(first[0].id, "host-push-1", "the host's comes first");
            let again = tool.ask_as("a", "press-1", ask()).await.unwrap();
            assert_eq!(ids(&again), ids(&first));
            assert_eq!(first.len(), 2);
            assert_eq!(host.head().unwrap().size, 1);
            assert_eq!(tool.store.head().unwrap().size, 1);
            let _run = tool.run().await;
            assert!(tool.no_run(), "the act ran twice");
        });
    }

    /// The commit is written and its answer waits for the order as the tool
    /// is stopped.
    #[test]
    fn a_request_made_again_after_a_restart() {
        with_object(|object, store, tasks| async move {
            object.hold_pushes_of(TOKEN);
            let tool = Tool::on(&store, &tasks).await;
            let first = tool.answers_as("a", "press-1", Ask::Count);
            until(|| tool.steps("a").len() == 1, "the first commit").await;
            tool.stop().await;
            assert_eq!(answered(first).await, Err(Unanswered::Stopped));
            let tool = Tool::on(&store, &tasks).await;
            let again = tool.answers_as("a", "press-1", Ask::Count);
            object.let_pushes_go(TOKEN);
            let again = answered(again).await.unwrap();
            assert_eq!(ids(&again), [first_step(&store, "a")]);
            assert_eq!(tool.steps.count("a: count"), 0);
            assert_eq!(ordered(&object).len(), 1);
        });
    }

    #[test]
    fn another_id() {
        kit::run(Setup::default(), |kit| async move {
            let store = kits(&kit).await;
            let tool = Tool::on(&store, kit.tasks()).await;
            tool.ask_as("a", "press-1", Ask::Count).await.unwrap();
            tool.ask_as("a", "press-2", Ask::Count).await.unwrap();
            assert_eq!(tool.steps.count("a: count"), 2);
            assert_eq!(
                tool.steps("a"),
                [step("counted", "1"), step("counted", "2")]
            );
        });
    }

    #[test]
    fn a_refused_request_that_comes_again() {
        kit::run(Setup::default(), |kit| async move {
            let store = kits(&kit).await;
            let tool = Tool::on(&store, kit.tasks()).await;
            tool.ask("a", Ask::Claim).await.unwrap();
            let refused = tool.ask_as("a", "press-1", Ask::Claim).await;
            assert!(matches!(refused, Err(Unanswered::Refused(_))));
            tool.ask("a", Ask::Withdraw).await.unwrap();
            let claimed = tool.ask_as("a", "press-1", Ask::Claim).await.unwrap();
            assert_eq!(claimed[0].kind, "claimed");
            assert_eq!(tool.steps.count("a: claim"), 3);
        });
    }

    #[test]
    fn a_request_that_the_second_store_did_not_take() {
        kit::run(Setup::default(), |kit| async move {
            let (mut tool, host) = with_host(&kit).await;
            let ask = || Ask::BeginOnHost(act("push-1"));
            *tool.store.fault.lock().unwrap() = Some(crate::store::Fault::Busy);
            let words = failed(tool.ask_as("a", "press-1", ask()).await);
            assert!(words.contains("still writing another commit"), "{words}");
            *tool.store.fault.lock().unwrap() = None;
            let second = tool.ask_as("a", "press-1", ask()).await.unwrap();
            assert_eq!(tool.steps.count("a: begin push-1"), 2);
            assert_eq!(tool.steps("a"), [step("began", "")]);
            let third = tool.ask_as("a", "press-1", ask()).await.unwrap();
            assert_eq!(ids(&third), ids(&second));
            assert_eq!(steps(&host, "here"), [step("fact", "")]);
            assert_eq!(tool.steps.count("a: begin push-1"), 2);
            let _run = tool.run().await;
            assert!(tool.no_run(), "the act ran twice");
        });
    }
}

mod open {
    use super::super::super::commit::hold_database;
    use super::super::answered;
    use super::*;

    /// The tables hold the first ask's event and the leader does not, so a stop
    /// could still lose it. The thing's events stand at the commit, so the
    /// repeat waits for nothing else.
    #[test]
    fn a_repeat_before_the_leader_holds_the_event() {
        with_object(|_, store, tasks| async move {
            let tool = Tool::on(&store, &tasks).await;
            let release = hold_database(store.leader().unwrap());
            *store.fault.lock().unwrap() = Some(crate::store::Fault::Unwritten);
            let first = tool.answers_as("here-a", "press-1", Ask::Count);
            let words = failed(answered(first).await);
            assert!(words.contains("did not hold the commit"), "{words}");
            *store.fault.lock().unwrap() = None;
            assert_eq!(tool.steps("here-a"), [step("counted", "1")]);
            let again = tool.answers_as("here-a", "press-1", Ask::Count);
            tokio::time::sleep(HELD).await;
            assert!(!again.is_finished(), "it is told that the event stands");
            tool.stop().await;
            assert_eq!(answered(again).await, Err(Unanswered::Stopped));
            drop(release);
            let tool = Tool::on(&store, &tasks).await;
            let again = tool.answers_as("here-a", "press-1", Ask::Count);
            let again = answered(again).await.unwrap();
            assert_eq!(ids(&again), [first_step(&store, "here-a")]);
            assert!(!store.session_waits().unwrap(), "the leader holds it");
            assert_eq!(tool.steps.count("here-a: count"), 0);
        });
    }

    /// A leader that never holds the event ends the wait at the bound, and the
    /// thing's next message has its turn.
    #[test]
    fn a_repeat_while_the_leader_holds_nothing() {
        let root = tempfile::tempdir().unwrap();
        crate::tests::runtime().block_on(async {
            let folders = folders(root.path());
            let opening = Opening::new(&folders, "steps", "local", schema(), spoken(), build());
            let store = open(opening, &TaskTracker::new(), CancellationToken::new()).await;
            let mut store = store.unwrap();
            store.answered_within = HELD * 4;
            let (store, tasks) = (Arc::new(store), Tasks::new());
            let tool = Tool::on(&store, &tasks).await;
            let release = hold_database(store.leader().unwrap());
            *store.fault.lock().unwrap() = Some(crate::store::Fault::Unwritten);
            failed(answered(tool.answers_as("here-a", "press-1", Ask::Count)).await);
            *store.fault.lock().unwrap() = None;
            let began = std::time::Instant::now();
            let again = tool.answers_as("here-a", "press-1", Ask::Count);
            let next = tool.answers("here-a", Ask::Count);
            assert_eq!(failed(answered(again).await), store.unheld().to_string());
            assert!(began.elapsed() >= HELD * 4);
            until(|| tool.steps.count("here-a: count") == 2, "the next turn").await;
            drop(release);
            answered(next).await.unwrap();
            let third = answered(tool.answers_as("here-a", "press-1", Ask::Count)).await;
            assert_eq!(ids(&third.unwrap()), [first_step(&store, "here-a")]);
            tasks.stop(STEP).await.expect("the tasks stop");
            store.shut().await.unwrap();
        });
    }

    /// Each look at the state waits longer than the one before, so a disk that
    /// stalls is not read over and over.
    #[test]
    fn a_repeat_while_the_leader_stalls() {
        with_object(|_, store, tasks| async move {
            let tool = Tool::on(&store, &tasks).await;
            let release = hold_database(store.leader().unwrap());
            *store.fault.lock().unwrap() = Some(crate::store::Fault::Unwritten);
            let first = tool.answers_as("here-a", COUNTED, Ask::Count);
            failed(answered(first).await);
            *store.fault.lock().unwrap() = None;
            let before = LOOKS.load(Ordering::Relaxed);
            let began = std::time::Instant::now();
            let again = tool.answers_as("here-a", COUNTED, Ask::Count);
            tokio::time::sleep(HELD * 10).await;
            let looks = u128::from(LOOKS.load(Ordering::Relaxed) - before);
            // Seven waits of 1 to 64 milliseconds, and then one each 100.
            let most = 8 + began.elapsed().as_millis() / 100;
            assert!((2..=most).contains(&looks), "{looks} looks, at most {most}");
            drop(release);
            let again = answered(again).await.unwrap();
            assert_eq!(ids(&again), [first_step(&store, "here-a")]);
            assert_eq!(tool.steps.count("here-a: count"), 1);
        });
    }

    #[test]
    fn two_requests_with_one_id_at_once() {
        kit::run(Setup::default(), |kit| async move {
            let store = kits(&kit).await;
            let tool = Tool::on(&store, kit.tasks()).await;
            let first = tool.answers_as("a", "press-1", Ask::Count);
            let again = tool.answers_as("a", "press-1", Ask::Count);
            let (first, again) = (first.await.unwrap(), again.await.unwrap());
            assert_eq!(ids(&again.unwrap()), ids(&first.unwrap()));
            assert_eq!(tool.steps("a"), [step("counted", "1")]);
        });
    }

    #[test]
    fn a_repeat_while_the_order_is_open() {
        with_object(|object, store, tasks| async move {
            object.hold_pushes_of(TOKEN);
            let tool = Tool::on(&store, &tasks).await;
            let first = tool.answers_as("a", "press-1", Ask::Count);
            until(|| tool.steps("a").len() == 1, "the first commit").await;
            let again = tool.answers_as("a", "press-1", Ask::Count);
            tokio::time::sleep(HELD).await;
            assert!(!first.is_finished() && !again.is_finished());
            object.let_pushes_go(TOKEN);
            let first = answered(first).await.unwrap();
            assert_eq!(ids(&answered(again).await.unwrap()), ids(&first));
            assert_eq!(tool.steps.count("a: count"), 1);
            assert_eq!(ordered(&object).len(), 1);
        });
    }

    #[test]
    fn a_repeat_of_a_request_that_was_overtaken() {
        with_object(|object, store, tasks| async move {
            object.hold_pushes_of(TOKEN);
            let tool = Tool::on(&store, &tasks).await;
            let first = tool.answers_as("a", "press-1", Ask::Count);
            until(|| tool.steps("a").len() == 1, "the first commit").await;
            let fell = first_step(&store, "a");
            let again = tool.answers_as("a", "press-1", Ask::Count);
            tokio::time::sleep(HELD).await;
            another(&object, "a", "theirs-1", "", "counted");
            object.let_pushes_go(TOKEN);
            let first = answered(first).await.unwrap();
            assert_ne!(first[0].id, fell);
            assert_eq!(ids(&answered(again).await.unwrap()), ids(&first));
            assert_eq!(tool.steps.count("a: count"), 2);
            assert_eq!(
                tool.steps("a"),
                [step("counted", "theirs"), step("counted", "2")]
            );
        });
    }
}
