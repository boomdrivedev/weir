//! Whatever the order of requests, news, another host's events, pushes and
//! restarts, every queue comes to rest and what [`model`] says holds
//! (resident-queues).
//!
//! A seed draws a [`Plan`] by proptest, and the plan runs in the kit on its
//! paused clock, on a store that syncs with [`object::Object`]. A failure
//! gives the seed, and the plan that proptest shrank from its own. The calls
//! on the blocking pool can still end in another order, so a seed gives the
//! same plan each time and nearly always the same order.
//!
//! The gate runs [`SEEDS`]. To run others, name them:
//! `WEIR_RESIDENT_SEEDS=1000..2000`.

use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::atomic::AtomicUsize;

use futures::FutureExt;
use proptest::prelude::*;
use proptest::test_runner::{RngAlgorithm, TestRng, TestRunner};

use super::*;
use crate::kit::{self, Setup};
use crate::queues::Unanswered;
use crate::store::open_with;

mod model;
mod object;

use model::{Got, Left, Noted, Of, Run};
use object::{Goes, Object, Push};

/// The seeds that the gate runs, which take a few seconds.
const SEEDS: Range<u64> = 0..200;

/// How long on the paused clock everything has to come to rest.
const REST: Duration = Duration::from_secs(300);

/// How often a run looks whether a queue stopped, and for how many looks in a
/// row a message may be left with nothing that runs and nothing that waits.
const LOOKS_EVERY: Duration = Duration::from_millis(50);
const LOOKS: usize = 100;

/// The things of a plan. The events of the last one stand on commit.
const THINGS: [&str; 3] = ["a", "b", "here"];

/// What a plan does next.
#[derive(Clone, Copy, Debug)]
enum Does {
    /// A request that writes a step.
    Count,
    /// A request that writes a step, or is refused where one stands.
    Claim,
    /// A request that is answered with no step.
    Look,
    /// A request that begins an act that takes so many milliseconds.
    Begin(u64),
    /// The same for the act that the last such request of the thing named, in
    /// this opening or an earlier one.
    Again(u64),
    /// The outside changes, and news of it comes.
    News,
    /// Another host writes a step, late or not.
    Theirs { late: bool },
}

/// What is in the log before an opening that the queues did not write.
#[derive(Clone, Copy, Debug)]
enum Before {
    /// A step of this host, as one of a caller of the served store.
    Ours,
    /// A step of another host.
    Theirs,
}

/// How an opening of the queues ends, but for the last.
#[derive(Clone, Copy, Debug)]
enum Ends {
    Stop,
    Kill,
    /// A stop, and the store is shut and opened again.
    Shut,
}

/// One opening of the queues.
#[derive(Clone, Debug)]
struct Round {
    before: Vec<(usize, Before)>,
    /// Each comes so many milliseconds after the last.
    does: Vec<(u64, usize, Does)>,
    /// How long after the last the opening ends.
    after: u64,
    ends: Ends,
}

/// What one run does.
#[derive(Clone, Debug)]
struct Plan {
    pushes: Vec<Push>,
    /// How long a read of the outside takes.
    reads: u64,
    rounds: Vec<Round>,
}

fn plans() -> impl Strategy<Value = Plan> {
    let thing = || prop::sample::select(vec![0, 0, 0, 0, 0, 1, 2]);
    let gap = || prop::sample::select(vec![0, 0, 0, 1, 2, 5, 20, 100, 1000]);
    let push = (
        prop::sample::select(vec![0, 1, 5, 50, 500, 500, 3000, 3000]),
        prop::sample::select(vec![
            Goes::Taken,
            Goes::Taken,
            Goes::Taken,
            Goes::Unanswered,
            Goes::Lost,
        ]),
    )
        .prop_map(|(after, goes)| Push { after, goes });
    let does = prop_oneof![
        2 => Just(Does::Count),
        1 => Just(Does::Claim),
        1 => Just(Does::Look),
        2 => prop::sample::select(vec![0, 3, 200, 5000]).prop_map(Does::Begin),
        2 => prop::sample::select(vec![0, 3, 200, 5000]).prop_map(Does::Again),
        7 => Just(Does::News),
        4 => prop::bool::weighted(0.1).prop_map(|late| Does::Theirs { late }),
    ];
    let before = prop_oneof![2 => Just(Before::Ours), 1 => Just(Before::Theirs)];
    let ends = prop::sample::select(vec![Ends::Stop, Ends::Kill, Ends::Shut]);
    let round = (
        prop::collection::vec((thing(), before), 0..3),
        prop::collection::vec((gap(), thing(), does), 1..14),
        gap(),
        ends,
    )
        .prop_map(|(before, does, after, ends)| Round {
            before,
            does,
            after,
            ends,
        });
    (
        prop::collection::vec(push, 0..12),
        prop::sample::select(vec![0, 2, 300]),
        prop::collection::vec(round, 1..4),
    )
        .prop_map(|(pushes, reads, rounds)| Plan {
            pushes,
            reads,
            rounds,
        })
}

/// What a request asks.
struct Asks {
    does: Does,
    /// The act that it begins, where it begins one.
    act: String,
}

/// How long an act takes, in milliseconds.
type Takes = u64;

/// The function under test, which notes each of its runs.
struct Notes {
    noted: Arc<Mutex<Vec<Noted>>>,
    reads: u64,
}

impl Decide for Notes {
    type Thing = String;
    type State = State;
    type Request = Asks;
    type Refusal = String;
    type Event = Stepped;
    type Job = Takes;
    type Outcome = String;

    fn decide(
        &self,
        thing: &String,
        state: &State,
        message: &Message<Self>,
    ) -> Result<Decision<Self>, String> {
        let of_request = match message {
            Message::Request { id, .. } => id.clone(),
            _ => String::new(),
        };
        let step = |kind: &str, act: &str, words: &str| Stepped {
            id: format!("step-{}", NEXT.fetch_add(1, Ordering::Relaxed)),
            thing: thing.clone(),
            after: state
                .steps
                .last()
                .map(|step| step.id.clone())
                .unwrap_or_default(),
            kind: kind.to_string(),
            act: act.to_string(),
            words: words.to_string(),
            request: of_request.clone(),
        };
        let decision = Decision::new();
        // The act that a decision begins though the state holds it begun with
        // no end, so that weir has to refuse it.
        let mut begun = None;
        let (of, answer) = match message {
            Message::Request {
                id,
                request: Asks { does, act },
            } => {
                let answer = match does {
                    Does::Claim if state.claim().is_some() => Err("it is claimed".to_string()),
                    Does::Claim => Ok(decision.write(step("claimed", "", id))),
                    Does::Begin(_) | Does::Again(_) if state.has_ended(act) => {
                        Err("the act has ended".to_string())
                    }
                    Does::Begin(takes) | Does::Again(takes) => {
                        begun = state.open().find(|step| step.act == *act);
                        let act = Act::new(act.clone(), TIMEOUT, *takes);
                        Ok(decision.begin(step("began", act.id(), id), act))
                    }
                    Does::Look => Ok(decision),
                    Does::Count | Does::News | Does::Theirs { .. } => {
                        Ok(decision.write(step("counted", "", id)))
                    }
                };
                (Of::Request(id.clone()), answer)
            }
            Message::Ended { act, end } => {
                let words = words_of(end);
                let kind = if act.id() == "read" { "fact" } else { "ended" };
                // A fact that is as the last one is not written, or the news of
                // its own event would have it read and write for ever.
                let value = |words: &str| words.split_once(':').map(|(_, value)| value.to_string());
                let mut facts = state.steps.iter().filter(|step| step.kind == "fact");
                let last = facts.next_back().and_then(|fact| value(&fact.words));
                let answer = if kind == "fact" && last.is_some() && last == value(&words) {
                    decision
                } else {
                    decision.write(step(kind, act.id(), &words))
                };
                (Of::Ended(format!("{} {words}", act.id())), Ok(answer))
            }
            Message::Unfinished(act) => (
                Of::Unfinished(act.id().to_string()),
                Ok(decision.retry(act.clone())),
            ),
            Message::Stored(step) => (Of::Stored(step.id.clone()), Ok(decision)),
            Message::News => {
                let read = Act::new("read", TIMEOUT, self.reads);
                (Of::News, Ok(decision.read(read)))
            }
        };
        let wrote = answer
            .as_ref()
            .ok()
            .filter(|_| begun.is_none())
            .and_then(|decision| decision.events().next());
        self.noted.lock().unwrap().push(Noted::Ran(Run {
            thing: thing.clone(),
            of,
            state: state.steps.iter().map(|step| step.id.clone()).collect(),
            wrote: wrote.map(|step: &Stepped| step.id.clone()),
            begun: begun.map(|step| step.act.clone()),
            waiting: state.waiting.clone(),
        }));
        answer
    }

    fn unfinished(&self, state: &State) -> Vec<Act<Takes>> {
        let open = state.open();
        open.map(|step| Act::new(step.act.clone(), TIMEOUT, 0))
            .collect()
    }

    fn still_wait(&self, state: &mut State, waiting: Vec<Stepped>) {
        state.waiting = waiting.into_iter().map(|step| step.id).collect();
    }
}

/// [`StepRecords`], for [`Notes`].
struct NoteRecords;

impl Records<Notes> for NoteRecords {
    fn things(&self, tables: &Tables) -> Result<Vec<String>, String> {
        StepRecords.things(tables)
    }

    fn state(&self, tables: &Tables, thing: &String) -> Result<State, String> {
        StepRecords.state(tables, thing)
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

/// The outside, which outlives the queues.
#[derive(Clone, Default)]
struct Outside(Arc<Holds>);

#[derive(Default)]
struct Holds {
    values: Mutex<BTreeMap<String, u64>>,
    effects: Mutex<Vec<String>>,
    reads: AtomicU32,
    running: AtomicUsize,
}

/// One run that goes on, until it drops.
struct Goings<'a>(&'a AtomicUsize);

impl Drop for Goings<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

impl Acts<Notes> for Outside {
    /// A read takes its value as it starts, so a later change needs another.
    async fn run(&self, thing: &String, act: &Act<Takes>, _: Running) -> String {
        self.0.running.fetch_add(1, Ordering::Relaxed);
        let _goes_on = Goings(&self.0.running);
        let value = self.0.values.lock().unwrap().get(thing).copied();
        if act.id() != "read" {
            self.0.effects.lock().unwrap().push(act.id().to_string());
        }
        tokio::time::sleep(Duration::from_millis(*act.job())).await;
        if act.id() != "read" {
            return "done".to_string();
        }
        let read = self.0.reads.fetch_add(1, Ordering::Relaxed);
        format!("{read}:{}", value.unwrap_or_default())
    }

    async fn check(&self, _: &String, act: &Act<Takes>, _: Running) -> Checked<String> {
        let effects = self.0.effects.lock().unwrap();
        if effects.iter().any(|done| done == act.id()) {
            Checked::Happened("done".to_string())
        } else {
            Checked::NotDone
        }
    }
}

/// The store of steps in the kit's folder, synced with `object`.
async fn opened(kit: &Kit, object: &Object) -> Arc<OpenStore> {
    let mut opening = Opening::new(
        &folders(kit.state()),
        "steps",
        DRIVE,
        schema(),
        spoken(),
        build(),
    );
    opening.given = Some(Given {
        origin: Origin::of_address("https://object.example").unwrap(),
        principal: "principal-1".to_string(),
        tokens: Arc::new(Named),
    });
    let tracker = kit.tasks().tracker();
    let stop = kit.tasks().token().child_token();
    let store = open_with(opening, tracker, stop, |_, _| object.constructor());
    Arc::new(store.await.expect("the store opens"))
}

/// The ids of the steps of `thing` in the tables of `store`.
fn held(store: &OpenStore, thing: &str) -> Vec<String> {
    let tables = store.tables().expect("the store is open");
    let state = StepRecords.state(&tables, &thing.to_string()).unwrap();
    state.steps.into_iter().map(|step| step.id).collect()
}

/// Looks until it is dropped whether a queue stopped with a message left: one
/// that nothing runs for and that no wait shows.
async fn watches(queues: Queues<Notes>, outside: Outside, faults: Arc<Mutex<Vec<String>>>) {
    let mut looks = 0;
    loop {
        tokio::time::sleep(LOOKS_EVERY).await;
        let stopped = queues.waiting().is_empty()
            && queues.idle().now_or_never().is_none()
            && outside.0.running.load(Ordering::Relaxed) == 0;
        looks = if stopped { looks + 1 } else { 0 };
        if looks == LOOKS {
            let words = "a message is left, nothing runs, and nothing says that it waits";
            faults.lock().unwrap().push(words.to_string());
        }
    }
}

/// Runs `plan`, and gives each fault that it met.
async fn goes_through(kit: Kit, plan: Plan) -> Vec<String> {
    let object = Object::new(plan.pushes);
    let outside = Outside::default();
    let noted: Arc<Mutex<Vec<Noted>>> = Arc::default();
    let faults: Arc<Mutex<Vec<String>>> = Arc::default();
    let note = |what: Noted| noted.lock().unwrap().push(what);
    let mut store = opened(&kit, &object).await;
    let mut answers = Vec::new();
    // The act that each thing's last request to begin one named.
    let mut named: BTreeMap<String, String> = BTreeMap::new();
    let mut count = 0;
    let mut next = || {
        count += 1;
        count
    };
    let rounds = plan.rounds.len();
    for (number, round) in plan.rounds.into_iter().enumerate() {
        for (thing, before) in round.before {
            let thing = THINGS[thing];
            let id = format!("before-{}", next());
            match before {
                Before::Theirs => {
                    note(Noted::Theirs {
                        thing: thing.to_string(),
                        id: id.clone(),
                    });
                    object.another(thing, &id, false);
                }
                Before::Ours => {
                    let step = Stepped {
                        after: held(&store, thing).pop().unwrap_or_default(),
                        id,
                        thing: thing.to_string(),
                        kind: "counted".to_string(),
                        act: String::new(),
                        words: String::new(),
                        request: String::new(),
                    };
                    store.commit(vec![step.into()]).await.unwrap();
                }
            }
        }
        let tasks = kit.tasks().scope();
        let things = StepRecords.things(&store.tables().unwrap()).unwrap();
        note(Noted::Opened(things));
        let stores = Stores {
            store: store.clone(),
            host: None,
        };
        let decide = Notes {
            noted: noted.clone(),
            reads: plan.reads,
        };
        let queues = Queues::open(stores, decide, NoteRecords, outside.clone(), vec![], &tasks)
            .await
            .expect("the queues open");
        let watching = tokio::spawn(watches(queues.clone(), outside.clone(), faults.clone()));
        let mut asked = Vec::new();
        for (gap, thing, does) in round.does {
            if gap > 0 {
                tokio::time::sleep(Duration::from_millis(gap)).await;
            }
            let thing = THINGS[thing].to_string();
            match does {
                Does::News => {
                    *(outside.0.values.lock().unwrap())
                        .entry(thing.clone())
                        .or_default() += 1;
                    note(Noted::News {
                        thing: thing.clone(),
                        held: held(&store, &thing),
                    });
                    queues.news(thing);
                }
                Does::Theirs { late } => {
                    let id = format!("theirs-{}", next());
                    note(Noted::Theirs {
                        thing: thing.clone(),
                        id: id.clone(),
                    });
                    object.another(&thing, &id, late);
                }
                Does::Count | Does::Claim | Does::Look | Does::Begin(_) | Does::Again(_) => {
                    let id = format!("ask-{}", next());
                    let act = match does {
                        Does::Again(_) => named.get(&thing).cloned(),
                        _ => None,
                    };
                    let act = act.unwrap_or_else(|| format!("act-{id}"));
                    if let Does::Begin(_) | Does::Again(_) = does {
                        named.insert(thing.clone(), act.clone());
                    }
                    let answer = queues.request(thing, id.clone(), Asks { does, act });
                    asked.push((id, tokio::spawn(answer)));
                }
            }
        }
        if number + 1 == rounds {
            rests(&store, &object, &queues, &faults).await;
            tasks.stop(STEP).await.expect("the queues stop");
        } else {
            tokio::time::sleep(Duration::from_millis(round.after)).await;
            if let Ends::Kill = round.ends {
                queues.kill();
                tasks.ended().await;
            } else {
                tasks.stop(STEP).await.expect("the queues stop");
            }
        }
        watching.abort();
        let _ = watching.await;
        // Killed queues hold the requests that waited until they drop.
        drop(queues);
        for (id, answer) in asked {
            let got = match tokio::time::timeout(STEP, answer).await {
                Err(_) => Got::Silence,
                Ok(answer) => match answer.expect("the caller's task") {
                    Ok(steps) => Got::Yes(steps.into_iter().map(|step| step.id).collect()),
                    Err(Unanswered::Refused(_)) => Got::Refused,
                    Err(Unanswered::Stopped) => Got::Stopped,
                    Err(Unanswered::Failed(words)) => Got::Failed(words),
                },
            };
            answers.push((id, number, got));
        }
        if number + 1 < rounds && matches!(round.ends, Ends::Shut) {
            store.shut().await.expect("the store shuts");
            store = opened(&kit, &object).await;
        }
    }
    let left = Left {
        noted: noted.lock().unwrap().clone(),
        answers,
        log: object.log(),
        tables: (THINGS.iter())
            .map(|thing| (thing.to_string(), held(&store, thing)))
            .collect(),
        effects: outside.0.effects.lock().unwrap().clone(),
        outside: outside.0.values.lock().unwrap().clone(),
    };
    let mut faults = std::mem::take(&mut *faults.lock().unwrap());
    faults.extend(model::faults(&left));
    if !faults.is_empty() {
        faults.push("what was noted:".to_string());
        faults.extend(left.noted.iter().map(|noted| format!("  {noted:?}")));
    }
    faults
}

/// Waits until the store holds all that the object does, the object has
/// ordered all that the store holds, and every queue is idle with nothing that
/// waits, or says what is not at rest.
async fn rests(
    store: &OpenStore,
    object: &Object,
    queues: &Queues<Notes>,
    faults: &Mutex<Vec<String>>,
) {
    let rested = tokio::time::timeout(REST, async {
        // An act's end is a new event, so it looks until all hold at once.
        let mut looks = 0;
        while looks < 10 {
            tokio::time::sleep(Duration::from_millis(100)).await;
            let ahead = store.ahead().expect("the store is open");
            let still = ahead.pending.is_empty()
                && ahead.placed == object.head()
                && queues.idle().now_or_never().is_some();
            looks = if still { looks + 1 } else { 0 };
        }
    });
    if rested.await.is_err() {
        let ahead = store.ahead().expect("the store is open");
        faults.lock().unwrap().push(format!(
            "after {REST:?} the queues are idle: {}, {:?} waits, {} events wait for their place, and the store holds {} of the object's {}",
            queues.idle().now_or_never().is_some(),
            queues.waiting(),
            ahead.pending.len(),
            ahead.placed,
            object.head(),
        ));
    }
    let waiting = queues.waiting();
    if !waiting.is_empty() {
        faults
            .lock()
            .unwrap()
            .push(format!("{waiting:?} waits at the end"));
    }
}

/// The seeds that `WEIR_RESIDENT_SEEDS` names, as `<first>..<end>`, or
/// [`SEEDS`].
fn seeds() -> Range<u64> {
    let Ok(named) = std::env::var("WEIR_RESIDENT_SEEDS") else {
        return SEEDS;
    };
    let range = named.split_once("..").and_then(|(first, end)| {
        let number = |text: &str| text.trim().parse::<u64>().ok();
        Some(number(first)?..number(end)?)
    });
    range.unwrap_or_else(|| panic!("WEIR_RESIDENT_SEEDS is `{named}`, not `<first>..<end>`"))
}

#[test]
fn any_order_of_events_pushes_and_restarts() {
    let seeds = seeds();
    let next = Mutex::new(seeds.clone());
    let failed: Mutex<BTreeMap<u64, String>> = Mutex::default();
    // Each plan mostly waits for the disk, so some go side by side.
    std::thread::scope(|threads| {
        for _ in 0..4 {
            threads.spawn(|| loop {
                let Some(seed) = next.lock().unwrap().next() else {
                    return;
                };
                if let Err(words) = holds(seed) {
                    failed.lock().unwrap().insert(seed, words);
                }
            });
        }
    });
    let failed = failed.into_inner().unwrap();
    if let Some((seed, words)) = failed.first_key_value() {
        let each: Vec<_> = (failed.iter())
            .map(|(seed, words)| format!("{seed}: {}", words.lines().next().unwrap_or_default()))
            .collect();
        panic!(
            "{} of the seeds {seeds:?} failed:\n{}\nThe seed {seed}: {words}",
            failed.len(),
            each.join("\n")
        );
    }
}

/// Runs the plan of `seed`, or gives the words of its failure on the smallest
/// plan that proptest found.
fn holds(seed: u64) -> Result<(), String> {
    let mut bytes = [0; 32];
    bytes[..8].copy_from_slice(&seed.to_le_bytes());
    let config = ProptestConfig {
        cases: 1,
        failure_persistence: None,
        max_shrink_iters: 200,
        max_shrink_time: 5_000,
        ..ProptestConfig::default()
    };
    let rng = TestRng::from_seed(RngAlgorithm::ChaCha, &bytes);
    TestRunner::new_with_rng(config, rng)
        .run(&plans(), |plan| {
            let faults = kit::run(Setup::default(), |kit| goes_through(kit, plan));
            prop_assert!(faults.is_empty(), "{}", faults.join("\n"));
            Ok(())
        })
        .map_err(|error| error.to_string())
}
