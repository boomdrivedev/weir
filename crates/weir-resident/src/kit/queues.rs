//! The kit's stand-in for a tool's acts, and a tool's queues on the kit's
//! tasks and clock, which a test can kill where it names.

use std::collections::HashMap;
use std::ops::Deref;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::sync::watch;

use super::watch::Watch;
use super::Kit;
use crate::queues::{
    Act, Acts, Checked, Decide, Limit, Queues, Records, Running, StopPoint, Stores,
};
use crate::tasks::Tasks;

/// The kit's fake of a tool's acts. The test scripts each act by its id. A
/// run of an act with no script fails the test, naming the act. The fake
/// starts no process, and keeps each run and each effect, so it stands for
/// the outside that outlives a kill of the queues. Its clones are one fake.
///
/// ```ignore
/// let acts = FakeActs::of(&kit);
/// acts.reply("push-1", Ok(())).after(Duration::from_secs(20));
/// let queues = kit.queues(stores, Doors, DoorRecords, acts.clone(), vec![]).await;
/// queues.request("front".into(), "press-1", Request::Push).await?;
/// queues.idle().await;
/// assert_eq!(acts.effects(), ["push-1"]);
/// ```
pub struct FakeActs<D: Decide>(Arc<Fake<D>>);

struct Fake<D: Decide> {
    watch: Watch,
    done: Mutex<Done<D>>,
}

struct Done<D: Decide> {
    scripts: HashMap<String, Script<D>>,
    runs: Vec<String>,
    effects: Vec<String>,
}

/// How one act goes.
struct Script<D: Decide> {
    ends: Ends<D>,
    after: Duration,
    effect: Effect,
    /// Whether a held reply was let go, or none for one that nothing holds.
    held: Option<watch::Sender<bool>>,
}

impl<D: Decide> Clone for Script<D> {
    fn clone(&self) -> Script<D> {
        Script {
            ends: self.ends.clone(),
            after: self.after,
            effect: self.effect,
            held: self.held.clone(),
        }
    }
}

/// How a run ends.
enum Ends<D: Decide> {
    Reply(D::Outcome),
    Panic(String),
}

impl<D: Decide> Clone for Ends<D> {
    fn clone(&self) -> Ends<D> {
        match self {
            Ends::Reply(outcome) => Ends::Reply(outcome.clone()),
            Ends::Panic(words) => Ends::Panic(words.clone()),
        }
    }
}

/// When the effect of an act takes place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// As its run starts, so that it stands though the run never answers.
    AtStart,
    /// As its run answers or panics.
    AtReply,
    /// Never, as for a push that is refused.
    Never,
}

impl<D: Decide> Clone for FakeActs<D> {
    fn clone(&self) -> FakeActs<D> {
        FakeActs(self.0.clone())
    }
}

impl<D: Decide> FakeActs<D> {
    /// A fake with no script, whose failures fail the test of `kit`.
    pub fn of(kit: &Kit) -> FakeActs<D> {
        FakeActs(Arc::new(Fake {
            watch: kit.0.watch.clone(),
            done: Mutex::new(Done {
                scripts: HashMap::new(),
                runs: Vec::new(),
                effects: Vec::new(),
            }),
        }))
    }

    /// Has each run of the act `id` from now on answer `outcome`, a failure
    /// of the tool's among them, at once, with its effect at the reply.
    pub fn reply(&self, id: &str, outcome: D::Outcome) -> Scripting<'_, D> {
        self.script(id, Ends::Reply(outcome), None)
    }

    /// Has each run of the act `id` from now on panic with `words`, at once,
    /// with its effect as it panics.
    pub fn panic(&self, id: &str, words: &str) -> Scripting<'_, D> {
        self.script(id, Ends::Panic(words.to_string()), None)
    }

    /// Has each run of the act `id` from now on answer `outcome` only once
    /// [`FakeActs::let_go`] lets it, with its effect at the reply.
    pub fn hold(&self, id: &str, outcome: D::Outcome) -> Scripting<'_, D> {
        self.script(id, Ends::Reply(outcome), Some(watch::Sender::new(false)))
    }

    /// Lets the held reply of the act `id` go.
    pub fn let_go(&self, id: &str) {
        let held = self
            .done()
            .scripts
            .get(id)
            .and_then(|script| script.held.clone());
        held.unwrap_or_else(|| panic!("the test holds no reply of the act `{id}`"))
            .send_replace(true);
    }

    /// The id of each act that ran, in the order that the runs began, one for
    /// each run.
    pub fn runs(&self) -> Vec<String> {
        self.done().runs.clone()
    }

    /// The id of each act whose effect took place, in their order, one for
    /// each time.
    pub fn effects(&self) -> Vec<String> {
        self.done().effects.clone()
    }

    fn script(
        &self,
        id: &str,
        ends: Ends<D>,
        held: Option<watch::Sender<bool>>,
    ) -> Scripting<'_, D> {
        self.done().scripts.insert(
            id.to_string(),
            Script {
                ends,
                after: Duration::ZERO,
                effect: Effect::AtReply,
                held,
            },
        );
        Scripting {
            fake: self,
            id: id.to_string(),
        }
    }

    /// What the fake keeps, though a thread panicked holding it.
    fn done(&self) -> MutexGuard<'_, Done<D>> {
        self.0.done.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The script of an act that the test just gave, to say more of it.
pub struct Scripting<'a, D: Decide> {
    fake: &'a FakeActs<D>,
    id: String,
}

impl<D: Decide> Scripting<'_, D> {
    /// Has the run end only `time` after its start, or after a held reply is
    /// let go, on tokio's clock. A time inside the act's timeout is a slow
    /// act, and one past it a late act, which ignores its halt.
    pub fn after(self, time: Duration) -> Self {
        self.with(|script| script.after = time)
    }

    /// Has the effect take place at `effect`.
    pub fn effect(self, effect: Effect) -> Self {
        self.with(|script| script.effect = effect)
    }

    fn with(self, change: impl FnOnce(&mut Script<D>)) -> Self {
        if let Some(script) = self.fake.done().scripts.get_mut(&self.id) {
            change(script);
        }
        self
    }
}

impl<D: Decide> Acts<D> for FakeActs<D> {
    async fn run(&self, _: &D::Thing, act: &Act<D::Job>, _: Running) -> D::Outcome {
        let id = act.id();
        let script = {
            let mut done = self.done();
            done.runs.push(id.to_string());
            let script = done.scripts.get(id).cloned();
            if script
                .as_ref()
                .is_some_and(|script| script.effect == Effect::AtStart)
            {
                done.effects.push(id.to_string());
            }
            script
        };
        let Some(script) = script else {
            let words = format!("the act `{id}` ran, and the test scripted no reply of it");
            self.0.watch.fail(words);
            return std::future::pending().await;
        };
        if let Some(held) = &script.held {
            // The script holds the sender, so the wait ends only once let go.
            let _ = held.subscribe().wait_for(|let_go| *let_go).await;
        }
        if !script.after.is_zero() {
            tokio::time::sleep(script.after).await;
        }
        if script.effect == Effect::AtReply {
            self.done().effects.push(id.to_string());
        }
        match script.ends {
            Ends::Reply(outcome) => outcome,
            Ends::Panic(words) => std::panic::resume_unwind(Box::new(words)),
        }
    }

    /// Answers from the effects: an act whose effect took place happened,
    /// with its scripted outcome, and any other was not done.
    async fn check(&self, _: &D::Thing, act: &Act<D::Job>, _: Running) -> Checked<D::Outcome> {
        let done = self.done();
        if !done.effects.iter().any(|id| id == act.id()) {
            return Checked::NotDone;
        }
        match done.scripts.get(act.id()).map(|script| script.ends.clone()) {
            Some(Ends::Reply(outcome)) => Checked::Happened(outcome),
            Some(Ends::Panic(words)) => {
                Checked::Unknown(format!("the act took effect and then panicked: {words}"))
            }
            None => Checked::Unknown("the test scripted no reply of it".to_string()),
        }
    }
}

impl Kit {
    /// The queues of a tool as a resident opens them ([`Queues::open`]), on
    /// the kit's tasks and clock, with the kit's [`FakeActs`] or acts of the
    /// test's own. Fails the test where the store's things do not read.
    pub async fn queues<D: Decide>(
        &self,
        stores: Stores,
        decide: D,
        records: impl Records<D>,
        acts: impl Acts<D>,
        limits: Vec<Limit>,
    ) -> KitQueues<D> {
        let tasks = self.tasks().scope();
        let queues = Queues::open(stores, decide, records, acts, limits, &tasks)
            .await
            .unwrap_or_else(|words| panic!("the kit's queues did not open: {words}"));
        KitQueues { queues, tasks }
    }
}

/// A tool's queues in a kit: the queues themselves, and what a test alone
/// does with them.
pub struct KitQueues<D: Decide> {
    queues: Queues<D>,
    tasks: Tasks,
}

impl<D: Decide> Deref for KitQueues<D> {
    type Target = Queues<D>;

    fn deref(&self) -> &Queues<D> {
        &self.queues
    }
}

impl<D: Decide> KitQueues<D> {
    /// Returns once the queues have no message and no act left, or are
    /// killed.
    pub async fn idle(&self) {
        tokio::select! {
            () = self.queues.idle() => {}
            () = self.queues.killed() => {}
        }
    }

    /// Has the queues killed where they first come to `point`. A test arms it
    /// before what it asks of the queues.
    pub fn kill_at(&self, point: StopPoint) {
        self.queues.arm(point);
    }

    /// Returns once the queues were killed at the point that the test named,
    /// with none of their tasks left, or are idle and were not. Says whether
    /// they were killed.
    pub async fn killed(&self) -> bool {
        let killed = tokio::select! {
            biased;
            () = self.queues.killed() => true,
            () = self.queues.idle() => false,
        };
        if killed {
            self.tasks.ended().await;
        }
        killed
    }

    /// Kills the queues now, as a kill of their process would: each task
    /// drops where it is, with no grace, and no caller gets a yes. What the
    /// outside and the store hold stays. Returns once no task is left.
    pub async fn kill(&self) {
        self.queues.kill();
        self.tasks.ended().await;
    }
}
