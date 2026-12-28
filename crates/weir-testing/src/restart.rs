//! The four restart cases, on a tool's own function and acts.

use std::collections::BTreeSet;
use std::fmt::Debug;
use std::future::Future;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use weir_resident::kit::{self, Kit, KitQueues, Setup};
use weir_resident::queues::{
    Act, Acts, Checked, Decide, Limit, Records, Running, StopPoint, Stores, Tables,
};

/// How long, on the paused clock, a tool's queues have to come to rest: an
/// hour, in which an act that never answers runs past any timeout that a test
/// gives it.
const RESTS_WITHIN: Duration = Duration::from_secs(60 * 60);

/// What a tool gives for the restart cases. Each value of it is one tool on
/// stores and an outside made new.
pub trait RestartScenario {
    /// The tool's deciding function.
    type Decide: Decide;
    /// What reads the tool's things and writes its events.
    type Records: Records<Self::Decide>;
    /// The tool's own acts, over its fake of the outside.
    type Acts: Acts<Self::Decide>;
    /// What of the tool's state every run must end with. It holds nothing
    /// that a restart can change, such as an id or how many times a fact was
    /// read.
    type Compared: PartialEq + Debug;

    /// Opens the tool's stores in the folders of `kit`. It is called again
    /// after each stop, once they are shut, and opens the same stores.
    fn stores(&self, kit: &Kit) -> impl Future<Output = Stores>;

    /// The tool's deciding function.
    fn decide(&self) -> Self::Decide;

    /// The tool's records.
    fn records(&self) -> Self::Records;

    /// The tool's acts, each time over the same outside.
    fn acts(&self) -> Self::Acts;

    /// The limits that the tool's acts name.
    fn limits(&self) -> Vec<Limit> {
        Vec::new()
    }

    /// One request that begins an act with one effect: its thing, the id of
    /// its cause, the same at each call, and what it asks. On a state that
    /// holds the act the function does not begin it again.
    fn request(
        &self,
    ) -> (
        <Self::Decide as Decide>::Thing,
        String,
        <Self::Decide as Decide>::Request,
    );

    /// Changes the outside, as somebody else would, and gives the thing that
    /// the change is of. It is called once for each run, after the act of the
    /// request has ended.
    fn change(&self) -> <Self::Decide as Decide>::Thing;

    /// Each effect that the tool has had on the outside so far, one entry for
    /// each time, by a name that is the same in each run.
    fn effects(&self) -> Vec<String>;

    /// What of the tool's state to compare.
    fn compared(&self, tables: &Tables) -> Result<Self::Compared, String>;
}

/// Runs the scenario that `new` gives with no stop, in which it makes the
/// request a second time once its act has ended, and then once with a stop
/// at each [`StopPoint`], each on a new one. After a stop it shuts the stores,
/// opens them again and starts the tool. Fails the test, naming the case,
/// where a run ends with another state than the one with no stop, where the
/// request made again is not answered as the first time or changes a store,
/// where an effect was done twice, or where the case's own look at the stop fails.
pub fn restart_cases<S: RestartScenario>(new: impl Fn() -> S) {
    let through = run(&new, "the run with no stop", |mut tool| async move {
        let answered = tool.asks().await;
        tool.rests().await;
        assert!(
            !tool.scenario.effects().is_empty(),
            "{}: the request's act had no effect",
            tool.case
        );
        tool.asks_again(answered).await;
        tool.changes().await;
        tool.ends()
    });
    let cases = [
        run(&new, "the stop before the commit", before_commit),
        run(&new, "the stop before the act's run", before_run),
        run(&new, "the stop before the end's commit", before_end_commit),
        run(&new, "the stop before the news is read", before_news),
    ];
    for (case, compared) in cases {
        assert_eq!(
            compared, through.1,
            "{case}: the state is not that of the run with no stop"
        );
    }
}

/// Runs `case` on a new scenario in a kit of its own.
fn run<S, F>(
    new: &impl Fn() -> S,
    name: &'static str,
    case: impl FnOnce(Tool<S>) -> F,
) -> (&'static str, S::Compared)
where
    S: RestartScenario,
    F: Future<Output = S::Compared>,
{
    let scenario = new();
    let compared = kit::run(Setup::default(), |kit| async move {
        case(Tool::start(scenario, kit, name).await).await
    });
    (name, compared)
}

/// The tool is stopped once its function has decided the request and nothing
/// is committed.
async fn before_commit<S: RestartScenario>(mut tool: Tool<S>) -> S::Compared {
    let case = tool.case;
    let events = tool.events();
    tool.queues.kill_at(StopPoint::BeforeCommit);
    let (thing, id, request) = tool.scenario.request();
    let answer = tool.queues.request(thing, id, request);
    tool.stops().await;
    assert!(answer.await.is_err(), "{case}: the caller got a yes");
    assert_eq!(tool.events(), events, "{case}: a store holds a new event");
    let effects = tool.scenario.effects();
    assert!(effects.is_empty(), "{case}: these were done: {effects:?}");
    tool.starts().await;
    tool.asks().await;
    tool.rests().await;
    tool.changes().await;
    tool.ends()
}

/// The tool is stopped once the event that begins the act is committed, and
/// the act has not run.
async fn before_run<S: RestartScenario>(mut tool: Tool<S>) -> S::Compared {
    let case = tool.case;
    tool.queues.kill_at(StopPoint::BeforeRun);
    let (thing, id, request) = tool.scenario.request();
    let _answer = tool.queues.request(thing, id, request);
    tool.stops().await;
    let effects = tool.scenario.effects();
    assert!(effects.is_empty(), "{case}: these were done: {effects:?}");
    tool.starts().await;
    tool.rests().await;
    assert!(
        !tool.scenario.effects().is_empty(),
        "{case}: the act that had begun was never done after the start"
    );
    tool.changes().await;
    tool.ends()
}

/// The tool is stopped once the act has run, and its end is not committed.
async fn before_end_commit<S: RestartScenario>(mut tool: Tool<S>) -> S::Compared {
    let case = tool.case;
    let (thing, id, request) = tool.scenario.request();
    tool.queues.kill_at(StopPoint::BeforeEndCommit);
    let _answer = tool.queues.request(thing.clone(), id, request);
    tool.stops().await;
    let effects = tool.scenario.effects();
    assert_eq!(effects.len(), 1, "{case}: these were done: {effects:?}");
    let begun = tool.unfinished(&thing);
    assert!(
        !begun.is_empty(),
        "{case}: the store holds an end, or names no act that has none"
    );
    tool.starts().await;
    tool.rests().await;
    let left = tool.unfinished(&thing);
    assert!(left.is_empty(), "{case}: {left:?} never got an end");
    tool.changes().await;
    tool.ends()
}

/// The outside changes and the tool is stopped before it takes the news.
async fn before_news<S: RestartScenario>(mut tool: Tool<S>) -> S::Compared {
    let case = tool.case;
    tool.asks().await;
    tool.rests().await;
    let before = tool.compared();
    let runs = tool.runs();
    tool.queues.kill_at(StopPoint::BeforeNews);
    tool.queues.news(tool.scenario.change());
    tool.stops().await;
    assert_eq!(tool.runs(), runs, "{case}: the tool read the outside");
    tool.starts().await;
    tool.rests().await;
    assert_ne!(
        tool.runs(),
        runs,
        "{case}: the tool did not read the outside after its start"
    );
    assert_ne!(
        tool.compared(),
        before,
        "{case}: the tool's state does not hold the change"
    );
    tool.ends()
}

/// A scenario's tool as it runs in a kit.
struct Tool<S: RestartScenario> {
    scenario: S,
    kit: Kit,
    case: &'static str,
    /// The id of each act that ran.
    runs: Arc<Mutex<Vec<String>>>,
    stores: Stores,
    queues: KitQueues<S::Decide>,
}

impl<S: RestartScenario> Tool<S> {
    async fn start(scenario: S, kit: Kit, case: &'static str) -> Tool<S> {
        let runs = Arc::default();
        let stores = scenario.stores(&kit).await;
        let queues = queues(&scenario, &kit, &stores, &runs).await;
        Tool {
            scenario,
            kit,
            case,
            runs,
            stores,
            queues,
        }
    }

    /// Makes the request, which must be answered with yes, and gives how many
    /// events it got.
    async fn asks(&mut self) -> usize {
        let (thing, id, request) = self.scenario.request();
        match self.queues.request(thing, id, request).await {
            Ok(events) => events.len(),
            Err(why) => panic!("{}: {why}", self.case),
        }
    }

    /// Makes the request again with its id, once its act has ended. It must
    /// get as many events as the first time, `answered`, and change nothing.
    async fn asks_again(&mut self, answered: usize) {
        let case = "the request made again";
        let (held, effects) = (self.events(), self.scenario.effects());
        let again = self.asks().await;
        self.rests().await;
        assert_eq!(again, answered, "{case}: the caller got other events");
        assert_eq!(self.events(), held, "{case}: a store holds a new event");
        let now = self.scenario.effects();
        assert_eq!(now, effects, "{case}: an effect was done again");
    }

    /// Changes the outside, sends the news of it and lets the tool come to
    /// rest.
    async fn changes(&mut self) {
        self.queues.news(self.scenario.change());
        self.rests().await;
    }

    /// Returns once the tool has nothing left to do.
    async fn rests(&self) {
        let idle = tokio::time::timeout(RESTS_WITHIN, self.queues.idle()).await;
        assert!(
            idle.is_ok(),
            "{}: the tool still has something to do after an hour: {:?}",
            self.case,
            self.queues
                .waiting()
                .into_iter()
                .map(|waits| (waits.act, waits.why.to_string()))
                .collect::<Vec<_>>()
        );
    }

    /// Returns once the queues were killed at the case's point.
    async fn stops(&self) {
        let killed = tokio::time::timeout(RESTS_WITHIN, self.queues.killed()).await;
        assert_eq!(killed, Ok(true), "{}: the tool never came to it", self.case);
    }

    /// Shuts the stores, opens them again and starts the tool.
    async fn starts(&mut self) {
        let host = self.stores.host.as_ref();
        for store in std::iter::once(&self.stores.store).chain(host) {
            if let Err(error) = store.shut().await {
                panic!("{}: the store did not shut: {error}", self.case);
            }
        }
        self.stores = self.scenario.stores(&self.kit).await;
        self.queues = queues(&self.scenario, &self.kit, &self.stores, &self.runs).await;
    }

    /// The id of each act that ran so far.
    fn runs(&self) -> Vec<String> {
        let runs = self.runs.lock();
        runs.unwrap_or_else(PoisonError::into_inner).clone()
    }

    fn tables(&self) -> Tables {
        self.stores.store.tables().expect("the store is open")
    }

    /// How many events each of the stores holds, the thing's first.
    fn events(&self) -> Vec<u64> {
        let host = self.stores.host.as_ref();
        std::iter::once(&self.stores.store)
            .chain(host)
            .map(|store| match store.head() {
                Ok(head) => head.size,
                Err(error) => panic!("{}: a store's log did not read: {error}", self.case),
            })
            .collect()
    }

    /// The id of each act that the store holds as begun with no end.
    fn unfinished(&self, thing: &<S::Decide as Decide>::Thing) -> Vec<String> {
        let state = self.scenario.records().state(&self.tables(), thing);
        let state = state.unwrap_or_else(|words| panic!("{}: {words}", self.case));
        let acts = self.scenario.decide().unfinished(&state);
        acts.iter().map(|act| act.id().to_string()).collect()
    }

    fn compared(&self) -> S::Compared {
        let compared = self.scenario.compared(&self.tables());
        compared.unwrap_or_else(|words| panic!("{}: {words}", self.case))
    }

    /// The state that the run ends with, once no effect was done twice.
    fn ends(&self) -> S::Compared {
        let effects = self.scenario.effects();
        let mut once = BTreeSet::new();
        for effect in &effects {
            assert!(
                once.insert(effect),
                "{}: `{effect}` was done twice, by the acts {:?}",
                self.case,
                self.runs()
            );
        }
        self.compared()
    }
}

/// The queues of `scenario` on `stores`, whose acts are kept in `runs`.
async fn queues<S: RestartScenario>(
    scenario: &S,
    kit: &Kit,
    stores: &Stores,
    runs: &Arc<Mutex<Vec<String>>>,
) -> KitQueues<S::Decide> {
    let acts = Kept {
        acts: scenario.acts(),
        runs: runs.clone(),
    };
    kit.queues(
        stores.clone(),
        scenario.decide(),
        scenario.records(),
        acts,
        scenario.limits(),
    )
    .await
}

/// A tool's acts, with the id of each that ran.
struct Kept<A> {
    acts: A,
    runs: Arc<Mutex<Vec<String>>>,
}

impl<D: Decide, A: Acts<D>> Acts<D> for Kept<A> {
    async fn run(&self, thing: &D::Thing, act: &Act<D::Job>, running: Running) -> D::Outcome {
        self.runs
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(act.id().to_string());
        self.acts.run(thing, act, running).await
    }

    async fn check(
        &self,
        thing: &D::Thing,
        act: &Act<D::Job>,
        running: Running,
    ) -> Checked<D::Outcome> {
        self.acts.check(thing, act, running).await
    }
}
