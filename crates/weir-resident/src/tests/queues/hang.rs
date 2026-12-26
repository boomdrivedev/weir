//! A turn tells that it runs, for the end of a resident that stands still,
//! and an act beside it never does (resident-ends).

use super::*;
use crate::hang::{Looks, Still};
use crate::kit::{self, Setup};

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
