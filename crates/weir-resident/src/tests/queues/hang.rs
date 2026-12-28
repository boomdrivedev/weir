//! A turn tells that it runs, for the end of a resident that stands still,
//! and an act beside it never does (resident-ends).

use super::super::commit::hold_database;
use super::both_stores::with_host;
use super::*;
use crate::hang::{Looks, Still};
use crate::kit::{self, Setup};
use crate::queues::Why;

/// How long the resident's runtime or a turn may stand still.
const HANGS: Duration = Duration::from_secs(60);

/// Moves the test's clock on by `time`, with a look every 5 seconds, as the
/// resident's thread looks at a runtime that marks itself. Gives the first
/// hang.
async fn looks_for(tool: &Tool, time: Duration) -> Option<Still> {
    let watched = tool.queues.watched();
    let mut looks = Looks::new(HANGS, tokio::time::Instant::now());
    for _ in 0..time.as_secs() / looks.every().as_secs() {
        tokio::time::advance(looks.every()).await;
        let now = tokio::time::Instant::now();
        let mut seen = watched.seen();
        seen.marked = now;
        let still = looks.look(now, &seen);
        if still.is_some() {
            return still;
        }
    }
    None
}

#[test]
fn a_turn_that_blocks() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let tool = Tool::on(&store, kit.tasks()).await;
        let (began, mut begins) = mpsc::unbounded_channel();
        let (let_go, held) = std::sync::mpsc::channel::<()>();
        let held = Mutex::new(held);
        let answer = tool.answers(
            "a",
            Ask::Run(Box::new(move || {
                let _ = began.send(());
                let _ = held.lock().unwrap().recv();
            })),
        );
        begins.recv().await.expect("the decision runs");
        let still = Still::Turn {
            thing: "a".to_string(),
            kind: "a request",
            limit: HANGS,
        };
        assert_eq!(looks_for(&tool, HANGS * 2).await, Some(still));
        drop(let_go);
        answer.await.unwrap().unwrap();
        tool.queues.idle().await;
        assert_eq!(looks_for(&tool, HANGS * 2).await, None);
    });
}

#[test]
fn an_act_of_20_minutes_beside_its_queue() {
    // With one thread, which the act holds, a turn waits for it as long.
    let setup = Setup {
        blocking: 1,
        ..Setup::default()
    };
    kit::run(setup, |kit| async move {
        let store = kits(&kit).await;
        let mut tool = Tool::on(&store, kit.tasks()).await;
        let build = Act::new("build-1", Duration::from_secs(30 * 60), Job::Answer);
        tool.ask("a", Ask::Begin(build)).await.unwrap();
        let run = tool.run().await;
        let twenty = Duration::from_secs(20 * 60);
        assert_eq!(looks_for(&tool, twenty / 2).await, None);
        let (let_go, held) = std::sync::mpsc::channel::<()>();
        let tasks = run.tasks.clone();
        let core = tokio::spawn(async move { tasks.core(move |_| held.recv()).await });
        tokio::task::yield_now().await;
        let answer = tool.answers("a", Ask::Count);
        assert_eq!(looks_for(&tool, twenty / 2).await, None);
        assert!(!answer.is_finished(), "the turn had a thread");
        drop(let_go);
        let _ = core.await.unwrap();
        answer.await.unwrap().unwrap();
        run.done("built");
        tool.queues.idle().await;
        assert_eq!(tool.steps("a").last(), Some(&step("ended", "built")));
    });
}

#[test]
fn a_turn_whose_commits_together_take_two_minutes() {
    kit::run(Setup::default(), |kit| async move {
        let (mut tool, host) = with_host(&kit).await;
        // Each commit waits for its store's turn, and then for its disk. The two
        // together are longer than a turn may stand still.
        let (waits, late) = (Duration::from_secs(28), Duration::from_secs(35));
        let mut held = Vec::new();
        for store in [&host, &tool.store] {
            *store.fault.lock().unwrap() = Some(crate::store::Fault::Late(late));
            held.push(store.turn.clone().lock_owned().await);
        }
        let own = held.pop();
        let start = tokio::time::Instant::now();
        let answer = tool.answers("a", Ask::BeginOnHost(act("push-1")));
        tokio::spawn(async move {
            tokio::time::sleep(waits).await;
            drop(held);
            tokio::time::sleep(late + waits).await;
            drop(own);
        });
        let watched = tool.queues.watched();
        let mut looks = Looks::new(HANGS, start);
        while !answer.is_finished() {
            tokio::time::sleep(looks.every()).await;
            let now = tokio::time::Instant::now();
            let mut seen = watched.seen();
            seen.marked = now;
            assert_eq!(looks.look(now, &seen), None);
        }
        assert_eq!(answer.await.unwrap().unwrap().len(), 2);
        assert!(start.elapsed() >= Duration::from_secs(120));
        tool.run().await.done("pushed");
    });
}

/// The leader takes no event of the host's, as while a long history comes from
/// the cloud, so each look at a thing on sync finds the tables torn.
#[test]
fn tables_that_stay_torn_end_the_turn() {
    let root = tempfile::tempdir().unwrap();
    crate::tests::runtime().block_on(async {
        let object = Cloud::serve().await;
        let mut store = synced(root.path(), &object).await;
        Arc::get_mut(&mut store).unwrap().answered_within = HELD * 4;
        let connected = || !object.pulls_of(TOKEN).is_empty();
        until(connected, "the store's first pull").await;
        let tasks = Tasks::new();
        let tool = Tool::on(&store, &tasks).await;
        let release = hold_database(store.leader().unwrap());
        *store.fault.lock().unwrap() = Some(crate::store::Fault::Unwritten);
        failed(answered(tool.answers_as("a", "press-1", Ask::Count)).await);
        *store.fault.lock().unwrap() = None;
        // The look for unfinished acts has its turn first, and waits for its
        // next try as the request has its own.
        let unheld = store.unheld().to_string();
        let again = answered(tool.answers_as("a", "press-1", Ask::Count)).await;
        assert_eq!(failed(again), unheld);
        let waiting = tool.queues.waiting();
        let mut waits = waiting.iter();
        assert!(
            waits.any(|waits| waits.act.is_none() && waits.why == Why::Failed(unheld.clone())),
            "{waiting:?}"
        );
        drop(release);
        until(|| tool.queues.waiting().is_empty(), "the look's next try").await;
        let third = answered(tool.answers_as("a", "press-1", Ask::Count)).await;
        assert_eq!(ids(&third.unwrap()), [first_step(&store, "a")]);
        tasks.stop(STEP).await.expect("the tasks stop");
        store.shut().await.unwrap();
    });
}
