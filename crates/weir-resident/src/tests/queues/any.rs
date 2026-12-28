//! Whatever the order of requests, slow, failed and late acts, and kills,
//! each act that began comes to have one end, and its effect takes place at
//! most once (resident-queues).

use proptest::prelude::*;

use super::*;
use crate::kit::{self, Effect, FakeActs, Setup};
use crate::queues::StopPoint;

/// How long, on the paused clock, a round waits for the point of its kill. An
/// act whose every run is late is retried for ever, so the point may not come.
const POINT: Duration = Duration::from_secs(300);

/// How one act goes until the last opening.
#[derive(Clone, Debug)]
struct Goes {
    thing: &'static str,
    /// How long after the last request its own comes.
    after: u64,
    /// How long its run takes, inside its timeout, just past it or for long.
    takes: u64,
    panics: bool,
    effect: Effect,
}

/// Where the queues are killed.
#[derive(Clone, Copy, Debug)]
enum Kill {
    At(StopPoint),
    After(u64),
}

fn goes() -> impl Strategy<Value = Goes> {
    (
        prop::sample::select(vec!["a", "b", "here"]),
        0..3u64,
        prop::sample::select(vec![0, 0, 1, 5, 29, 32, 36, 100]),
        prop::bool::weighted(0.2),
        prop::sample::select(vec![Effect::AtStart, Effect::AtReply, Effect::Never]),
    )
        .prop_map(|(thing, after, takes, panics, effect)| Goes {
            thing,
            after,
            takes,
            panics,
            effect,
        })
}

fn kill() -> impl Strategy<Value = Kill> {
    prop_oneof![
        prop::sample::select(vec![
            StopPoint::BeforeCommit,
            StopPoint::BeforeRun,
            StopPoint::BeforeEndCommit,
            StopPoint::BeforeNews,
        ])
        .prop_map(Kill::At),
        (0..45u64).prop_map(Kill::After),
    ]
}

/// Runs each round of `rounds` to its kill, and then lets every act end.
async fn goes_through(kit: Kit, rounds: Vec<(Vec<Goes>, Kill)>) {
    let store = kits(&kit).await;
    let acts = FakeActs::<Steps>::of(&kit);
    let opened = || {
        let steps = Steps {
            retries: true,
            ..Steps::default()
        };
        let stores = Stores {
            store: store.clone(),
            host: None,
        };
        kit.queues(stores, steps, StepRecords, acts.clone(), vec![])
    };
    let mut asked = Vec::new();
    for (round, (goes, kill)) in rounds.into_iter().enumerate() {
        let queues = opened().await;
        if let Kill::At(point) = kill {
            queues.kill_at(point);
        }
        for (at, goes) in goes.into_iter().enumerate() {
            tokio::time::sleep(Duration::from_secs(goes.after)).await;
            let id = format!("push-{round}-{at}");
            let script = if goes.panics {
                acts.panic(&id, "no route")
            } else {
                acts.reply(&id, "pushed".to_string())
            };
            script
                .after(Duration::from_secs(goes.takes))
                .effect(goes.effect);
            drop(queues.request(goes.thing.into(), new_id(), Ask::Begin(act(&id))));
            queues.news(goes.thing.into());
            asked.push((id, goes));
        }
        match kill {
            Kill::At(_) => {
                let _ = tokio::time::timeout(POINT, queues.killed()).await;
            }
            Kill::After(time) => tokio::time::sleep(Duration::from_secs(time)).await,
        }
        queues.kill().await;
    }
    // From here on each act that runs answers at once.
    for (id, goes) in &asked {
        acts.reply(id, "pushed".to_string()).effect(goes.effect);
    }
    let queues = opened().await;
    queues.idle().await;
    let effects = acts.effects();
    for (id, goes) in &asked {
        let tables = store.tables().expect("the store is open");
        let state = StepRecords.state(&tables, &goes.thing.to_string()).unwrap();
        let count = |kind: &str| {
            let is = |step: &&Stepped| step.kind == kind && step.act == *id;
            state.steps.iter().filter(is).count()
        };
        let done = effects.iter().filter(|effect| *effect == id).count();
        assert!(count("began") <= 1, "{id} began twice");
        assert_eq!(count("ended"), count("began"), "the ends of {id}");
        assert!(done <= count("began"), "{id} took effect {done} times");
    }
}

/// One request of a round.
#[derive(Clone, Debug)]
struct Asked {
    thing: &'static str,
    /// Whether it begins an act, or else counts.
    begins: bool,
    /// How long after the last of the round it first comes, and then how long
    /// after that each repeat does.
    comes: Vec<u64>,
}

fn requests() -> impl Strategy<Value = Asked> {
    (
        prop::sample::select(vec!["a", "b", "here"]),
        any::<bool>(),
        prop::collection::vec(0..3u64, 1..4),
    )
        .prop_map(|(thing, begins, comes)| Asked {
            thing,
            begins,
            comes,
        })
}

/// Makes each request of each round as often as it comes, each round to its
/// kill, and then each once more, and holds that each was done once.
async fn repeats_through(kit: Kit, rounds: Vec<(Vec<Asked>, Kill)>) {
    let store = kits(&kit).await;
    let acts = FakeActs::<Steps>::of(&kit);
    let opened = || {
        let steps = Steps {
            retries: true,
            ..Steps::default()
        };
        let stores = Stores {
            store: store.clone(),
            host: None,
        };
        kit.queues(stores, steps, StepRecords, acts.clone(), vec![])
    };
    let of = |id: &str, begins: bool| match begins {
        true => Ask::Begin(act(&format!("push-{id}"))),
        false => Ask::Count,
    };
    let mut asked = Vec::new();
    let mut answers = Vec::new();
    for (round, (requests, kill)) in rounds.into_iter().enumerate() {
        let queues = opened().await;
        if let Kill::At(point) = kill {
            queues.kill_at(point);
        }
        for (at, asks) in requests.into_iter().enumerate() {
            let id = format!("{round}-{at}");
            acts.reply(&format!("push-{id}"), "pushed".to_string())
                .after(Duration::from_secs(2));
            for gap in asks.comes {
                tokio::time::sleep(Duration::from_secs(gap)).await;
                let request = of(&id, asks.begins);
                let answer = queues.request(asks.thing.into(), id.clone(), request);
                answers.push((id.clone(), tokio::spawn(answer)));
            }
            queues.news(asks.thing.into());
            asked.push((id, asks.thing, asks.begins));
        }
        match kill {
            Kill::At(_) => {
                let _ = tokio::time::timeout(POINT, queues.killed()).await;
            }
            Kill::After(time) => tokio::time::sleep(Duration::from_secs(time)).await,
        }
        queues.kill().await;
    }
    let queues = opened().await;
    for (id, thing, begins) in &asked {
        let answer = queues.request((*thing).into(), id.clone(), of(id, *begins));
        answers.push((id.clone(), tokio::spawn(answer)));
    }
    queues.idle().await;
    let mut got: Vec<(String, Vec<String>)> = Vec::new();
    for (id, answer) in answers {
        if let Ok(events) = answer.await.unwrap() {
            got.push((id, events.into_iter().map(|step| step.id).collect()));
        }
    }
    for (id, thing, begins) in asked {
        let tables = store.tables().expect("the store is open");
        let state = StepRecords.state(&tables, &thing.to_string()).unwrap();
        let of_it = state.steps.iter().filter(|step| step.request == id);
        let held: Vec<String> = of_it.map(|step| step.id.clone()).collect();
        assert_eq!(held.len(), 1, "the events of the request {id}");
        let mut answers = got.iter().filter(|(of, _)| *of == id).peekable();
        assert!(answers.peek().is_some(), "nobody was answered of {id}");
        for (_, events) in answers {
            assert_eq!(*events, held, "an answer of {id}");
        }
        let push = format!("push-{id}");
        let began = |step: &&Stepped| step.kind == "began" && step.act == push;
        let begun = state.steps.iter().filter(began).count();
        assert_eq!(begun, usize::from(begins), "{push} began {begun} times");
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 32,
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    /// 32 cases, which take some seconds, each of one to three kills with one
    /// to four acts before each.
    #[test]
    fn any_order_of_acts_and_kills(
        rounds in prop::collection::vec(
            (prop::collection::vec(goes(), 1..5), kill()),
            1..4,
        )
    ) {
        kit::run(Setup::default(), |kit| goes_through(kit, rounds));
    }

    /// 32 cases, which take some seconds, each of one to three kills with one
    /// to four requests before each, and each of those made one to three
    /// times.
    #[test]
    fn any_order_of_repeats_and_kills(
        rounds in prop::collection::vec(
            (prop::collection::vec(requests(), 1..5), kill()),
            1..4,
        )
    ) {
        kit::run(Setup::default(), |kit| repeats_through(kit, rounds));
    }
}
