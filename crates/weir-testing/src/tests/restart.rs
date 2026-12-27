//! The restart cases pass a tool that is right, and fail each wrong one with
//! the words of its case (restart-cases).

use std::future::Future;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use livestore_schema::{
    Column, EventInput, MaterializeError, Schema, SchemaBuilder, SqlStatement, SqlValue, Table,
};
use serde::{Deserialize, Serialize};
use weir_resident::check::Spoken;
use weir_resident::kit::Kit;
use weir_resident::queues::{
    Act, Acts, Checked, Confirm, Decide, Decision, Message, Records, Running, Stores, Tables,
};
use weir_resident::store::Logged;

use crate::{restart_cases, RestartScenario};

/// The one thing of the tests' tool.
const THING: &str = "main";

/// The one event of the tests' store: the tool's push begins or ends, or its
/// branch was seen at a place.
#[derive(livestore_schema::Event, Serialize, Deserialize, Clone, Debug, PartialEq)]
#[event(name = "v1.Stepped")]
struct Stepped {
    id: String,
    kind: String,
    words: String,
    /// The id of the request that it is of, or an empty text.
    request: String,
}

/// The number of the next step of this process, for its id.
static NEXT: AtomicU32 = AtomicU32::new(1);

fn step(kind: &str, words: &str) -> Stepped {
    Stepped {
        id: format!("step-{}", NEXT.fetch_add(1, Ordering::Relaxed)),
        kind: kind.to_string(),
        words: words.to_string(),
        request: String::new(),
    }
}

fn schema() -> SchemaBuilder {
    Schema::builder()
        .table(
            Table::new("steps")
                .column(Column::integer("place").primary_key())
                .column(Column::text("id"))
                .column(Column::text("kind"))
                .column(Column::text("words"))
                .column(Column::text("request")),
        )
        .materialize::<Stepped, _>(|step, _| {
            Ok::<_, MaterializeError>(SqlStatement::new(
                r#"insert into "steps" ("id", "kind", "words", "request") values (?, ?, ?, ?)"#,
                vec![
                    SqlValue::Text(step.id),
                    SqlValue::Text(step.kind),
                    SqlValue::Text(step.words),
                    SqlValue::Text(step.request),
                ],
            ))
        })
}

/// What is wrong with a tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Wrong {
    Nothing,
    /// Its function does the push itself.
    ActsAsItDecides,
    /// Its function names no unfinished act.
    ForgetsAnAct,
    /// Its check never looks.
    NeverLooks,
    /// Its function decides nothing on news.
    IgnoresNews,
    /// Its records never find a request's events.
    ForgetsARequest,
}

/// The outside: the pushes done, and the place of the branch.
#[derive(Default)]
struct Outside {
    pushes: Vec<String>,
    place: u32,
}

#[derive(Clone)]
struct Small {
    confirm: Confirm,
    wrong: Wrong,
    outside: Arc<Mutex<Outside>>,
}

impl Small {
    fn new(confirm: Confirm, wrong: Wrong) -> Small {
        Small {
            confirm,
            wrong,
            outside: Arc::default(),
        }
    }

    fn push(&self) {
        let mut outside = self.outside.lock().unwrap();
        outside.pushes.push("push-1".to_string());
    }

    fn pushed(&self) -> bool {
        !self.outside.lock().unwrap().pushes.is_empty()
    }
}

/// What a push and a look at the branch are.
#[derive(Clone, Copy)]
enum Job {
    Push,
    Look,
}

fn act(id: &str, job: Job) -> Act<Job> {
    Act::new(id, Duration::from_secs(30), job)
}

impl Decide for Small {
    type Thing = String;
    type State = Vec<Stepped>;
    type Request = ();
    type Refusal = String;
    type Event = Stepped;
    type Job = Job;
    type Outcome = String;

    fn decide(
        &self,
        _: &String,
        state: &Vec<Stepped>,
        message: &Message<Small>,
    ) -> Result<Decision<Small>, String> {
        let decision = Decision::new();
        Ok(match message {
            Message::Request { .. } if state.iter().any(|step| step.kind == "began") => decision,
            Message::Request { id, .. } => {
                if self.wrong == Wrong::ActsAsItDecides {
                    self.push();
                }
                let began = Stepped {
                    request: id.clone(),
                    ..step("began", "push-1")
                };
                decision.begin(began, act("push-1", Job::Push))
            }
            Message::Ended { act, end } => {
                let words = match end {
                    weir_resident::queues::End::Done(words) => words.clone(),
                    _ => return Err(format!("the act {} did not answer", act.id())),
                };
                match act.job() {
                    Job::Push => decision.write(step("ended", &words)),
                    Job::Look if seen(state) == Some(&words) => decision,
                    Job::Look => decision.write(step("seen", &words)),
                }
            }
            Message::Unfinished(act) => decision.retry(act.clone()),
            Message::News if self.wrong == Wrong::IgnoresNews => decision,
            Message::News => decision.read(act("look", Job::Look)),
            Message::Stored(_) | Message::EventsConfirmed => decision,
        })
    }

    fn unfinished(&self, state: &Vec<Stepped>) -> Vec<Act<Job>> {
        let has = |kind: &str| state.iter().any(|step| step.kind == kind);
        if self.wrong != Wrong::ForgetsAnAct && has("began") && !has("ended") {
            vec![act("push-1", Job::Push)]
        } else {
            Vec::new()
        }
    }
}

/// The last place at which the branch was seen.
fn seen(state: &[Stepped]) -> Option<&String> {
    let last = state.iter().rev().find(|step| step.kind == "seen");
    last.map(|step| &step.words)
}

/// Each step that the tables hold, in order.
fn steps(tables: &Tables) -> Result<Vec<Stepped>, String> {
    let rows = tables.rows(r#"select * from "steps" order by "place""#, &[])?;
    let of = |row: &serde_json::Map<String, serde_json::Value>, name: &str| {
        row[name].as_str().unwrap_or_default().to_string()
    };
    Ok(rows
        .iter()
        .map(|row| Stepped {
            id: of(row, "id"),
            kind: of(row, "kind"),
            words: of(row, "words"),
            request: of(row, "request"),
        })
        .collect())
}

impl Records<Small> for Small {
    fn things(&self, tables: &Tables) -> Result<Vec<String>, String> {
        let any = !steps(tables)?.is_empty();
        Ok(any.then(|| THING.to_string()).into_iter().collect())
    }

    fn state(&self, tables: &Tables, _: &String) -> Result<Vec<Stepped>, String> {
        steps(tables)
    }

    fn event(&self, event: &Stepped) -> Result<EventInput, String> {
        Ok(event.clone().into())
    }

    fn stored(&self, event: &Logged) -> Option<(String, Stepped)> {
        let step = serde_json::from_value(event.args.clone()).ok()?;
        Some((THING.to_string(), step))
    }

    fn confirm(&self, _: &String) -> Confirm {
        self.confirm
    }

    fn applied(&self, tables: &Tables, _: &String, events: &[Stepped]) -> Result<bool, String> {
        let held = steps(tables)?;
        Ok(events.iter().all(|event| held.contains(event)))
    }

    fn cause(&self, event: &Stepped) -> Option<String> {
        Some(event.request.clone()).filter(|id| !id.is_empty())
    }

    fn answered(
        &self,
        tables: &Tables,
        _: Option<&Tables>,
        _: &String,
        id: &str,
    ) -> Result<Vec<Stepped>, String> {
        let mut held = steps(tables)?;
        held.retain(|step| step.request == id && self.wrong != Wrong::ForgetsARequest);
        Ok(held)
    }
}

impl Acts<Small> for Small {
    async fn run(&self, _: &String, act: &Act<Job>, _: Running) -> String {
        match act.job() {
            Job::Push => {
                // A tool that pushed as it decided has nothing left to push.
                if self.wrong != Wrong::ActsAsItDecides {
                    self.push();
                }
                "pushed".to_string()
            }
            Job::Look => self.outside.lock().unwrap().place.to_string(),
        }
    }

    async fn check(&self, _: &String, _: &Act<Job>, _: Running) -> Checked<String> {
        if self.pushed() && self.wrong != Wrong::NeverLooks {
            Checked::Happened("pushed".to_string())
        } else {
            Checked::NotDone
        }
    }
}

impl RestartScenario for Small {
    type Decide = Small;
    type Records = Small;
    type Acts = Small;
    /// How often the push began and ended, and the branch's last place.
    type Compared = (usize, usize, Option<String>);

    fn stores(&self, kit: &Kit) -> impl Future<Output = Stores> {
        let kit = kit.clone();
        async move {
            let spoken = Spoken {
                names: &["v1.Stepped"],
                checker: |name| {
                    let version = weir_instance::Version {
                        number: 1,
                        shared: None,
                        files: &[("Stepped", "{}")],
                    };
                    weir_instance::checker(&[version], name)
                },
                makers: &[],
            };
            Stores {
                store: Arc::new(kit.store(schema(), spoken).await),
                host: None,
            }
        }
    }

    fn decide(&self) -> Small {
        self.clone()
    }

    fn records(&self) -> Small {
        self.clone()
    }

    fn acts(&self) -> Small {
        self.clone()
    }

    fn request(&self) -> (String, String, ()) {
        (THING.to_string(), "press-1".to_string(), ())
    }

    fn change(&self) -> String {
        self.outside.lock().unwrap().place += 1;
        THING.to_string()
    }

    fn effects(&self) -> Vec<String> {
        self.outside.lock().unwrap().pushes.clone()
    }

    fn compared(&self, tables: &Tables) -> Result<Self::Compared, String> {
        let steps = steps(tables)?;
        let count = |kind: &str| steps.iter().filter(|step| step.kind == kind).count();
        Ok((count("began"), count("ended"), seen(&steps).cloned()))
    }
}

mod passes {
    use super::*;

    #[test]
    fn a_tool_that_knows_its_request() {
        restart_cases(|| Small::new(Confirm::OnCommit, Wrong::Nothing));
    }

    #[test]
    fn a_tool_that_passes_on_sync() {
        restart_cases(|| Small::new(Confirm::OnSync, Wrong::Nothing));
    }
}

mod fails {
    use super::*;

    /// The words with which the cases fail a tool that is `wrong`.
    fn words(wrong: Wrong) -> String {
        let failed = std::panic::catch_unwind(|| {
            restart_cases(|| Small::new(Confirm::OnCommit, wrong));
        });
        let payload = failed.expect_err("the cases pass a wrong tool");
        match payload.downcast::<String>() {
            Ok(words) => *words,
            Err(payload) => payload.downcast_ref::<&str>().unwrap().to_string(),
        }
    }

    #[test]
    fn a_tool_that_acts_as_it_decides() {
        let words = words(Wrong::ActsAsItDecides);
        assert!(words.contains("the stop before the commit"), "{words}");
    }

    #[test]
    fn a_tool_that_forgets_an_unfinished_act() {
        let words = words(Wrong::ForgetsAnAct);
        assert!(words.contains("the stop before the act's run"), "{words}");
    }

    #[test]
    fn a_tool_that_repeats_with_no_look() {
        let words = words(Wrong::NeverLooks);
        assert!(
            words.contains("the stop before the end's commit"),
            "{words}"
        );
        assert!(words.contains("`push-1`"), "{words}");
    }

    #[test]
    fn a_tool_that_ignores_the_news_of_its_start() {
        let words = words(Wrong::IgnoresNews);
        assert!(
            words.contains("the stop before the news is read"),
            "{words}"
        );
    }

    #[test]
    fn a_tool_that_forgets_a_request() {
        let words = words(Wrong::ForgetsARequest);
        assert!(words.contains("the request made again"), "{words}");
    }
}
