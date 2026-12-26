//! A request may write to the host's own store alone, which says something of
//! this computer and starts nothing (resident-queues).

use super::super::commit::hold_database;
use super::both_stores::{hosts, hosts_of, with_host};
use super::*;
use crate::kit::{self, Setup};
use crate::queues::{Unanswered, Why};
use crate::store::Fault;

/// What reads a thing's steps from both stores, the host's first, as a tool
/// does that decides on what it wrote to the host's.
struct BothRecords {
    host: Arc<OpenStore>,
}

impl Records<Steps> for BothRecords {
    fn things(&self, tables: &Tables) -> Result<Vec<String>, String> {
        StepRecords.things(tables)
    }

    fn state(&self, tables: &Tables, thing: &String) -> Result<State, String> {
        let host = self.host.tables().ok_or("the host's store is shut")?;
        let mut state = StepRecords.state(&host, thing)?;
        state.steps.extend(StepRecords.state(tables, thing)?.steps);
        Ok(state)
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

/// A tool that decides on the steps of `store` and of `host`.
async fn reads_both(store: &Arc<OpenStore>, host: &Arc<OpenStore>, tasks: &Tasks) -> Tool {
    let stores = Stores {
        store: store.clone(),
        host: Some(host.clone()),
    };
    let records = BothRecords { host: host.clone() };
    Tool::reading(stores, records, Steps::default(), vec![], tasks).await
}

/// A tool that decides on the steps of both stores, and its host's store.
async fn on_both(kit: &Kit) -> (Tool, Arc<OpenStore>) {
    let (store, host) = (kits(kit).await, hosts(kit).await);
    (reads_both(&store, &host, kit.tasks()).await, host)
}

/// Runs `test` on a real clock, with a thing's store, a host's store and
/// tasks.
fn with_stores<F>(test: impl FnOnce(Arc<OpenStore>, Arc<OpenStore>, Tasks) -> F)
where
    F: std::future::Future<Output = ()>,
{
    with_stores_of(schema(), test);
}

/// [`with_stores`], with a host's store of the schema `hosts`.
fn with_stores_of<F>(
    hosts: SchemaBuilder,
    test: impl FnOnce(Arc<OpenStore>, Arc<OpenStore>, Tasks) -> F,
) where
    F: std::future::Future<Output = ()>,
{
    let root = tempfile::tempdir().unwrap();
    with_object(|_, store, tasks| async move {
        let folders = folders(root.path());
        let opening = Opening::new(&folders, "host", "local", hosts, spoken(), build());
        let host = open(opening, &TaskTracker::new(), CancellationToken::new()).await;
        let host = Arc::new(host.unwrap());
        test(store, host.clone(), tasks).await;
        host.shut().await.unwrap();
    });
}

/// The request to note that the agent exited.
fn exited() -> Ask {
    Ask::Note("exited".to_string())
}

#[test]
fn a_request_that_writes_to_the_hosts_store_alone() {
    kit::run(Setup::default(), |kit| async move {
        let (tool, host) = on_both(&kit).await;
        let wrote = tool.ask_as("here-a", "look-1", exited()).await.unwrap();
        assert_eq!(wrote.len(), 1);
        assert_eq!(wrote[0].request, "look-1");
        assert_eq!(ids(&wrote), [first_step(&host, "here-a")]);
        assert_eq!(steps(&host, "here-a"), [step("fact", "exited")]);
        assert_eq!(tool.store.head().unwrap().size, 0);
    });
}

/// No event of the thing's own store holds the id, so the function decides
/// again, on a state that holds the first write.
#[test]
fn the_same_request_again() {
    kit::run(Setup::default(), |kit| async move {
        let (tool, host) = on_both(&kit).await;
        tool.ask_as("here-a", "look-1", exited()).await.unwrap();
        let again = tool.ask_as("here-a", "look-1", exited()).await;
        assert_eq!(again, Ok(vec![]));
        assert_eq!(tool.steps.count("here-a: note"), 2);
        assert_eq!(host.head().unwrap().size, 1);
    });
}

/// The cloud never orders an event of the host's own store, so only one of the
/// thing's own store waits for its place and gets it.
#[test]
fn no_event_of_the_hosts_store_waits_for_the_order() {
    with_stores(|store, host, tasks| async move {
        let tool = reads_both(&store, &host, &tasks).await;
        answered(tool.answers("here-a", exited())).await.unwrap();
        tokio::time::sleep(HELD).await;
        let confirmed = || tool.steps.count("here-a: confirmed");
        assert_eq!(confirmed(), 0, "the host's event got a place");
        answered(tool.answers("here-a", Ask::Count)).await.unwrap();
        until(|| confirmed() == 1, "the place of the count").await;
        tokio::time::sleep(HELD).await;
        assert_eq!(confirmed(), 1);
        let told = tool.steps.told.lock().unwrap().concat();
        assert!(!told.contains(&first_step(&host, "here-a")));
    });
}

/// Both are queued before the first is decided, so the second turn follows
/// the first at once.
#[test]
fn the_next_turn_reads_the_first_write() {
    kit::run(Setup::default(), |kit| async move {
        let (tool, host) = on_both(&kit).await;
        let first = tool.answers("here-a", exited());
        let next = tool.answers("here-a", exited());
        assert_eq!(answered(first).await.unwrap().len(), 1);
        assert_eq!(answered(next).await, Ok(vec![]));
        assert_eq!(steps(&host, "here-a"), [step("fact", "exited")]);
    });
}

#[test]
fn the_feed_gives_the_event_once() {
    kit::run(Setup::default(), |kit| async move {
        let (tool, _host) = on_both(&kit).await;
        let mut feed = tool.queues.feed();
        let noted = tool.ask("here-a", exited()).await.unwrap();
        let counted = tool.ask("here-a", Ask::Count).await.unwrap();
        for wrote in [noted, counted] {
            let stood = tokio::time::timeout(STEP, feed.next()).await;
            let stood = stood.expect("the feed gives it").expect("the queues run");
            assert_eq!(stood.thing, "here-a");
            assert_eq!(stood.event.id, wrote[0].id);
        }
        tool.stop().await;
        assert!(feed.next().await.is_none(), "an event came twice");
    });
}

/// A repeat could not know of the read or the retry by an event.
#[test]
fn a_read_or_a_retry_with_an_event_of_the_hosts_store_alone() {
    kit::run(Setup::default(), |kit| async move {
        let (mut tool, host) = with_host(&kit).await;
        for ask in [
            Ask::NoteAndRead(act("read")),
            Ask::NoteAndRetry(act("push-1")),
        ] {
            let words = failed(tool.ask_as("here-a", "press-1", ask).await);
            assert!(words.contains("`press-1`"), "{words}");
        }
        tool.queues.idle().await;
        assert!(tool.no_run(), "the read ran");
        assert!(tool.checks.try_recv().is_err(), "the retry began");
        assert_eq!(host.head().unwrap().size, 0);
    });
}

/// The host's tables hold the first ask's event and its leader does not, so a
/// stop could still lose it.
#[test]
fn a_repeat_before_the_hosts_leader_holds_the_event() {
    with_stores(|store, host, tasks| async move {
        let tool = reads_both(&store, &host, &tasks).await;
        let release = hold_database(host.leader().unwrap());
        *host.fault.lock().unwrap() = Some(Fault::Unwritten);
        let first = tool.answers_as("here-a", "look-1", exited());
        let words = failed(answered(first).await);
        assert!(words.contains("did not hold the commit"), "{words}");
        *host.fault.lock().unwrap() = None;
        assert_eq!(steps(&host, "here-a"), [step("fact", "exited")]);
        let again = tool.answers_as("here-a", "look-1", exited());
        tokio::time::sleep(HELD).await;
        assert!(!again.is_finished(), "it is told that the event stands");
        tool.stop().await;
        assert_eq!(answered(again).await, Err(Unanswered::Stopped));
        let tool = reads_both(&store, &host, &tasks).await;
        let again = tool.answers_as("here-a", "look-1", exited());
        tokio::time::sleep(HELD).await;
        assert!(!again.is_finished(), "the new queues tell that it stands");
        drop(release);
        assert_eq!(answered(again).await, Ok(vec![]));
        assert!(!host.session_waits().unwrap(), "the leader holds it");
        assert_eq!(host.head().unwrap().size, 1);
    });
}

#[test]
fn the_feed_gives_an_event_that_the_hosts_leader_holds_late() {
    with_stores(|store, host, tasks| async move {
        let tool = reads_both(&store, &host, &tasks).await;
        let mut feed = tool.queues.feed();
        let release = hold_database(host.leader().unwrap());
        *host.fault.lock().unwrap() = Some(Fault::Unwritten);
        failed(answered(tool.answers("here-a", exited())).await);
        *host.fault.lock().unwrap() = None;
        assert!(
            tokio::time::timeout(HELD, feed.next()).await.is_err(),
            "a stop would still lose the event"
        );
        let later = tool.answers("here-b", exited());
        drop(release);
        answered(later).await.unwrap();
        for thing in ["here-a", "here-b"] {
            let stood = tokio::time::timeout(STEP, feed.next()).await;
            let stood = stood.expect("the feed gives it").expect("the queues run");
            assert_eq!(stood.thing, thing);
            assert_eq!(stood.event.id, first_step(&host, thing));
        }
        tool.stop().await;
        assert!(feed.next().await.is_none(), "an event came twice");
    });
}

/// Has the queues write `exited` of `thing` to the session of `host` and hear
/// that its leader does not hold it.
async fn notes_unheld(tool: &Tool, host: &OpenStore, thing: &str, id: &str) {
    *host.fault.lock().unwrap() = Some(Fault::Unwritten);
    failed(answered(tool.answers_as(thing, id, exited())).await);
    *host.fault.lock().unwrap() = None;
}

/// No leader takes the event any more. The tool reads the thing's own store
/// alone, so what needs no event of the host's goes on.
#[test]
fn a_repeat_after_the_hosts_leader_stopped() {
    let cause = "the leader's materializer fails";
    let fails = move |_| Err(MaterializeError::Other(cause.to_string()));
    with_stores_of(
        schema_whose_leader(fails),
        |store, host, tasks| async move {
            let stores = Stores {
                store: store.clone(),
                host: Some(host.clone()),
            };
            let mut tool = Tool::open(stores, Steps::default(), vec![], &tasks).await;
            let begin = tool.answers("here-a", Ask::Begin(act("push-1")));
            answered(begin).await.unwrap();
            let run = tool.run().await;
            let first = answered(tool.answers_as("here-a", "look-1", exited())).await;
            let closed = host.closed().expect("LiveStore shut it").to_string();
            assert!(closed.contains(cause), "{closed}");
            assert_eq!(failed(first), closed);
            let again = tool.answers_as("here-a", "look-1", exited());
            run.done("pushed");
            assert_eq!(failed(answered(again).await), closed);
            let ended = || tool.steps("here-a").contains(&step("ended", "pushed"));
            until(ended, "the end of the act").await;
            let other = answered(tool.answers("here-b", Ask::Count)).await;
            assert_eq!(other.unwrap().len(), 1);
        },
    );
}

/// The tool cannot read the host's store for the state any more, and the
/// caller hears why, with no wait for the bound. The end of an act waits for
/// the next start, and says so.
#[test]
fn a_repeat_after_the_hosts_session_shut_itself() {
    kit::run(Setup::default(), |kit| async move {
        let host = hosts_of(&kit, schema_that_shuts_its_session()).await;
        let mut tool = reads_both(&kits(&kit).await, &host, kit.tasks()).await;
        let begin = Ask::Begin(act("push-1"));
        tool.ask("here-a", begin).await.unwrap();
        let run = tool.run().await;
        failed(tool.ask_as("here-a", "look-1", exited()).await);
        host.closes().await;
        let closed = host.closed().expect("LiveStore shut it").to_string();
        let began = tokio::time::Instant::now();
        let again = tool.ask_as("here-a", "look-1", exited()).await;
        let words = failed(again);
        assert!(words.contains(&closed), "{words}");
        assert!(began.elapsed() < HELD_WITHIN);
        run.done("pushed");
        let says = |why: &Why| matches!(why, Why::Failed(words) if words.contains(&closed));
        let kept = || {
            let waiting = tool.queues.waiting();
            let mut waits = waiting.iter();
            waits.any(|waits| waits.act.as_deref() == Some("push-1") && says(&waits.why))
        };
        until(kept, "the end that waits").await;
        assert_eq!(tool.steps("here-a"), [step("began", "")]);
    });
}

#[test]
fn a_request_while_another_things_event_waits() {
    with_stores(|store, host, tasks| async move {
        let tool = reads_both(&store, &host, &tasks).await;
        let release = hold_database(host.leader().unwrap());
        notes_unheld(&tool, &host, "here-a", "look-1").await;
        let other = answered(tool.answers("here-b", Ask::Count)).await;
        assert_eq!(other.unwrap().len(), 1);
        assert!(host.session_waits().unwrap(), "the event waits");
        drop(release);
    });
}

/// The thing's own store holds the first answer, so it rests on nothing that
/// waits in the host's.
#[test]
fn a_repeat_of_an_answered_request_while_an_event_waits() {
    with_stores(|store, host, tasks| async move {
        let tool = reads_both(&store, &host, &tasks).await;
        let first = answered(tool.answers_as("here-a", "press-1", Ask::Count)).await;
        let release = hold_database(host.leader().unwrap());
        notes_unheld(&tool, &host, "here-a", "look-1").await;
        let again = answered(tool.answers_as("here-a", "press-1", Ask::Count)).await;
        assert_eq!(again, first);
        drop(release);
    });
}

/// Commits of the thing `here-b` that go to a store's session one after
/// another, past the store's turn, until they are ended or dropped.
struct Commits {
    task: JoinHandle<()>,
    stops: tokio_util::sync::DropGuard,
}

impl Commits {
    /// Commits to `store` for a tenth of a second at a time, with `pause`
    /// between.
    fn to(store: &OpenStore, pause: Duration) -> Commits {
        let (session, stop) = (store.store().unwrap(), CancellationToken::new());
        let stops = stop.clone().drop_guard();
        let task = tokio::task::spawn_blocking(move || {
            while !stop.is_cancelled() {
                let began = std::time::Instant::now();
                while began.elapsed() < HELD * 2 && !stop.is_cancelled() {
                    let other = Stepped {
                        id: new_id(),
                        thing: "here-b".to_string(),
                        after: String::new(),
                        kind: "counted".to_string(),
                        act: String::new(),
                        words: String::new(),
                        request: String::new(),
                    };
                    session.commit(vec![EventInput::from(other)]).unwrap();
                    std::thread::sleep(Duration::from_micros(200));
                }
                std::thread::sleep(pause);
            }
        });
        Commits { task, stops }
    }

    /// Ends them.
    async fn end(self) {
        drop(self.stops);
        self.task.await.unwrap();
    }
}

/// Other commits go to the session one after another, so an event of theirs
/// waits at nearly each moment.
#[test]
fn an_event_that_is_held_among_steady_commits() {
    with_stores(|store, host, tasks| async move {
        let tool = reads_both(&store, &host, &tasks).await;
        let mut feed = tool.queues.feed();
        let release = hold_database(host.leader().unwrap());
        notes_unheld(&tool, &host, "here-a", "look-1").await;
        let commits = Commits::to(&host, Duration::ZERO);
        drop(release);
        let stood = tokio::time::timeout(STEP, feed.next()).await;
        let stood = stood.expect("the feed gives it").expect("the queues run");
        assert_eq!(stood.event.id, first_step(&host, "here-a"));
        let again = answered(tool.answers_as("here-a", "look-1", exited())).await;
        assert_eq!(again, Ok(vec![]));
        commits.end().await;
    });
}

/// A look at a thing on sync finds the tables torn while the leader of the
/// thing's own store lacks an event of any thing. That does not put off the
/// bound of the host's store.
#[test]
fn the_bound_holds_among_steady_commits_to_the_things_store() {
    let root = tempfile::tempdir().unwrap();
    with_object(|_, store, tasks| async move {
        let folders = folders(root.path());
        let opening = Opening::new(&folders, "host", "local", schema(), spoken(), build());
        let host = open(opening, &TaskTracker::new(), CancellationToken::new()).await;
        let mut host = host.unwrap();
        host.answered_within = HELD * 20;
        let host = Arc::new(host);
        let tool = reads_both(&store, &host, &tasks).await;
        let release = hold_database(host.leader().unwrap());
        notes_unheld(&tool, &host, "a", "look-1").await;
        // Each burst lasts as long as the longest wait between two looks, and
        // each pause twice as long.
        let commits = Commits::to(&store, HELD * 4);
        let again = answered(tool.answers_as("a", "look-1", exited())).await;
        assert_eq!(failed(again), host.unheld().to_string());
        commits.end().await;
        drop(release);
        tool.stop().await;
        host.shut().await.unwrap();
    });
}

#[test]
fn one_task_waits_for_all_that_is_not_held() {
    with_stores(|store, host, tasks| async move {
        let tool = reads_both(&store, &host, &tasks).await;
        let idle = tool.tasks.running();
        let release = hold_database(host.leader().unwrap());
        for thing in ["here-a", "here-b", "here-c"] {
            notes_unheld(&tool, &host, thing, "look-1").await;
        }
        until(|| tool.tasks.running() == idle + 1, "one task alone").await;
        drop(release);
        until(|| tool.tasks.running() == idle, "the task's end").await;
    });
}

#[test]
fn the_hosts_store_refuses() {
    kit::run(Setup::default(), |kit| async move {
        let (tool, host) = on_both(&kit).await;
        let mut feed = tool.queues.feed();
        *host.fault.lock().unwrap() = Some(Fault::Busy);
        let words = failed(tool.ask("here-a", exited()).await);
        assert!(words.contains("still writing another commit"), "{words}");
        assert_eq!(steps(&host, "here-a"), []);
        tool.stop().await;
        assert!(feed.next().await.is_none(), "the feed gives it");
    });
}
