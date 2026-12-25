//! Each act ends at its timeout, with its halt set and 7 seconds to return
//! in (resident-queues).

use super::*;
use crate::kit::{self, Setup};

#[test]
fn an_answer_that_comes_as_the_timeout_passes() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let mut tool = Tool::on(&store, kit.tasks()).await;
        tool.ask("a", Ask::Begin(act("push-1"))).await.unwrap();
        let run = tool.run().await;
        let began = tokio::time::Instant::now();
        let halt = run.halt.clone();
        halt.wait().await;
        assert_eq!(began.elapsed().as_secs(), 30);
        assert!(
            run.tasks.token().is_cancelled(),
            "its core calls are halted"
        );
        tokio::time::sleep(Duration::from_secs(2)).await;
        run.done("pushed");
        tool.queues.idle().await;
        assert_eq!(began.elapsed().as_secs(), 32);
        let words = r#"timed out after 30s, late Some("pushed"), still running false"#;
        assert_eq!(tool.steps("a").last(), Some(&step("ended", words)));
    });
}

#[test]
fn a_run_that_ignores_its_halt() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let mut tool = Tool::on(&store, kit.tasks()).await;
        tool.ask("a", Ask::Begin(act("push-1"))).await.unwrap();
        let run = tool.run().await;
        // A task stands for the core call, since the paused clock would stand
        // still while one ran on the blocking pool.
        let (ends, ended) = oneshot::channel::<()>();
        run.tasks.spawn(|_| async move {
            let _ = ended.await;
        });
        let began = tokio::time::Instant::now();
        run.halt.wait().await;
        tool.queues.idle().await;
        assert_eq!(began.elapsed().as_secs(), 37);
        let words = "timed out after 30s, late None, still running true";
        assert_eq!(tool.steps("a").last(), Some(&step("ended", words)));
        drop(ends);
    });
}

#[test]
fn a_timeout_past_the_clocks_end() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let mut tool = Tool::on(&store, kit.tasks()).await;
        let long = Act::new("build-1", Duration::MAX, Job::Answer);
        tool.ask("a", Ask::Begin(long)).await.unwrap();
        let run = tool.run().await;
        tokio::time::sleep(Duration::from_secs(365 * 24 * 60 * 60)).await;
        assert!(!run.halt.halted());
        run.done("built");
        tool.queues.idle().await;
        assert_eq!(tool.steps("a").last(), Some(&step("ended", "built")));
    });
}
