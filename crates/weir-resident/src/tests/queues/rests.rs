//! A decision with no event waits for the events that it rests on
//! (resident-queues).

use super::super::commit::hold_database;
use super::*;
use crate::queues::Unanswered;

#[test]
fn a_refusal_that_rests_on_an_event_that_stands() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let tool = Tool::on(&store, &tasks).await;
        let first = tool.answers("a", Ask::Claim);
        let second = tool.answers("a", Ask::Claim);
        until(|| tool.steps.count("a: claim") == 2, "both decisions").await;
        tokio::time::sleep(HELD).await;
        assert!(!second.is_finished(), "the claim can still fall");
        object.let_pushes_go(TOKEN);
        let claim = answered(first).await.unwrap().remove(0);
        let why = format!("a is claimed by {}", claim.id);
        assert_eq!(answered(second).await, Err(Unanswered::Refused(why)));
        assert_eq!(tool.steps.count("a: claim"), 2);
    });
}

#[test]
fn a_refusal_that_rests_on_an_event_that_fell() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let tool = Tool::on(&store, &tasks).await;
        let first = tool.answers("a", Ask::Claim);
        until(|| tool.steps("a").len() == 1, "the first decision").await;
        let fell = first_step(&store, "a");
        let second = tool.answers("a", Ask::Claim);
        until(|| tool.steps.count("a: claim") == 2, "the second decision").await;
        another(&object, "a", "theirs-1", "", "counted");
        object.let_pushes_go(TOKEN);
        let claim = answered(first).await.unwrap().remove(0);
        assert_ne!(claim.id, fell);
        let why = format!("a is claimed by {}", claim.id);
        assert_eq!(answered(second).await, Err(Unanswered::Refused(why)));
        assert_eq!(tool.steps.count("a: claim"), 4);
    });
}

#[test]
fn an_answer_with_no_event() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let tool = Tool::on(&store, &tasks).await;
        let first = tool.answers("a", Ask::Claim);
        let second = tool.answers("a", Ask::Claimed);
        until(|| tool.steps.count("a: claim") == 2, "both decisions").await;
        tokio::time::sleep(HELD).await;
        assert!(!second.is_finished(), "the claim can still fall");
        another(&object, "a", "theirs-1", "", "counted");
        object.let_pushes_go(TOKEN);
        assert_eq!(answered(first).await.unwrap().len(), 1);
        assert_eq!(answered(second).await, Ok(vec![]));
        assert_eq!(tool.steps.count("a: claim"), 4);
    });
}

#[test]
fn a_read_that_rests_on_an_event_that_waits() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let mut tool = Tool::on(&store, &tasks).await;
        let first = tool.answers("a", Ask::Count);
        let read = tool.answers("a", Ask::Read(act("read")));
        until(|| tool.steps.count("a: read read") == 1, "both decisions").await;
        tokio::time::sleep(HELD).await;
        assert!(tool.no_run(), "the read runs before the event stands");
        object.let_pushes_go(TOKEN);
        assert_eq!(tool.run().await.act, "read");
        assert_eq!(ordered(&object).len(), 1);
        answered(first).await.unwrap();
        answered(read).await.unwrap();
    });
}

#[test]
fn a_state_with_no_event_that_waits() {
    with_object(|object, store, tasks| async move {
        let tool = Tool::on(&store, &tasks).await;
        tool.ask("a", Ask::Claim).await.unwrap();
        object.hold_pushes_of(TOKEN);
        // An event of another thing that waits holds nobody.
        let other = tool.answers("b", Ask::Count);
        until(|| tool.steps("b").len() == 1, "the other decision").await;
        let refused = answered(tool.answers("a", Ask::Claim)).await;
        assert!(matches!(refused, Err(Unanswered::Refused(_))));
        assert!(!other.is_finished());
    });
}

/// The tables hold an event of the thing whose commit the leader has not
/// confirmed, so it is not yet among those that wait for the order. The turn
/// looks again until the leader holds it too, and then rests on it.
#[test]
fn a_refusal_that_rests_on_an_unconfirmed_commit() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let tool = Tool::on(&store, &tasks).await;
        let release = hold_database(store.leader().unwrap());
        let claim = Stepped {
            id: "claim-1".to_string(),
            thing: "a".to_string(),
            after: String::new(),
            kind: "claimed".to_string(),
            act: String::new(),
            words: String::new(),
        };
        let commits = tokio::spawn({
            let store = store.clone();
            async move { store.commit(vec![claim.into()]).await }
        });
        until(|| tool.steps("a").len() == 1, "the claim in the tables").await;
        let waits = || store.states().unwrap().borrow().pending.len();
        assert_eq!(waits(), 0, "the leader does not hold the claim");
        let second = tool.answers("a", Ask::Claim);
        tokio::time::sleep(HELD).await;
        assert!(!second.is_finished(), "the claim is missed");
        assert_eq!(tool.steps.count("a: claim"), 0, "it is decided too early");
        drop(release);
        commits.await.unwrap().unwrap();
        until(|| tool.steps.count("a: claim") == 1, "the decision").await;
        assert_eq!(waits(), 1, "the claim waits for the order");
        tokio::time::sleep(HELD).await;
        assert!(!second.is_finished(), "the claim can still fall");
        object.let_pushes_go(TOKEN);
        let why = "a is claimed by claim-1".to_string();
        assert_eq!(answered(second).await, Err(Unanswered::Refused(why)));
        assert_eq!(tool.steps.count("a: claim"), 1);
    });
}
