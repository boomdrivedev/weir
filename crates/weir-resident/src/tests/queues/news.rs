//! News wakes a queue and carries no fact (resident-queues).

use std::sync::{mpsc, Mutex};

use super::*;
use crate::kit::{self, Setup};

#[test]
fn ten_pieces_of_news() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let tool = Tool::on(&store, kit.tasks()).await;
        // The paused clock stands still while the decision runs.
        let (begins, mut begun) = tokio::sync::mpsc::unbounded_channel();
        let (goes_on, waits) = mpsc::channel();
        let waits = Mutex::new(waits);
        let request = tool.queues.request(
            "a".into(),
            new_id(),
            Ask::Run(Box::new(move || {
                let _ = begins.send(());
                waits.lock().unwrap().recv().expect("the news came");
            })),
        );
        begun.recv().await.expect("the request's turn runs");
        for _ in 0..10 {
            tool.queues.news("a".into());
        }
        goes_on.send(()).unwrap();
        request.await.unwrap();
        tool.queues.idle().await;
        assert_eq!(tool.steps.seen(), ["a: count", "a: news"]);
        tool.queues.news("a".into());
        tool.queues.idle().await;
        assert_eq!(
            tool.steps.count("a: news"),
            2,
            "later news is another message"
        );
    });
}

#[test]
fn news_for_each_thing_at_a_start() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let tool = Tool::on(&store, kit.tasks()).await;
        for thing in ["a", "b"] {
            tool.ask(thing, Ask::Count).await.unwrap();
        }
        assert_eq!(tool.steps.count("a: news"), 0);
        tool.stop().await;
        let tool = Tool::on(&store, kit.tasks()).await;
        tool.queues.idle().await;
        let mut seen = tool.steps.seen();
        seen.sort();
        assert_eq!(seen, ["a: news", "b: news"]);
    });
}
