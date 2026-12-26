//! A refusal of an event is an answer like any other (resident-queues).

use super::*;
use crate::kit::{self, Setup};
use crate::queues::Why;

#[test]
fn a_request_after_a_refused_one() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let tool = Tool::on(&store, kit.tasks()).await;
        let refused = tool.answers("a", Ask::Say(vec![token()]));
        let counted = tool.answers("a", Ask::Count);
        let words = failed(refused.await.unwrap());
        assert!(words.contains("a secret in its field `/words`"), "{words}");
        assert_eq!(counted.await.unwrap().unwrap().len(), 1);
        assert_eq!(tool.steps("a"), [step("counted", "1")]);
    });
}

#[test]
fn a_refused_event_that_rests_on_an_event_that_fell() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let tool = Tool::on(&store, &tasks).await;
        let first = tool.answers("a", Ask::Claim);
        let refused = tool.answers("a", Ask::Say(vec![token()]));
        until(|| tool.steps.count("a: say") == 1, "both decisions").await;
        tokio::time::sleep(HELD).await;
        assert!(!refused.is_finished(), "the claim can still fall");
        another(&object, "a", "theirs-1", "", "counted");
        object.let_pushes_go(TOKEN);
        answered(first).await.unwrap();
        let words = failed(answered(refused).await);
        assert!(words.contains("`/words`"), "{words}");
        assert_eq!(tool.steps.count("a: say"), 2);
    });
}

#[test]
fn an_acts_end_with_a_token_in_its_words() {
    kit::run(Setup::default(), |kit| async move {
        let store = kits(&kit).await;
        let steps = Steps {
            cleans: true,
            ..Steps::default()
        };
        let mut tool = Tool::of(&store, steps, kit.tasks()).await;
        tool.ask("a", Ask::Begin(act("push-1"))).await.unwrap();
        let leaked: &'static str = token().leak();
        tool.run().await.done(leaked);
        tokio::time::sleep(Duration::from_millis(500)).await;
        let waiting = tool.queues.waiting();
        assert_eq!(waiting.len(), 1, "{waiting:?}");
        assert_eq!(waiting[0].act.as_deref(), Some("push-1"));
        let Why::Failed(words) = &waiting[0].why else {
            panic!("the end does not wait on its refusal: {waiting:?}");
        };
        assert!(words.contains("`v1.Stepped`"), "{words}");
        assert!(words.contains("`/words`"), "{words}");
        assert!(!words.contains(leaked), "{words}");
        tool.queues.idle().await;
        assert_eq!(
            tool.steps("a"),
            [step("began", ""), step("ended", "<secret>")]
        );
        assert!(tool.no_run(), "the act ran twice");
    });
}
