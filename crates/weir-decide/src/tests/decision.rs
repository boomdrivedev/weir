//! A decision of a small tool, tested with this crate alone, and each part
//! of a decision read back (resident-queues).

use std::time::Duration;

use crate::{Act, Decide, Decision, End, Message, Step};

/// A tool that counts what a thing holds, and sends it.
struct Counts;

#[derive(Clone, Debug, PartialEq)]
enum Event {
    Counted(u32),
    Sending(String),
    Sent(String),
}

/// What a thing's events give.
struct State {
    count: u32,
    sending: Option<String>,
}

enum Request {
    Count,
    Send,
}

/// The act that sends.
fn send(id: &str) -> Act<u32> {
    Act::new(id, Duration::from_secs(30), 7).counted("sends")
}

impl Decide for Counts {
    type Thing = String;
    type State = State;
    type Request = Request;
    type Refusal = String;
    type Event = Event;
    type Job = u32;
    type Outcome = bool;

    fn decide(
        &self,
        thing: &String,
        state: &State,
        message: &Message<Self>,
    ) -> Result<Decision<Self>, String> {
        let decision = Decision::new();
        Ok(match message {
            Message::Request {
                request: Request::Count,
                ..
            } => decision.write(Event::Counted(state.count + 1)),
            Message::Request {
                request: Request::Send,
                ..
            } if state.sending.is_some() => {
                return Err(format!("{thing} is being sent"));
            }
            // The act takes the request's id, so the event holds it.
            Message::Request {
                id,
                request: Request::Send,
            } => decision.begin(Event::Sending(id.clone()), send(id)),
            Message::Ended {
                act,
                end: End::Done(true),
            } => decision.write(Event::Sent(act.id().to_string())),
            Message::Ended { act, .. } | Message::Unfinished(act) => decision.retry(act.clone()),
            Message::Stored(_) | Message::News | Message::EventsConfirmed => decision,
        })
    }

    fn unfinished(&self, state: &State) -> Vec<Act<u32>> {
        state.sending.iter().map(|id| send(id)).collect()
    }
}

#[test]
fn a_decision_tested_alone() {
    let thing = "a".to_string();
    let decide = |state: &State, message| Counts.decide(&thing, state, &message);
    let free = State {
        count: 4,
        sending: None,
    };
    let asks = |id: &str, request| Message::Request {
        id: id.to_string(),
        request,
    };
    let counted = decide(&free, asks("count-1", Request::Count)).unwrap();
    assert_eq!(counted.events().collect::<Vec<_>>(), [&Event::Counted(5)]);
    assert_eq!(counted.acts().count(), 0);

    let began = decide(&free, asks("send-1", Request::Send)).unwrap();
    assert_eq!(
        began.events().collect::<Vec<_>>(),
        [&Event::Sending("send-1".into())]
    );
    assert_eq!(began.acts().collect::<Vec<_>>(), [&send("send-1")]);

    let sending = State {
        count: 4,
        sending: Some("send-1".into()),
    };
    let refused = decide(&sending, asks("send-2", Request::Send));
    assert_eq!(refused.err().unwrap(), "a is being sent");
    assert_eq!(Counts.unfinished(&sending), [send("send-1")]);
    let ended = Message::Ended {
        act: send("send-1"),
        end: End::Done(true),
    };
    let ended = decide(&sending, ended).unwrap();
    assert_eq!(
        ended.events().collect::<Vec<_>>(),
        [&Event::Sent("send-1".into())]
    );
}

#[test]
fn each_part_of_a_decision_is_read_back() {
    let decision: Decision<Counts> = Decision::new()
        .write_on_host(Event::Counted(1))
        .write(Event::Counted(2))
        .begin(Event::Sending("send-1".into()), send("send-1"))
        .retry(send("send-2"))
        .read(Act::new("read-1", Duration::MAX, 9));
    let [Step::WriteOnHost(host), Step::Write(own), Step::Begin(event, act), Step::Retry(retry), Step::Read(read)] =
        decision.steps()
    else {
        panic!("the decision's parts are not in their order");
    };
    assert_eq!((host, own), (&Event::Counted(1), &Event::Counted(2)));
    assert_eq!(event, &Event::Sending("send-1".into()));
    assert_eq!(
        (act.id(), retry.id(), read.id()),
        ("send-1", "send-2", "read-1")
    );
    assert_eq!(act.timeout(), Duration::from_secs(30));
    assert_eq!((act.limit(), read.limit()), (Some("sends"), None));
    assert_eq!((act.job(), read.job()), (&7, &9));
    assert_eq!(decision.events().count(), 3);
    assert_eq!(decision.acts().count(), 3);
    assert_eq!(decision.into_steps().len(), 5);
    assert!(Decision::<Counts>::default().steps().is_empty());
}
