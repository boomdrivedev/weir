//! A request carries the id of its cause, which each event of its decision
//! holds, so that what it starts is known by an event (resident-queues).

use super::*;
use crate::kit::{self, Setup};

#[test]
fn an_event_with_no_id() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let tool = Tool::on(&store, kit.tasks()).await;
        let words = failed(tool.ask_as("a", "press-1", Ask::Forget).await);
        assert!(words.contains("`press-1`"), "{words}");
        assert_eq!(store.head().unwrap().size, 0);
    });
}

#[test]
fn an_empty_id() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let tool = Tool::on(&store, kit.tasks()).await;
        let words = failed(tool.ask_as("a", "", Ask::Count).await);
        assert!(words.contains("empty id"), "{words}");
        assert!(tool.steps.seen().is_empty(), "the function got it");
    });
}

#[test]
fn a_read_with_no_event() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let mut tool = Tool::on(&store, kit.tasks()).await;
        let read = Ask::ReadAlone(act("read"));
        let words = failed(tool.ask_as("a", "press-1", read).await);
        assert!(words.contains("`press-1`"), "{words}");
        tool.queues.idle().await;
        assert!(tool.no_run(), "the read ran");
    });
}

#[test]
fn a_decision_with_nothing_in_it() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let tool = Tool::on(&store, kit.tasks()).await;
        tool.ask("a", Ask::Claim).await.unwrap();
        assert_eq!(tool.ask("a", Ask::Claimed).await, Ok(vec![]));
        assert_eq!(store.head().unwrap().size, 1);
    });
}
