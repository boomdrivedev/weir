//! A decision that another writer overtook is made again (resident-queues).

use super::*;
use crate::queues::Unanswered;

/// How many pushes [`a_later_request_as_another_writers_event_arrives`] holds
/// and lets go, one after another, each some seconds at most.
const PUSHES: usize = 3;

/// How many things another host's event overtakes at each of them.
const THINGS: usize = 20;

/// Has two requests of `thing` decided on a store whose pushes `object`
/// holds, and then another host's event, `theirs`, in the tables before both.
async fn overtakes(
    object: &Cloud,
    tool: &Tool,
    thing: &str,
    theirs: &str,
) -> [JoinHandle<crate::queues::Answer<Steps>>; 2] {
    let first = tool.answers(thing, Ask::Count);
    let second = tool.answers(thing, Ask::Claim);
    until(|| tool.steps(thing).len() == 2, "both decisions").await;
    another(object, thing, theirs, "", "counted");
    until(|| passed_over(tool, thing), "the other host's event").await;
    [first, second]
}

/// Whether the tables of `tool` hold the other host's event of `thing` alone.
fn passed_over(tool: &Tool, thing: &str) -> bool {
    tool.steps(thing) == [step("counted", "theirs")]
}

#[test]
fn another_writers_event_comes_first() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let mut tool = Tool::on(&store, &tasks).await;
        let first = tool.answers("a", Ask::Count);
        let second = tool.answers("a", Ask::Begin(act("push-1")));
        until(|| tool.steps("a").len() == 2, "both decisions").await;
        another(&object, "a", "theirs-1", "", "counted");
        object.let_pushes_go(TOKEN);
        assert_eq!(answered(first).await.unwrap()[0].words, "2");
        assert_eq!(answered(second).await.unwrap().len(), 1);
        tool.run().await.done("pushed");
        tool.queues.idle().await;
        assert_eq!(
            tool.steps.seen_but_news(),
            [
                "a: count",
                "a: begin push-1",
                "a: count",
                "a: begin push-1",
                "a: stored theirs-1, held true",
                "a: push-1 ended: pushed",
            ]
        );
        assert!(tool.no_run(), "the act ran twice");
        assert_eq!(
            tool.steps("a"),
            [
                step("counted", "theirs"),
                step("counted", "2"),
                step("began", ""),
                step("ended", "pushed")
            ]
        );
    });
}

#[test]
fn another_writers_event_where_events_stand_on_commit() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let mut tool = Tool::on(&store, &tasks).await;
        tool.ask("here", Ask::Begin(act("push-1"))).await.unwrap();
        let run = tool.run().await;
        another(&object, "here", "theirs-1", "", "counted");
        object.let_pushes_go(TOKEN);
        until(|| ordered(&object).len() == 2, "the order").await;
        until(|| tool.steps("here").len() == 2, "both in the tables").await;
        run.done("pushed");
        let events = tool.ask("here", Ask::Count).await.unwrap();
        assert_eq!(events[0].words, "2");
        tool.queues.idle().await;
        assert!(tool.no_run(), "the act ran twice");
        assert_eq!(tool.steps.count("here: begin push-1"), 1);
    });
}

/// The later request of each thing comes as the push goes and the other
/// host's event arrives, so each thing meets another moment of its fall.
#[test]
fn a_later_request_as_another_writers_event_arrives() {
    with_object(|object, store, tasks| async move {
        let tool = Tool::on(&store, &tasks).await;
        for push in 0..PUSHES {
            let things: Vec<String> = (0..THINGS).map(|at| format!("a-{push}-{at}")).collect();
            object.hold_pushes_of(TOKEN);
            let mut answers = Vec::new();
            for thing in &things {
                answers.push(tool.answers(thing, Ask::Count));
                answers.push(tool.answers(thing, Ask::Claim));
            }
            let decided = || things.iter().all(|thing| tool.steps(thing).len() == 2);
            until(decided, "both decisions of each").await;
            for thing in &things {
                another(&object, thing, &format!("theirs-{thing}"), "", "counted");
            }
            object.let_pushes_go(TOKEN);
            let mut left = things.clone();
            let arrive = async {
                while !left.is_empty() {
                    left.retain(|thing| {
                        let steps = tool.steps(thing);
                        let arrived = steps.contains(&step("counted", "theirs"));
                        if arrived {
                            answers.push(tool.answers(thing, Ask::Withdraw));
                        }
                        !arrived
                    });
                    tokio::task::yield_now().await;
                }
            };
            tokio::time::timeout(STEP, arrive)
                .await
                .expect("the other host's events");
            for answer in answers {
                assert_eq!(answered(answer).await.unwrap().len(), 1);
            }
        }
        tool.queues.idle().await;
        let seen = tool.steps.seen_but_news();
        let mut wrong = Vec::new();
        for thing in (0..PUSHES).flat_map(|push| (0..THINGS).map(move |at| format!("{push}-{at}")))
        {
            let of_thing = format!("a-{thing}: ");
            let seen: Vec<&str> = (seen.iter())
                .filter_map(|words| words.strip_prefix(&of_thing))
                .collect();
            let stored = format!("stored theirs-a-{thing}, held true");
            // The request and the event come at one moment, in either order.
            let orders = [[&*stored, "withdraw"], ["withdraw", &*stored]]
                .map(|last| [["count", "claim"], ["count", "claim"], last].concat());
            if !orders.contains(&seen) {
                wrong.push(seen);
            }
        }
        let all = PUSHES * THINGS;
        assert!(wrong.is_empty(), "{} of {all}: {wrong:#?}", wrong.len());
    });
}

#[test]
fn later_messages_while_the_overtaken_ones_wait() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let tool = Tool::on(&store, &tasks).await;
        let [first, second] = overtakes(&object, &tool, "a", "theirs-1").await;
        let third = tool.answers("a", Ask::Withdraw);
        tool.queues.news("a".to_string());
        // The queue of another thing goes on.
        let other = tool.answers("b", Ask::Count);
        until(|| tool.steps("b").len() == 1, "the other decision").await;
        tool.ask("here", Ask::Count).await.unwrap();
        tokio::time::sleep(HELD).await;
        assert_eq!(
            tool.steps.seen(),
            ["a: count", "a: claim", "b: count", "here: count"]
        );
        object.let_pushes_go(TOKEN);
        for answer in [first, second, third, other] {
            assert_eq!(answered(answer).await.unwrap().len(), 1);
        }
        tool.queues.idle().await;
        assert!(tool.steps.count("a: news") > 0, "the news is lost");
        let mut seen = tool.steps.seen_but_news().split_off(4);
        assert_eq!(seen[..2], ["a: count", "a: claim"]);
        let mut seen = seen.split_off(2);
        seen.sort();
        assert_eq!(seen, ["a: stored theirs-1, held true", "a: withdraw"]);
    });
}

#[test]
fn a_stop_while_the_overtaken_ones_wait() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let tool = Tool::on(&store, &tasks).await;
        let [first, second] = overtakes(&object, &tool, "a", "theirs-1").await;
        let third = tool.answers("a", Ask::Withdraw);
        tokio::time::sleep(HELD).await;
        tool.stop().await;
        for answer in [first, second, third] {
            assert_eq!(answered(answer).await, Err(Unanswered::Stopped));
        }
        assert_eq!(tool.steps.seen(), ["a: count", "a: claim"]);
    });
}

#[test]
fn a_shut_store_while_the_overtaken_ones_wait() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let tool = Tool::on(&store, &tasks).await;
        let [first, second] = overtakes(&object, &tool, "a", "theirs-1").await;
        let third = tool.answers("a", Ask::Withdraw);
        tokio::time::sleep(HELD).await;
        store.shut().await.unwrap();
        for answer in [first, second] {
            assert_eq!(answered(answer).await, Err(Unanswered::Stopped));
        }
        assert!(answered(third).await.is_err(), "nobody hears a yes");
        assert_eq!(tool.steps.seen(), ["a: count", "a: claim"]);
    });
}

/// The start's news gives a read, which rests on an event from before the
/// queues opened. Another host's event overtakes that event, and later news
/// comes before the order does. So the overtaken news is dropped for the later
/// one, and nothing but the end of its wait wakes the queue.
#[test]
fn overtaken_news_with_later_news_behind_it() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let ours = Stepped {
            id: "ours-1".to_string(),
            thing: "a".to_string(),
            after: String::new(),
            kind: "counted".to_string(),
            act: String::new(),
            words: String::new(),
            request: String::new(),
        };
        store.commit(vec![ours.into()]).await.unwrap();
        let steps = Steps {
            reads: true,
            ..Steps::default()
        };
        let mut tool = Tool::of(&store, steps, &tasks).await;
        until(|| tool.steps.count("a: news") == 1, "the start's news").await;
        another(&object, "a", "theirs-1", "", "counted");
        until(|| passed_over(&tool, "a"), "the other host's event").await;
        tool.queues.news("a".to_string());
        tokio::time::sleep(HELD).await;
        assert!(tool.no_run(), "the read rests on an event that fell");
        assert_eq!(tool.steps.seen(), ["a: news"]);
        object.let_pushes_go(TOKEN);
        // Each own event that gets its place is news too, which reads again.
        let rests = async {
            loop {
                tokio::select! {
                    run = tool.run() => run.done("seen"),
                    () = tokio::time::sleep(HELD) => {
                        let ordered = ordered(&object).len() == 3;
                        if ordered && tool.queues.waiting().is_empty() {
                            return;
                        }
                    }
                }
            }
        };
        (tokio::time::timeout(STEP, rests).await).expect("the later news is decided");
        tool.queues.idle().await;
        assert_eq!(tool.queues.waiting(), []);
        let seen = tool.steps.seen().split_off(1);
        let count = |words: &str| seen.iter().filter(|seen| *seen == words).count();
        assert!(count("a: news") > 0, "{seen:?}");
        assert!(count("a: read ended: seen") > 0, "{seen:?}");
        assert_eq!(count("a: stored theirs-1, held true"), 1, "{seen:?}");
        let facts = tool.steps("a");
        assert_eq!(facts, [step("counted", "theirs"), step("fact", "seen")]);
    });
}
