//! A request may write to the host's own store alone, which says something of
//! this computer and starts nothing (resident-queues).

use super::both_stores::{hosts, with_host};
use super::*;
use crate::kit::{self, Setup};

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

/// A tool that decides on the steps of both stores, and its host's store.
async fn on_both(kit: &Kit) -> (Tool, Arc<OpenStore>) {
    let host = hosts(kit).await;
    let stores = Stores {
        store: kits(kit).await,
        host: Some(host.clone()),
    };
    let records = BothRecords { host: host.clone() };
    let tool = Tool::reading(stores, records, Steps::default(), vec![], kit.tasks()).await;
    (tool, host)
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
