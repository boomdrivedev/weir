//! The queues of a tool's things and the acts beside them (resident-queues).
//! Each test runs in the kit on its paused clock, but those that need the
//! kit's fake cloud or two threads, which run on a real one.
//!
//! The tests' own tool keeps steps. A step is one event of a thing: it
//! counts, begins an act, ends one, holds a fact read from outside or claims
//! the thing. The tables keep each step that they applied. The events of a
//! thing whose name begins with `here` stand on commit, and those of every
//! other thing on sync: each of the latter names the thing's last step, and
//! the tables pass over one whose last step is not the thing's last.

use std::path::Path;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use livestore_schema::{
    Column, EventInput, MaterializeError, Schema, SchemaBuilder, SqlStatement, SqlValue, Table,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use time::OffsetDateTime;
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use weir_attach::{Origin, SyncToken};
use weir_instance::Refused;

use super::{build, folders, Asked};
use crate::check::Spoken;
use crate::children::Halt;
use crate::kit::{Cloud, Kit};
use crate::queues::{
    Act, Acts, Checked, Confirm, Decide, Decision, End, Limit, Message, Permit, Queues, Records,
    Running, Stores, Tables, Waiting,
};
use crate::store::{open, Logged, OpenStore, Opening, HELD_WITHIN};
use crate::sync::{Given, Tokens};
use crate::tasks::Tasks;

mod act;
mod any;
mod aside;
mod both_stores;
mod cause;
mod closed;
mod feed;
mod hang;
mod host_alone;
mod kit;
mod limit;
mod news;
mod ordered;
mod orders;
mod overtaken;
mod permits;
mod read;
mod recorded;
mod refused;
mod repeat;
mod rests;
mod retry;
mod stop;
mod stored;
mod timeout;
mod told;
mod turn;
mod unfinished;
mod whole;

/// How long a test on a real clock waits for a step of its order.
const STEP: Duration = Duration::from_secs(10);

/// How long a test on a real clock looks that nothing comes. A test that
/// this is too short for passes all the same.
const HELD: Duration = Duration::from_millis(50);

/// The timeout of the tests' acts, where a test names none.
const TIMEOUT: Duration = Duration::from_secs(30);

/// The one event of the tests' store: a step of a thing.
#[derive(livestore_schema::Event, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[event(name = "v1.Stepped")]
struct Stepped {
    /// The step's own id, by which the tables know it.
    id: String,
    thing: String,
    /// The thing's last step as this one was decided, for a thing whose
    /// events stand on sync.
    after: String,
    /// `counted`, `began`, `ended`, `fact`, `claimed` or `withdrew`, or
    /// `unfit`, which the store's check refuses, or `breaks`, whose
    /// materializer fails.
    kind: String,
    /// The act that it begins or ends, or an empty text.
    act: String,
    words: String,
    /// The id of the request that it is of, or an empty text.
    request: String,
}

/// The tests' store's schema: each step that the tables applied, in their
/// order. A step written again under its own id takes the place of the first,
/// as a store of a host keeps the last write of a request.
fn schema() -> SchemaBuilder {
    schema_whose_leader(Ok)
}

/// [`schema`], whose tables get what `leader` makes of a step where the leader
/// applies it. The session makes the first call for an event, and the leader
/// the second.
fn schema_whose_leader(
    leader: impl Fn(Stepped) -> Result<Stepped, MaterializeError> + Send + Sync + 'static,
) -> SchemaBuilder {
    let text = |text: String| SqlValue::Text(text);
    let calls = AtomicUsize::new(0);
    Schema::builder()
        .table(
            Table::new("steps")
                .column(Column::text("id").primary_key())
                .column(Column::text("thing"))
                .column(Column::text("kind"))
                .column(Column::text("act"))
                .column(Column::text("words"))
                .column(Column::text("request"))
                .column(Column::integer("place")),
        )
        .materialize::<Stepped, _>(move |step, _| {
            let of_leader = calls.fetch_add(1, Ordering::Relaxed) > 0;
            let step = if of_leader { leader(step)? } else { step };
            let of_here = here(&step.thing);
            if step.kind == "breaks" {
                return Err(MaterializeError::Other("the step breaks".to_string()));
            }
            Ok(SqlStatement::new(
                r#"insert or replace into "steps"
                       ("id", "thing", "kind", "act", "words", "request", "place")
                   select ?1, ?2, ?3, ?4, ?5, ?8,
                       (select coalesce(max("place"), 0) + 1 from "steps")
                   where ?6 = 1 or ?7 = coalesce(
                       (select "id" from "steps" where "thing" = ?2 order by "place" desc limit 1),
                       '')"#,
                vec![
                    text(step.id),
                    text(step.thing),
                    text(step.kind),
                    text(step.act),
                    text(step.words),
                    SqlValue::Integer(i64::from(of_here)),
                    text(step.after),
                    text(step.request),
                ],
            ))
        })
}

/// [`schema`], whose leader makes other rows of the first event than the
/// session did. LiveStore then shuts the session, which keeps the event as
/// waiting, and ends the leader with no cause.
fn schema_that_shuts_its_session() -> SchemaBuilder {
    schema_whose_leader(|step| {
        let words = "other words".to_string();
        Ok(Stepped { words, ..step })
    })
}

/// Whether the events of `thing` stand on commit.
fn here(thing: &str) -> bool {
    thing.starts_with("here")
}

/// The tests' check: it refuses a step of the kind `unfit`.
fn check(name: &str, args: &Value) -> Result<(), Refused> {
    if name == "v1.Stepped" && args["kind"] != "unfit" {
        return Ok(());
    }
    Err(Refused::Unknown {
        name: name.to_string(),
    })
}

/// The tests' store as the cloud speaks it.
fn spoken() -> Spoken {
    Spoken {
        names: &["v1.Stepped"],
        check,
        makers: &[],
    }
}

/// What a caller asks of a thing.
enum Ask {
    /// To count one more than the thing's steps of the kind `counted`.
    Count,
    /// To count twice, with two events.
    Twice,
    /// To claim the thing, which is refused where it is claimed.
    Claim,
    /// To have the thing claimed, by whomever.
    Claimed,
    /// To begin the act.
    Begin(Act<Job>),
    /// To begin the act, which is refused where the thing is claimed.
    BeginUnclaimed(Act<Job>),
    /// To begin the act, with a fact of the host's own store.
    BeginOnHost(Act<Job>),
    /// To begin the act with an event that does not fit the store.
    BeginUnfit(Act<Job>),
    /// To retry the act, with an event that says so.
    Retry(Act<Job>),
    /// To run the read, with an event that says so.
    Read(Act<Job>),
    /// To run the read, with no event.
    ReadAlone(Act<Job>),
    /// To say each of these words, with an event for each.
    Say(Vec<String>),
    /// To begin the act with these words, with a fact of the host's own
    /// store.
    SayOnHost(Act<Job>, String),
    /// To have these words stand in the host's own store alone, which writes
    /// nothing where the state holds them.
    Note(String),
    /// To run the read, with a fact of the host's own store alone.
    NoteAndRead(Act<Job>),
    /// To retry the act, with a fact of the host's own store alone.
    NoteAndRetry(Act<Job>),
    /// To count, with an event that does not hold the request's id.
    Forget,
    /// To withdraw, whatever runs.
    Withdraw,
    /// To write an event whose materializer fails, for which LiveStore shuts
    /// the store.
    Break,
    /// To run this in the decision, and then to count.
    Run(Box<dyn Fn() + Send + Sync>),
    /// To run this in the decision, and then to begin the act.
    RunAndBegin(Box<dyn Fn() + Send + Sync>, Act<Job>),
}

/// What an act of the tests is to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Job {
    /// Answer what the test says.
    Answer,
    /// Give the test its permit too.
    KeepPermit,
}

/// The act `id`, with [`TIMEOUT`].
fn act(id: &str) -> Act<Job> {
    Act::new(id, TIMEOUT, Job::Answer)
}

/// The tests' deciding function, which keeps the words of each message that
/// it gets.
#[derive(Clone, Default)]
struct Steps {
    seen: Arc<Mutex<Vec<String>>>,
    /// The ids of the steps that the state said wait for the order, for each
    /// of those messages.
    told: Arc<Mutex<Vec<Vec<String>>>>,
    /// Whether it asks for a retry of an unfinished act, and of one that
    /// timed out.
    retries: bool,
    /// Whether it answers news with the read `read`.
    reads: bool,
    /// Whether it cleans the words of an act's end from the second time that
    /// it gets the end on.
    cleans: bool,
}

/// What a thing's steps give.
struct State {
    steps: Vec<Stepped>,
    /// The ids of those that weir says still wait for the order.
    waiting: Vec<String>,
}

impl State {
    /// How many steps there are of `kind`.
    fn count(&self, kind: &str) -> usize {
        self.steps.iter().filter(|step| step.kind == kind).count()
    }

    /// The step that claimed the thing, since it was last withdrawn.
    fn claim(&self) -> Option<&Stepped> {
        let withdrew = self.steps.iter().rposition(|step| step.kind == "withdrew");
        let since = withdrew.map_or(0, |at| at + 1);
        self.steps[since..]
            .iter()
            .find(|step| step.kind == "claimed")
    }

    /// Whether the act has an end.
    fn has_ended(&self, act: &str) -> bool {
        let mut steps = self.steps.iter();
        steps.any(|step| step.kind == "ended" && step.act == act)
    }

    /// Each act that began and has no end.
    fn open(&self) -> impl Iterator<Item = &Stepped> {
        self.steps
            .iter()
            .filter(|step| step.kind == "began" && !self.has_ended(&step.act))
    }
}

/// The number of the next step of this process, for its id.
static NEXT: AtomicU32 = AtomicU32::new(1);

/// The id of a new request.
fn new_id() -> String {
    format!("ask-{}", NEXT.fetch_add(1, Ordering::Relaxed))
}

/// How an act ended, in words.
fn words_of(end: &End<String>) -> String {
    match end {
        End::Done(outcome) => outcome.clone(),
        End::TimedOut {
            after,
            late,
            still_running,
        } => format!(
            "timed out after {}, late {late:?}, still running {still_running}",
            weir_bounded::span(*after)
        ),
        End::Panicked(words) => format!("panicked: {words}"),
        End::Unknown(why) => format!("unknown: {why}"),
    }
}

impl Steps {
    fn seen(&self) -> Vec<String> {
        self.seen.lock().unwrap().clone()
    }

    /// [`Steps::seen`], but for the word that the host's own events got their
    /// place, which comes at a moment of the order's.
    fn seen_but_confirmed(&self) -> Vec<String> {
        let mut seen = self.seen();
        seen.retain(|words| !words.ends_with(": confirmed"));
        seen
    }

    /// How many messages it got whose words are `words`.
    fn count(&self, words: &str) -> usize {
        self.seen().iter().filter(|seen| *seen == words).count()
    }
}

impl Decide for Steps {
    type Thing = String;
    type State = State;
    type Request = Ask;
    type Refusal = String;
    type Event = Stepped;
    type Job = Job;
    type Outcome = String;

    fn decide(
        &self,
        thing: &String,
        state: &State,
        message: &Message<Self>,
    ) -> Result<Decision<Self>, String> {
        let words = match message {
            Message::Request { request, .. } => match request {
                Ask::Count | Ask::Twice | Ask::Run(_) | Ask::Forget => "count".to_string(),
                Ask::Claim | Ask::Claimed => "claim".to_string(),
                Ask::Begin(act)
                | Ask::BeginUnclaimed(act)
                | Ask::BeginOnHost(act)
                | Ask::BeginUnfit(act)
                | Ask::SayOnHost(act, _)
                | Ask::RunAndBegin(_, act) => {
                    format!("begin {}", act.id())
                }
                Ask::Retry(act) => format!("retry {}", act.id()),
                Ask::Read(act) | Ask::ReadAlone(act) => format!("read {}", act.id()),
                Ask::Say(_) => "say".to_string(),
                Ask::Note(_) | Ask::NoteAndRead(_) | Ask::NoteAndRetry(_) => "note".to_string(),
                Ask::Withdraw => "withdraw".to_string(),
                Ask::Break => "break".to_string(),
            },
            Message::Ended { act, end } => format!("{} ended: {}", act.id(), words_of(end)),
            Message::Unfinished(act) => format!("{} unfinished", act.id()),
            Message::Stored(step) => {
                let held = state.steps.iter().any(|other| other.id == step.id);
                format!("stored {}, held {held}", step.id)
            }
            Message::News => "news".to_string(),
            Message::EventsConfirmed => "confirmed".to_string(),
        };
        let words = format!("{thing}: {words}");
        self.told.lock().unwrap().push(state.waiting.clone());
        self.seen.lock().unwrap().push(words.clone());
        let again = self.count(&words) > 1;
        let request = match message {
            Message::Request { id, .. } => id.clone(),
            _ => String::new(),
        };
        let mut last = state
            .steps
            .last()
            .map(|step| step.id.clone())
            .unwrap_or_default();
        let mut step = |kind: &str, act: &str, words: &str| {
            let id = format!("step-{}", NEXT.fetch_add(1, Ordering::Relaxed));
            Stepped {
                after: std::mem::replace(&mut last, id.clone()),
                id,
                thing: thing.clone(),
                kind: kind.to_string(),
                act: act.to_string(),
                words: words.to_string(),
                request: request.clone(),
            }
        };
        let decision = Decision::new();
        let count = state.count("counted");
        Ok(match message {
            Message::Request { request, .. } => match request {
                Ask::Count => decision.write(step("counted", "", &(count + 1).to_string())),
                Ask::Twice => decision
                    .write(step("counted", "", &(count + 1).to_string()))
                    .write(step("counted", "", &(count + 2).to_string())),
                Ask::Run(run) => {
                    run();
                    decision.write(step("counted", "", &(count + 1).to_string()))
                }
                Ask::Claim | Ask::BeginUnclaimed(_) if state.claim().is_some() => {
                    let by = state.claim().map(|by| by.id.as_str()).unwrap_or_default();
                    return Err(format!("{thing} is claimed by {by}"));
                }
                Ask::Claim => decision.write(step("claimed", "", "")),
                Ask::Claimed if state.claim().is_some() => decision,
                Ask::Claimed => decision.write(step("claimed", "", "")),
                Ask::Begin(act) | Ask::BeginUnclaimed(act) => {
                    decision.begin(step("began", act.id(), ""), act.clone())
                }
                Ask::RunAndBegin(run, act) => {
                    run();
                    decision.begin(step("began", act.id(), ""), act.clone())
                }
                Ask::BeginOnHost(act) => decision
                    .write_on_host(Stepped {
                        id: format!("host-{}", act.id()),
                        thing: "here".to_string(),
                        ..step("fact", act.id(), "")
                    })
                    .begin(
                        Stepped {
                            after: String::new(),
                            ..step("began", act.id(), "")
                        },
                        act.clone(),
                    ),
                Ask::BeginUnfit(act) => decision.begin(step("unfit", act.id(), ""), act.clone()),
                Ask::Retry(act) => decision
                    .write(step("asked", act.id(), "retry"))
                    .retry(act.clone()),
                Ask::Read(act) => decision
                    .write(step("asked", act.id(), "read"))
                    .read(act.clone()),
                Ask::ReadAlone(act) => decision.read(act.clone()),
                Ask::Say(words) => words
                    .iter()
                    .fold(decision, |said, words| said.write(step("said", "", words))),
                Ask::SayOnHost(act, words) => decision
                    .write_on_host(Stepped {
                        id: format!("host-{}", act.id()),
                        thing: "here".to_string(),
                        ..step("fact", act.id(), "")
                    })
                    .begin(step("began", act.id(), words), act.clone()),
                Ask::Note(words) if state.steps.iter().any(|step| step.words == *words) => decision,
                Ask::Note(words) => decision.write_on_host(step("fact", "", words)),
                Ask::NoteAndRead(act) => decision
                    .write_on_host(step("fact", act.id(), ""))
                    .read(act.clone()),
                Ask::NoteAndRetry(act) => decision
                    .write_on_host(step("fact", act.id(), ""))
                    .retry(act.clone()),
                Ask::Forget => decision.write(Stepped {
                    request: String::new(),
                    ..step("counted", "", "")
                }),
                Ask::Withdraw => decision.write(step("withdrew", "", "")),
                Ask::Break => decision.write(step("breaks", "", "")),
            },
            Message::Ended {
                act,
                end: End::TimedOut { .. },
            } if self.retries => decision.retry(act.clone()),
            Message::Ended { act, end } => {
                let kind = if act.id().starts_with("read") {
                    "fact"
                } else {
                    "ended"
                };
                let words = words_of(end);
                let words = if self.cleans && again {
                    weir_words::clean(&words, &weir_words::Known::default()).words
                } else {
                    words
                };
                decision.write(step(kind, act.id(), &words))
            }
            Message::Unfinished(act) if self.retries => decision.retry(act.clone()),
            Message::News if self.reads => decision.read(super::queues::act("read")),
            Message::Unfinished(_)
            | Message::Stored(_)
            | Message::News
            | Message::EventsConfirmed => decision,
        })
    }

    fn unfinished(&self, state: &State) -> Vec<Act<Job>> {
        state.open().map(|step| act(&step.act)).collect()
    }

    fn still_wait(&self, state: &mut State, waiting: Vec<Stepped>) {
        state.waiting = waiting.into_iter().map(|step| step.id).collect();
    }
}

/// What reads the tests' steps.
struct StepRecords;

/// The id of the request whose looks at the tables one test counts.
const COUNTED: &str = "press-counted";

/// How often the tables were read for the events of the request [`COUNTED`].
static LOOKS: AtomicU32 = AtomicU32::new(0);

/// The steps of `rows`.
fn steps_of(rows: Vec<livestore_sqlite::Row>) -> Vec<Stepped> {
    let text = |row: &livestore_sqlite::Row, name: &str| {
        row[name].as_str().unwrap_or_default().to_string()
    };
    rows.iter()
        .map(|row| Stepped {
            id: text(row, "id"),
            thing: text(row, "thing"),
            after: String::new(),
            kind: text(row, "kind"),
            act: text(row, "act"),
            words: text(row, "words"),
            request: text(row, "request"),
        })
        .collect()
}

impl Records<Steps> for StepRecords {
    fn things(&self, tables: &Tables) -> Result<Vec<String>, String> {
        let rows = tables.rows(r#"select distinct "thing" from "steps" order by 1"#, &[])?;
        Ok(rows
            .iter()
            .map(|row| row["thing"].as_str().unwrap_or_default().to_string())
            .collect())
    }

    fn state(&self, tables: &Tables, thing: &String) -> Result<State, String> {
        let rows = tables.rows(
            r#"select * from "steps" where "thing" = ? order by "place""#,
            &[SqlValue::Text(thing.clone())],
        )?;
        Ok(State {
            steps: steps_of(rows),
            waiting: Vec::new(),
        })
    }

    fn event(&self, event: &Stepped) -> Result<EventInput, String> {
        Ok(event.clone().into())
    }

    fn stored(&self, event: &Logged) -> Option<(String, Stepped)> {
        let step: Stepped = serde_json::from_value(event.args.clone()).ok()?;
        Some((step.thing.clone(), step))
    }

    fn confirm(&self, thing: &String) -> Confirm {
        if here(thing) {
            Confirm::OnCommit
        } else {
            Confirm::OnSync
        }
    }

    fn applied(&self, tables: &Tables, _: &String, events: &[Stepped]) -> Result<bool, String> {
        for event in events {
            let id = SqlValue::Text(event.id.clone());
            if tables
                .rows(r#"select 1 from "steps" where "id" = ?"#, &[id])?
                .is_empty()
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn cause(&self, event: &Stepped) -> Option<String> {
        Some(event.request.clone()).filter(|id| !id.is_empty())
    }

    fn answered(
        &self,
        tables: &Tables,
        host: Option<&Tables>,
        thing: &String,
        id: &str,
    ) -> Result<Vec<Stepped>, String> {
        if id == COUNTED {
            LOOKS.fetch_add(1, Ordering::Relaxed);
        }
        let id = SqlValue::Text(id.to_string());
        let own = steps_of(tables.rows(
            r#"select * from "steps" where "thing" = ? and "request" = ? order by "place""#,
            &[SqlValue::Text(thing.clone()), id.clone()],
        )?);
        let host = match host {
            Some(host) if !own.is_empty() => steps_of(host.rows(
                r#"select * from "steps" where "request" = ? order by "place""#,
                &[id],
            )?),
            _ => Vec::new(),
        };
        Ok(host.into_iter().chain(own).collect())
    }
}

/// How a test ends a run that it was handed.
enum Reply {
    Done(&'static str),
    Panic(&'static str),
}

/// A run that began, as the test gets it. The run goes on until the test
/// replies, and for ever where the test drops the reply.
struct Begun {
    act: String,
    halt: Halt,
    tasks: Tasks,
    /// The run's permit, for an act with [`Job::KeepPermit`].
    permit: Option<Permit>,
    reply: oneshot::Sender<Reply>,
}

impl Begun {
    fn done(self, outcome: &'static str) {
        let _ = self.reply.send(Reply::Done(outcome));
    }

    fn panic(self, words: &'static str) {
        let _ = self.reply.send(Reply::Panic(words));
    }
}

/// A check that began, as the test gets it.
struct Checking {
    act: String,
    reply: oneshot::Sender<Checked<String>>,
}

/// The tests' acts, made of channels: each run and each check goes to the
/// test, which answers it.
struct Hands {
    runs: mpsc::UnboundedSender<Begun>,
    checks: mpsc::UnboundedSender<Checking>,
}

impl Acts<Steps> for Hands {
    async fn run(&self, _: &String, act: &Act<Job>, mut running: Running) -> String {
        let (reply, answer) = oneshot::channel();
        let permit = match act.job() {
            Job::KeepPermit => running.keep_permit(),
            Job::Answer => None,
        };
        let _ = self.runs.send(Begun {
            act: act.id().to_string(),
            halt: running.halt().clone(),
            tasks: running.tasks().clone(),
            permit,
            reply,
        });
        match answer.await {
            Ok(Reply::Done(outcome)) => outcome.to_string(),
            Ok(Reply::Panic(words)) => panic!("{words}"),
            Err(_) => std::future::pending().await,
        }
    }

    async fn check(&self, _: &String, act: &Act<Job>, _: Running) -> Checked<String> {
        let (reply, answer) = oneshot::channel();
        let _ = self.checks.send(Checking {
            act: act.id().to_string(),
            reply,
        });
        match answer.await {
            Ok(checked) => checked,
            Err(_) => std::future::pending().await,
        }
    }
}

/// A tool under test: its queues, its function and what its acts send.
struct Tool {
    queues: Queues<Steps>,
    steps: Steps,
    store: Arc<OpenStore>,
    /// The scope that the queues run on.
    tasks: Tasks,
    runs: mpsc::UnboundedReceiver<Begun>,
    checks: mpsc::UnboundedReceiver<Checking>,
}

impl Tool {
    /// The queues of `steps` on `store`, on a scope of `tasks`.
    async fn open(stores: Stores, steps: Steps, limits: Vec<Limit>, tasks: &Tasks) -> Tool {
        Tool::reading(stores, StepRecords, steps, limits, tasks).await
    }

    /// [`Tool::open`] with `records` to read the things.
    async fn reading(
        stores: Stores,
        records: impl Records<Steps>,
        steps: Steps,
        limits: Vec<Limit>,
        tasks: &Tasks,
    ) -> Tool {
        let (runs_to, runs) = mpsc::unbounded_channel();
        let (checks_to, checks) = mpsc::unbounded_channel();
        let tasks = tasks.scope();
        let store = stores.store.clone();
        let hands = Hands {
            runs: runs_to,
            checks: checks_to,
        };
        let queues = Queues::open(stores, steps.clone(), records, hands, limits, &tasks)
            .await
            .expect("the queues open");
        Tool {
            queues,
            steps,
            store,
            tasks,
            runs,
            checks,
        }
    }

    /// The queues of a new function on `store` alone, with no limit.
    async fn on(store: &Arc<OpenStore>, tasks: &Tasks) -> Tool {
        Tool::of(store, Steps::default(), tasks).await
    }

    /// The queues of `steps` on `store` alone, with no limit.
    async fn of(store: &Arc<OpenStore>, steps: Steps, tasks: &Tasks) -> Tool {
        let stores = Stores {
            store: store.clone(),
            host: None,
        };
        Tool::open(stores, steps, vec![], tasks).await
    }

    /// The answer of `ask` of `thing`, with a new id.
    async fn ask(&self, thing: &str, ask: Ask) -> crate::queues::Answer<Steps> {
        self.ask_as(thing, &new_id(), ask).await
    }

    /// The answer of `ask` of `thing` with the id `id`.
    async fn ask_as(&self, thing: &str, id: &str, ask: Ask) -> crate::queues::Answer<Steps> {
        self.queues.request(thing.to_string(), id, ask).await
    }

    /// The answer of `ask` of `thing`, with a new id, which is queued as this
    /// returns, in a task that waits for it.
    fn answers(&self, thing: &str, ask: Ask) -> JoinHandle<crate::queues::Answer<Steps>> {
        self.answers_as(thing, &new_id(), ask)
    }

    /// [`Tool::answers`] with the id `id`.
    fn answers_as(
        &self,
        thing: &str,
        id: &str,
        ask: Ask,
    ) -> JoinHandle<crate::queues::Answer<Steps>> {
        tokio::spawn(self.queues.request(thing.to_string(), id, ask))
    }

    /// The next run that begins.
    async fn run(&mut self) -> Begun {
        self.runs.recv().await.expect("the queues run")
    }

    /// The next check that begins.
    async fn check(&mut self) -> Checking {
        self.checks.recv().await.expect("the queues run")
    }

    /// Whether no run has begun that the test did not take.
    fn no_run(&mut self) -> bool {
        self.runs.try_recv().is_err()
    }

    /// The kinds and words of the steps of `thing` in the store's tables.
    fn steps(&self, thing: &str) -> Vec<(String, String)> {
        steps(&self.store, thing)
    }

    /// Stops the queues, and returns once each of their tasks has ended.
    async fn stop(&self) {
        self.tasks.stop(STEP).await.expect("the queues stop");
    }
}

/// What `answer` gives, within [`STEP`].
async fn answered(
    answer: JoinHandle<crate::queues::Answer<Steps>>,
) -> crate::queues::Answer<Steps> {
    tokio::time::timeout(STEP, answer)
        .await
        .expect("the request is answered")
        .unwrap()
}

/// The id of the first step of `thing` in the tables of `store`.
fn first_step(store: &OpenStore, thing: &str) -> String {
    let tables = store.tables().expect("the store is open");
    let mut state = StepRecords.state(&tables, &thing.to_string()).unwrap();
    state.steps.remove(0).id
}

/// The kinds and words of the steps of `thing` in the tables of `store`.
fn steps(store: &OpenStore, thing: &str) -> Vec<(String, String)> {
    let tables = store.tables().expect("the store is open");
    let state = StepRecords.state(&tables, &thing.to_string()).unwrap();
    state
        .steps
        .into_iter()
        .map(|step| (step.kind, step.words))
        .collect()
}

/// `kind` and `words`, as [`steps`] gives a step.
fn step(kind: &str, words: &str) -> (String, String) {
    (kind.to_string(), words.to_string())
}

/// The ids of `events`.
fn ids(events: &[Stepped]) -> Vec<&str> {
    events.iter().map(|step| step.id.as_str()).collect()
}

/// The words of a request that failed.
fn failed(answer: crate::queues::Answer<Steps>) -> String {
    match answer {
        Err(crate::queues::Unanswered::Failed(words)) => words,
        other => panic!("the request did not fail: {other:?}"),
    }
}

/// A made-up token, joined here so that no scanner reads it as a real one.
fn token() -> String {
    ["ghp_", "0a1B2c3D4e5F6g7H8i9J0k1L"].concat()
}

/// The kit's store of steps.
async fn kits(kit: &Kit) -> Arc<OpenStore> {
    Arc::new(kit.store(schema(), spoken()).await)
}

/// Waits until `done` holds, for at most [`STEP`] on tokio's clock.
async fn until(done: impl Fn() -> bool, what: &str) {
    super::ahead::within(STEP, done, what).await;
}

/// The drive of the tests' synced store.
const DRIVE: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";

/// The token of the tests' synced store.
const TOKEN: &str = "token-queues";

/// A source that gives [`TOKEN`] at each ask, valid for fifteen minutes.
struct Named;

impl Tokens for Named {
    fn token<'a>(&'a self, store_id: &'a str, _: Option<SyncToken>, _: &'a Halt) -> Asked<'a> {
        let ends = OffsetDateTime::now_utc() + time::Duration::minutes(15);
        Box::pin(std::future::ready(Ok(SyncToken::new(
            TOKEN, store_id, ends,
        ))))
    }
}

/// The store of steps with the folders of `root`, synced with `object`.
async fn synced(root: &Path, object: &Cloud) -> Arc<OpenStore> {
    let mut opening = Opening::new(&folders(root), "steps", DRIVE, schema(), spoken(), build());
    opening.given = Some(Given {
        origin: Origin::of_address(&object.origin).unwrap(),
        principal: "principal-1".to_string(),
        tokens: Arc::new(Named),
    });
    let store = open(opening, &TaskTracker::new(), CancellationToken::new())
        .await
        .expect("the store opens");
    Arc::new(store)
}

/// Runs `test` on a runtime with a real clock, with an object, a store
/// synced with it, and tasks, all ended after it.
fn with_object<F>(test: impl FnOnce(Arc<Cloud>, Arc<OpenStore>, Tasks) -> F)
where
    F: std::future::Future<Output = ()>,
{
    let root = tempfile::tempdir().unwrap();
    super::runtime().block_on(async {
        let object = Arc::new(Cloud::serve().await);
        let store = synced(root.path(), &object).await;
        let connected = || !object.pulls_of(TOKEN).is_empty();
        until(connected, "the store's first pull").await;
        let tasks = Tasks::new();
        test(object, store.clone(), tasks.clone()).await;
        tasks.stop(STEP).await.expect("the tasks stop");
        store.shut().await.unwrap();
    });
}

/// Has `object` write a step of `thing` of another host's, with `id`, after
/// the thing's step `after`.
fn another(object: &Cloud, thing: &str, id: &str, after: &str, kind: &str) {
    object.write(
        "v1.Stepped",
        json!({
            "id": id, "thing": thing, "after": after, "kind": kind, "act": "", "words": "theirs",
            "request": "",
        }),
    );
}

/// The ids of the object's events, in its order.
fn ordered(object: &Cloud) -> Vec<String> {
    object.log().into_iter().map(|(_, _, id)| id).collect()
}
