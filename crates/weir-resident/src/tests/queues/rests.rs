//! A decision with no event waits for the events that it rests on
//! (resident-queues).

use std::sync::atomic::AtomicBool;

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
fn a_second_begin_of_an_act_whose_begin_stands() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let mut tool = Tool::on(&store, &tasks).await;
        let first = tool.answers("a", Ask::Begin(act("push-1")));
        let second = tool.answers("a", Ask::Begin(act("push-1")));
        until(
            || tool.steps.count("a: begin push-1") == 2,
            "both decisions",
        )
        .await;
        tokio::time::sleep(HELD).await;
        assert!(!second.is_finished(), "the begin can still fall");
        object.let_pushes_go(TOKEN);
        assert_eq!(answered(first).await.unwrap().len(), 1);
        let words = failed(answered(second).await);
        assert!(words.contains("`push-1`"), "{words}");
        assert_eq!(tool.steps.count("a: begin push-1"), 2);
        let _run = tool.run().await;
        assert!(tool.no_run(), "the act runs twice");
        assert_eq!(tool.steps("a"), [step("began", "")]);
    });
}

/// Another host claims the thing first, so the request that began the act is
/// refused as it is decided again, and the act's place is free for the second.
#[test]
fn a_second_begin_of_an_act_whose_begin_fell() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let mut tool = Tool::on(&store, &tasks).await;
        let first = tool.answers("a", Ask::BeginUnclaimed(act("push-1")));
        let second = tool.answers("a", Ask::Begin(act("push-1")));
        let begins = || tool.steps.count("a: begin push-1");
        until(|| begins() == 2, "both decisions").await;
        another(&object, "a", "theirs-1", "", "claimed");
        object.let_pushes_go(TOKEN);
        let why = "a is claimed by theirs-1".to_string();
        assert_eq!(answered(first).await, Err(Unanswered::Refused(why)));
        let began = answered(second).await.expect("the act's place is free");
        assert_eq!((began.len(), began[0].kind.as_str()), (1, "began"));
        tool.run().await.done("pushed");
        tool.queues.idle().await;
        assert!(tool.no_run(), "the act ran twice");
        assert_eq!(
            tool.steps.seen_but_confirmed(),
            [
                "a: begin push-1",
                "a: begin push-1",
                "a: begin push-1",
                "a: begin push-1",
                "a: stored theirs-1, held true",
                "a: push-1 ended: pushed",
            ]
        );
    });
}

#[test]
fn a_second_begin_while_the_acts_end_waits() {
    with_object(|object, store, tasks| async move {
        let mut tool = Tool::on(&store, &tasks).await;
        tool.ask("a", Ask::Begin(act("push-1"))).await.unwrap();
        let run = tool.run().await;
        object.hold_pushes_of(TOKEN);
        run.done("pushed");
        until(|| tool.steps("a").len() == 2, "the end in the tables").await;
        let second = tool.answers("a", Ask::Begin(act("push-1")));
        until(
            || tool.steps.count("a: begin push-1") == 2,
            "the second decision",
        )
        .await;
        object.let_pushes_go(TOKEN);
        let words = failed(answered(second).await);
        assert!(words.contains("`push-1`"), "{words}");
        assert!(words.contains("its end did not stand"), "{words}");
        assert!(!words.contains("no recorded end"), "{words}");
        assert!(tool.no_run(), "the act runs twice");
    });
}

#[test]
fn a_second_begin_on_a_state_with_no_event_that_waits() {
    with_object(|object, store, tasks| async move {
        let mut tool = Tool::on(&store, &tasks).await;
        tool.ask("a", Ask::Begin(act("push-1"))).await.unwrap();
        let _run = tool.run().await;
        object.hold_pushes_of(TOKEN);
        // An event of another thing that waits holds nobody.
        let other = tool.answers("b", Ask::Count);
        until(|| tool.steps("b").len() == 1, "the other decision").await;
        let words = failed(answered(tool.answers("a", Ask::Begin(act("push-1")))).await);
        assert!(words.contains("`push-1`"), "{words}");
        assert!(!other.is_finished());
        assert!(tool.no_run(), "the act runs twice");
        assert_eq!(tool.steps("a"), [step("began", "")]);
    });
}

#[test]
fn an_unknown_limit_on_a_state_with_an_event_that_waits() {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let tool = Tool::on(&store, &tasks).await;
        let first = tool.answers("a", Ask::Count);
        let limited = act("push-1").counted("none");
        let words = failed(answered(tool.answers("a", Ask::Begin(limited))).await);
        assert!(words.contains("`none`"), "{words}");
        assert!(!first.is_finished());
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
        assert_eq!(ordered(&object).len(), 2, "the read's own event stands too");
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
            request: String::new(),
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

/// [`StepRecords`], but that one read of a state, once `cuts` asks for it, goes
/// on until another host's event of `c` is in the tables, and then lacks every step,
/// as a read does that meets LiveStore between its taking back of the events
/// that wait and its applying of them again.
struct Cut {
    cuts: Arc<AtomicBool>,
}

impl Records<Steps> for Cut {
    fn things(&self, tables: &Tables) -> Result<Vec<String>, String> {
        StepRecords.things(tables)
    }

    fn state(&self, tables: &Tables, thing: &String) -> Result<State, String> {
        if !self.cuts.swap(false, Ordering::Relaxed) {
            return StepRecords.state(tables, thing);
        }
        let ends = std::time::Instant::now() + STEP;
        while std::time::Instant::now() < ends {
            if !StepRecords
                .state(tables, &"c".to_string())?
                .steps
                .is_empty()
            {
                return Ok(State {
                    steps: Vec::new(),
                    waiting: Vec::new(),
                });
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        Err("the other host's event did not come".to_string())
    }

    fn event(&self, event: &Stepped) -> Result<EventInput, String> {
        StepRecords.event(event)
    }

    fn stored(&self, event: &Logged) -> Option<(String, Stepped)> {
        StepRecords.stored(event)
    }

    fn confirm(&self, thing: &String) -> Confirm {
        StepRecords.confirm(thing)
    }

    fn applied(&self, tables: &Tables, of: &String, events: &[Stepped]) -> Result<bool, String> {
        StepRecords.applied(tables, of, events)
    }

    fn cause(&self, event: &Stepped) -> Option<String> {
        StepRecords.cause(event)
    }

    fn answered(
        &self,
        tables: &Tables,
        host: Option<&Tables>,
        thing: &String,
        id: &str,
    ) -> Result<Vec<Stepped>, String> {
        StepRecords.answered(tables, host, thing, id)
    }
}

/// A request of `thing` counts one step that waits for the order, though its
/// first read of the state met the step as it was taken back.
fn reads_a_cut_state(thing: &'static str) {
    with_object(|object, store, tasks| async move {
        object.hold_pushes_of(TOKEN);
        let ours = Stepped {
            id: "ours-1".to_string(),
            thing: thing.to_string(),
            after: String::new(),
            kind: "counted".to_string(),
            act: String::new(),
            words: String::new(),
            request: String::new(),
        };
        store.commit(vec![ours.into()]).await.unwrap();
        let cuts = Arc::new(AtomicBool::new(false));
        let records = Cut { cuts: cuts.clone() };
        let steps = Steps::default();
        let (runs, _runs) = mpsc::unbounded_channel();
        let (checks, _checks) = mpsc::unbounded_channel();
        let hands = Hands { runs, checks };
        let stores = Stores {
            store: store.clone(),
            host: None,
        };
        let queues = Queues::open(stores, steps.clone(), records, hands, vec![], &tasks)
            .await
            .expect("the queues open");
        let news = format!("{thing}: news");
        until(|| steps.count(&news) == 1, "the start's news").await;
        cuts.store(true, Ordering::Relaxed);
        let asked = tokio::spawn(queues.request(thing.to_string(), new_id(), Ask::Count));
        until(|| !cuts.load(Ordering::Relaxed), "the read").await;
        another(&object, "c", "theirs-1", "", "counted");
        let count = format!("{thing}: count");
        until(|| steps.count(&count) == 1, "the decision").await;
        object.let_pushes_go(TOKEN);
        let wrote = answered(asked).await.unwrap();
        assert_eq!(wrote[0].words, "2", "the state lacked the step");
        assert_eq!(steps.count(&count), 1);
    });
}

#[test]
fn a_state_read_as_events_are_taken_back() {
    reads_a_cut_state("a");
}

#[test]
fn a_state_that_stands_on_commit_read_as_events_are_taken_back() {
    reads_a_cut_state("here");
}
