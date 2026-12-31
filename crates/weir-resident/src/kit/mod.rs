//! The test kit: what a unit test of a tool takes from the resident's
//! skeleton, so that the test starts no process unless it must, waits on
//! no real time, and leaves nothing that runs
//! (weir-residents-kit-makes-a-unit-test-the-easy-test,
//! the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock,
//! a-leaked-child-fails-its-test, a-gate-test-asserts-no-real-time-bound).
//!
//! [`run`] runs a test on a runtime of one thread with tokio's clock
//! paused, and gives it a [`Kit`]: a scratch state folder with a data
//! folder in it, the edge's clock, the tasks, a store with no backend,
//! opened with the two folders so that it lies in the data folder, the
//! children, the scripted child call and the servers it starts. The data
//! folder is `data/` of the state folder, so it goes wherever the state
//! folder goes: at the kit's end, where the test panics, and where a watch
//! ends the test's process. At the kit's end, and where the
//! test panics or runs past its limit, the kit ends all that the test
//! started. The kit's end runs under the test's limit too. Each kit is on
//! the list of the process's live kits until its end has run, so that a
//! watch that ends the test's process closes the list and ends each kit
//! of the process first: every stop command runs, then each kit's
//! children are closed to new records and every group is killed, and a
//! kit that starts once the list is closed waits for the process's end.
//!
//! [`Cloud`] is a fake cloud of one store for a test, served on 127.0.0.1:
//! it speaks LiveStore's sync as the cloud's object does, writes events of
//! its own that no client pushed, answers the head key's address and the
//! snapshot ask with a head that a test seed signs over its log, and gives
//! the attachment that syncs an opening with it. It reaches no other
//! network (no-credential-in-the-repository).
//!
//! [`FakeActs`] stands in for a tool's acts: a test scripts each act by its
//! id, and the fake keeps the runs and the effects. [`Kit::queues`] opens the
//! queues that a resident opens ([`crate::queues`]) on the kit's tasks and
//! clock, as [`KitQueues`], which a test can wait on until they are idle, and
//! kill at a point that it names, as a kill of the process would.

use std::future::Future;
use std::io;
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::sync::Arc;
use std::time::{Duration, Instant};

use livestore_schema::SchemaBuilder;
use time::OffsetDateTime;
use tokio::runtime::Runtime;
use tokio::sync::{oneshot, OnceCell};
use weir_bounded::span;

use crate::check::{Fields, Spoken};
use crate::children::{Call, Child, Children, Halt, Watcher};
use crate::store::{open, Build, Folders, OpenStore, Opening};
use crate::tasks::{Clock, Tasks};

pub mod cloud;
pub(crate) mod live;
mod queues;
mod scripted;
pub(crate) mod watch;

pub use cloud::{brought, Cloud};
pub use queues::{Effect, FakeActs, KitQueues, Scripting};
pub use scripted::{Answer, Called, Scripted};

use live::{Listed, Live};
use watch::Watch;

/// The limit of a test whose setup gives none, and the most that a real
/// child of a test runs, however long its call's own limit: 10 minutes on
/// the system's clock.
pub const LIMIT: Duration = Duration::from_secs(10 * 60);

/// The kit's limit on its children at one time, where its setup gives
/// none.
pub const CHILDREN: usize = 16;

/// The most threads of the kit's blocking pool, where its setup gives
/// none: tokio's own bound.
pub const BLOCKING: usize = 512;

/// The longest that a kit's end waits for the calls that still run on its
/// blocking pool, on the system's clock, before its state folder goes.
const STILL: Duration = Duration::from_secs(5);

/// The name of the kit's store.
pub const STORE: &str = "kit";

/// The kit's data folder in its state folder. No file that the kit or the
/// resident keeps in a state folder has this name.
const DATA: &str = "data";

/// The drive of the kit's store. The kit opens it with no `host.toml` and
/// no sync of its own, so it has no backend.
pub const DRIVE: &str = "local";

/// 2026-01-01T00:00:00Z, the start time of a test whose setup gives none.
const NEW_YEAR: i64 = 1_767_225_600;

/// What a test gives its kit: its start time, its limit, the limit on its
/// children at one time, and the bound of its blocking pool.
#[derive(Clone, Copy, Debug)]
pub struct Setup {
    /// The wall time at which the edge's clock starts.
    pub start: OffsetDateTime,
    /// How long the test may run, on the system's clock.
    pub limit: Duration,
    /// How many of the kit's children may run at one time.
    pub children: usize,
    /// The most threads of the kit's blocking pool, as a tool's `main`
    /// bounds its own, so that a test holds the tool's core calls to the
    /// tool's bound.
    pub blocking: usize,
}

impl Default for Setup {
    /// `2026-01-01T00:00:00Z`, [`LIMIT`], [`CHILDREN`] and [`BLOCKING`].
    fn default() -> Setup {
        Setup {
            start: OffsetDateTime::from_unix_timestamp(NEW_YEAR).expect("a time"),
            limit: LIMIT,
            children: CHILDREN,
            blocking: BLOCKING,
        }
    }
}

/// A test's kit. Its clones share one kit.
#[derive(Clone)]
pub struct Kit(Arc<Inner>);

struct Inner {
    live: Arc<Live>,
    data: PathBuf,
    clock: Clock,
    tasks: Tasks,
    limit: usize,
    children: OnceCell<Children>,
    scripted: Scripted,
    watch: Watch,
}

/// Runs `test` on a runtime of one thread with tokio's clock paused, with
/// a new kit, then ends the kit: it runs each server's stop command, ends
/// the kit's tasks and each group that its children hold, shuts its store
/// and removes its folder. Fails the test where it, or the kit's end after
/// it, ran past its limit, or where a real child ran past its own.
pub fn run<F, Fut, T>(setup: Setup, test: F) -> T
where
    F: FnOnce(Kit) -> Fut,
    Fut: Future<Output = T>,
{
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .start_paused(true)
        .max_blocking_threads(setup.blocking)
        .build()
        .expect("the kit's runtime");
    let state = tempfile::TempDir::new().expect("the kit's state folder");
    let data = state.path().join(DATA);
    std::fs::create_dir(&data).expect("the kit's data folder");
    let listed = Listed::list(state.path().to_path_buf());
    let (past, past_limit) = oneshot::channel();
    let watch = Watch::start(setup.limit, past);
    let kit = {
        let _entered = runtime.enter();
        Kit(Arc::new(Inner {
            live: listed.live(),
            data,
            clock: Clock::starting(setup.start),
            tasks: Tasks::new(),
            limit: setup.children,
            children: OnceCell::new(),
            scripted: Scripted::default(),
            watch,
        }))
    };
    let ending = Ending {
        runtime: Some(runtime),
        state: Some(state),
        kit: kit.clone(),
        _listed: listed,
    };
    let runtime = ending.runtime.as_ref().expect("the kit's runtime");
    let mut past_limit = pin!(async {
        if past_limit.await.is_err() {
            std::future::pending::<()>().await;
        }
    });
    let answer = runtime.block_on(async {
        tokio::select! {
            biased;
            answer = test(kit.clone()) => Some(answer),
            () = &mut past_limit => None,
        }
    });
    let Some(answer) = answer else {
        panic!(
            "the test was still running at its limit of {}",
            span(setup.limit)
        );
    };
    let ended = runtime.block_on(async {
        tokio::select! {
            biased;
            () = kit.end() => true,
            () = &mut past_limit => false,
        }
    });
    assert!(
        ended,
        "the kit's end, which waits for each task on the kit's tasks, was still running at the test's limit of {}",
        span(setup.limit)
    );
    ending.close();
    answer
}

/// Has a resident that this process runs end once its runtime, or one turn
/// of a queue, stands still for `limit` in place of 60 seconds. The first
/// call holds, and it comes before the resident's runtime is built.
pub fn hangs_after(limit: Duration) {
    let _ = crate::hang::OF_TEST.set(limit);
}

impl Kit {
    /// The kit's scratch state folder, which goes at the kit's end.
    pub fn state(&self) -> &Path {
        self.0.live.folder()
    }

    /// The kit's scratch data folder, `data/` of its state folder, made at
    /// the kit's start, which goes with the state folder.
    pub fn data(&self) -> &Path {
        &self.0.data
    }

    /// The edge's clock, at the setup's start time, on the paused clock.
    pub fn clock(&self) -> Clock {
        self.0.clock
    }

    /// The kit's tasks, which end at the kit's end.
    pub fn tasks(&self) -> &Tasks {
        &self.0.tasks
    }

    /// The store of `schema`, as the cloud speaks it `spoken`, opened with
    /// the kit's data folder and state folder for the drive [`DRIVE`]
    /// through the opening a tool takes, with no `host.toml` and no sync of
    /// its own, so that it has no backend, as a store of any drive opened
    /// so has (a-drive-is-the-same-with-or-without-the-cloud), lies in
    /// `stores/kit_local/` of the kit's data folder, and each commit to it
    /// is checked against `spoken`. It shuts at the kit's end.
    ///
    /// The kit gives its own build, the revision `kit` built by `the kit`,
    /// so the store's tables hold the table `build` with that name
    /// (a-copy-names-its-build-by-the-default-of-an-empty-build-table). No
    /// two builds open it, as it lies in the test's own scratch folder; a
    /// test that opens a store with two builds opens it through
    /// [`open`](crate::store::open).
    pub async fn store(&self, schema: SchemaBuilder, spoken: Spoken) -> OpenStore {
        self.store_with(schema, spoken, Fields::default()).await
    }

    /// [`Kit::store`] with `fields`, what a tool says of its events' fields
    /// at its own opening: those that may hold a path of the computer, those
    /// that hold an identifier, those that hold a name out of a repository,
    /// those that hold words that somebody wrote for others, the folders that
    /// it knows, and its own check.
    pub async fn store_with(
        &self,
        schema: SchemaBuilder,
        spoken: Spoken,
        fields: Fields,
    ) -> OpenStore {
        let folders = Folders {
            data: self.data().to_path_buf(),
            state: self.state().to_path_buf(),
        };
        let build = Build::new("kit", "the kit");
        let mut opening = Opening::new(&folders, STORE, DRIVE, schema, spoken, build);
        opening.fields = fields;
        open(
            opening,
            self.0.tasks.tracker(),
            self.0.tasks.token().child_token(),
        )
        .await
        .unwrap_or_else(|error| panic!("the kit's store did not open: {error}"))
    }

    /// The kit's children, the tool's own child call, with their records
    /// in the kit's state folder. While any of them runs, the paused clock
    /// moves only when the test moves it. Each that is left ends at the
    /// kit's end.
    pub async fn children(&self) -> Children {
        let watcher: Arc<dyn Watcher> = Arc::new(self.0.watch.clone());
        self.0
            .children
            .get_or_init(|| async {
                Children::own_watched(
                    self.0.live.folder(),
                    &self.0.tasks,
                    self.0.limit,
                    Some(watcher),
                )
                .await
                .unwrap_or_else(|error| panic!("the kit's children: {error}"))
            })
            .await
            .clone()
    }

    /// The scripted child call, which starts no process. Each call gives the
    /// kit's one script.
    pub fn scripted(&self) -> Scripted {
        self.0.scripted.clone()
    }

    /// Starts a server with `start` through the kit's children, and keeps
    /// `stop`, the server's own command that stops it, which the kit runs
    /// at its end.
    pub async fn serve(&self, start: Call, stop: Call) -> io::Result<Child> {
        let child = self.children().await.start(start).await?;
        self.0.live.keep(stop);
        Ok(child)
    }

    /// The kit's end, on its runtime: each server's stop command, through
    /// the kit's children, each taken from the kit only as it runs, so
    /// that where the end passes the test's limit, the kit's `Drop` runs
    /// each one that the end did not start; then its tasks cancelled, each
    /// group that its children hold killed, and its tasks, its store's end
    /// among them, waited on.
    async fn end(&self) {
        while let Some(stop) = self.0.live.next() {
            let children = self.children().await;
            let what = stop.what().to_string();
            match children.output(stop, &Halt::default()).await {
                Ok(ended) if ended.status.is_some_and(|status| status.success()) => {}
                Ok(ended) => self.0.watch.fail(format!(
                    "the stop command `{what}` ended with {:?}: {}",
                    ended.status,
                    String::from_utf8_lossy(&ended.stderr)
                )),
                Err(error) => self
                    .0
                    .watch
                    .fail(format!("the stop command `{what}` did not run: {error}")),
            }
        }
        self.0.tasks.token().cancel();
        if let Some(children) = self.0.children.get() {
            children.kill_all();
        }
        self.0.tasks.ended().await;
    }
}

/// What ends the kit where its test does not end: its runtime, its state
/// folder and the kit, and the kit's place on the list of live kits, which
/// it leaves once the rest has ended.
struct Ending {
    runtime: Option<Runtime>,
    state: Option<tempfile::TempDir>,
    kit: Kit,
    _listed: Listed,
}

impl Ending {
    /// The kit's end after its test ended and its runtime's end ran: the
    /// watch stops, the runtime shuts, the folder goes, and the test fails
    /// where the kit kept a failure. A call on the blocking pool ignores the
    /// runtime's end and may still write in the folder, so the end waits for
    /// each, at most [`STILL`], and only then takes the folder away. The test
    /// fails where one still runs then.
    fn close(mut self) {
        self.kit.0.watch.stop();
        if let Some(runtime) = self.runtime.take() {
            let begun = Instant::now();
            runtime.shutdown_timeout(STILL);
            // It gives no word of what it left, and returns sooner where it
            // left nothing.
            if begun.elapsed() >= STILL {
                self.kit.0.watch.fail(format!(
                    "a call on the blocking pool still ran {}s after the test's end",
                    STILL.as_secs()
                ));
            }
        }
        if let Some(state) = self.state.take() {
            let folder = state.path().to_path_buf();
            state.close().unwrap_or_else(|error| {
                panic!(
                    "the kit's state folder {} did not go: {error}; still there: {}",
                    folder.display(),
                    left(&folder).join(", ")
                )
            });
        }
        let failures = self.kit.0.watch.failures();
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}

/// Each file that is still under `folder`, and each folder there that is empty
/// or does not read, by its path from `folder`, in order.
pub(crate) fn left(folder: &Path) -> Vec<String> {
    let mut left = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(at) = folders.pop() {
        let held: Vec<_> = std::fs::read_dir(&at)
            .map(|entries| entries.flatten().collect())
            .unwrap_or_default();
        if held.is_empty() && at != folder {
            left.push(at);
        }
        for entry in held {
            match entry.file_type() {
                Ok(kind) if kind.is_dir() => folders.push(entry.path()),
                _ => left.push(entry.path()),
            }
        }
    }
    left.sort();
    left.iter()
        .map(|path| path.strip_prefix(folder).unwrap_or(path))
        .map(|path| path.display().to_string())
        .collect()
}

impl Drop for Ending {
    /// The kit's end where its test panicked or ran past its limit, with no
    /// runtime: the watch stops, as the kit has answered; each server's
    /// stop command that has not run runs through
    /// [`Direct`](crate::children::Direct), each to its limit; the runtime
    /// shuts with no wait; each recorded group is killed; and the folder
    /// goes.
    fn drop(&mut self) {
        let Some(runtime) = self.runtime.take() else {
            return;
        };
        self.kit.0.watch.stop();
        self.kit.0.live.stop_each();
        runtime.shutdown_background();
        self.kit.0.live.kill_each();
        drop(self.state.take());
    }
}
