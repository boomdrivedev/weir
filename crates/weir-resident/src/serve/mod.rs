//! A resident serves its open stores to the other programs of its user on
//! its host, on its own Unix socket
//! (each-resident-serves-its-stores-to-a-caller-on-the-host,
//! residents-speak-json-lines-over-a-unix-socket). A caller sends its
//! hello, and then one ask after another: a store's events after a number,
//! a subscription to each event as it enters the store, or a commit. The
//! lines are [`wire`]'s, which also says what a caller keeps as its
//! position and what a commit promises.
//!
//! A tool makes one [`Serving`], gives it each store that it opens, and
//! has it [`listen`](Serving::listen) at a path, or serve
//! [`on`](Serving::on) a socket that its service manager hands over. A
//! tool with asks of its own answers them on the same socket through
//! [`Asks`], and one that keeps a socket of its own has
//! [`Serving::answer`] answer the asks that have an `op`.
//!
//! How a program finds its resident, starts one or waits for one, the
//! folder of the socket, and a restart in place stay the tool's.
//!
//! # The bounds
//!
//! A line in is at most [`LONGEST_LINE`] long, a hello comes within
//! [`HELLO_WITHIN`], a caller takes each line within [`TAKEN_WITHIN`], and
//! a commit is answered within [`HELD_WITHIN`](crate::store::HELD_WITHIN)
//! (no-wait-on-another-tool-holds-a-resident-past-its-bounds). A connection
//! waits between two asks without a limit. A stop of the tasks takes no new
//! connection, gives an ask that is being answered
//! [`COMMIT_ENDS_WITHIN`] to end, a tool's own too, and then ends each
//! connection.

mod connection;
pub(crate) mod follow;
mod socket;
pub mod wire;

use std::collections::HashMap;
use std::fmt;
use std::future::Future;
use std::io;
use std::path::Path;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::UnixListener;
use tokio_util::sync::CancellationToken;

pub use connection::{Connection, HELLO_WITHIN, LONGEST_LINE, TAKEN_WITHIN};
pub use socket::SocketError;

use crate::check::Misfit;
use crate::store::{CommitAtError, OpenStore, COMMIT_ENDS_WITHIN};
use crate::tasks::Tasks;
use connection::{own_user, past};
use follow::{Follower, Unfollowed};
use wire::{Ask, At, CallerHello, Code, Hello, Line, NewEvent, Refusal, Unread, STORES};

/// How long the loop of accepts waits after one fails, as where the process
/// has no file descriptor left.
const ACCEPTS_AGAIN: Duration = Duration::from_millis(100);

/// What a resident says of its tool in its hello.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct About {
    /// The tool's version.
    pub version: String,
    /// The tool's revision.
    pub revision: String,
    /// What built the tool.
    pub build: String,
    /// The version of the tool's own protocol.
    pub protocol: u32,
}

/// The caller of a tool's own ask.
#[derive(Debug, Clone)]
pub struct Caller {
    /// The caller's hello.
    pub hello: CallerHello,
    /// The caller's process id, where the operating system gives it.
    pub pid: Option<u32>,
    /// Cancelled when the resident stops. An answer that runs on ends
    /// [`COMMIT_ENDS_WITHIN`] after it.
    pub stop: CancellationToken,
}

/// The answer of a tool to one ask of its own, as it is being given. A
/// failure ends the connection.
pub type Answering<'a> = Pin<Box<dyn Future<Output = io::Result<()>> + Send + 'a>>;

/// A tool's own asks, each a line with no `op`, on the socket that weir
/// serves.
pub trait Asks: Send + Sync {
    /// Answers `ask`, a JSON object, with one line or with many. A panic
    /// ends the caller's connection and no other.
    fn answer<'a>(&'a self, ask: &'a Value, caller: &'a Caller, lines: Writer<'a>)
        -> Answering<'a>;
}

/// Where a tool writes the lines of its answer, each to the bound of
/// [`Connection::write`].
pub struct Writer<'a> {
    lines: &'a mut (dyn Lines + Send),
    stop: &'a CancellationToken,
}

impl fmt::Debug for Writer<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Writer").finish_non_exhaustive()
    }
}

impl Writer<'_> {
    /// Writes `line` as one line. A failure says that the connection has
    /// ended, or that `line` has no form in JSON.
    pub async fn write<T: Serialize + ?Sized>(&mut self, line: &T) -> io::Result<()> {
        let line = serde_json::to_value(line)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "the line is not JSON"));
        self.lines.line(line, self.stop).await
    }
}

/// A connection over any stream, as [`Writer`] writes to it.
trait Lines {
    /// Sends `line` as an answer.
    fn line<'a>(
        &'a mut self,
        line: io::Result<Value>,
        stop: &'a CancellationToken,
    ) -> Answering<'a>;
}

impl<S: AsyncRead + AsyncWrite + Unpin + Send> Lines for Connection<S> {
    fn line<'a>(
        &'a mut self,
        line: io::Result<Value>,
        stop: &'a CancellationToken,
    ) -> Answering<'a> {
        Box::pin(async move { self.send(&line?, stop, COMMIT_ENDS_WITHIN).await })
    }
}

/// The served stores, each by its id.
type Served = Arc<Mutex<HashMap<String, Weak<OpenStore>>>>;

/// The serving of a resident's open stores. Its clones serve the same
/// stores.
#[derive(Clone)]
pub struct Serving {
    about: About,
    tasks: Tasks,
    stores: Served,
    asks: Option<Arc<dyn Asks>>,
    /// The user whose processes are answered: this process's own, but
    /// where a test gives another.
    pub(crate) user: u32,
}

impl fmt::Debug for Serving {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Serving")
            .field("about", &self.about)
            .finish_non_exhaustive()
    }
}

impl Serving {
    /// A serving of no store yet, by the resident of the tool that `about`
    /// names, whose accepts and connections are tasks of `tasks` and end at
    /// their stop.
    pub fn new(about: About, tasks: &Tasks) -> Serving {
        Serving {
            about,
            tasks: tasks.clone(),
            stores: Served::default(),
            asks: None,
            user: own_user(),
        }
    }

    /// The same serving, which passes each ask with no `op` to `asks`. A
    /// clone made before does not. With none, such an ask is refused.
    pub fn asks(mut self, asks: impl Asks + 'static) -> Serving {
        self.asks = Some(Arc::new(asks));
        self
    }

    /// Serves `store` by its id, in the place of the store served by that
    /// id before. It keeps no store open: a store that is shut or dropped
    /// is served no more.
    pub fn store(&self, store: &Arc<OpenStore>) {
        let mut stores = self.stores();
        stores.retain(|_, held| held.strong_count() > 0);
        stores.insert(store.id().to_string(), Arc::downgrade(store));
    }

    /// Makes the resident's socket at `path`, with the mode 0600, and
    /// serves on it. Where the path holds a socket that no process answers
    /// on, the new one takes its place. Where a process answers, or the
    /// path holds anything but a socket, it refuses and changes nothing.
    /// The folder is the tool's, which lets its own user alone into it.
    pub async fn listen(&self, path: &Path) -> Result<(), SocketError> {
        let listener = socket::listening(path).await?;
        self.on(listener);
        Ok(())
    }

    /// Serves on `listener`, a socket that already listens, as a service
    /// manager hands one over.
    pub fn on(&self, listener: UnixListener) {
        let serving = self.clone();
        self.tasks.spawn(|stop| async move {
            loop {
                let accepted = tokio::select! {
                    biased;
                    () = stop.cancelled() => return,
                    accepted = listener.accept() => accepted,
                };
                match accepted {
                    Ok((stream, _)) => {
                        // Another user's connection closes here.
                        if let Ok(lines) = Connection::of_user(stream, serving.user) {
                            let serving = serving.clone();
                            serving
                                .tasks
                                .clone()
                                .spawn(|stop| async move { serving.converse(lines, &stop).await });
                        }
                    }
                    Err(_) => {
                        tokio::select! {
                            () = stop.cancelled() => return,
                            () = tokio::time::sleep(ACCEPTS_AGAIN) => {}
                        }
                    }
                }
            }
        });
    }

    /// Answers `ask`, which has an `op`, on `lines`, a connection that the
    /// tool took on a socket of its own, as on a socket that weir serves. A
    /// failure says that the connection has ended. A subscription ends with
    /// its store or its connection. A line that comes meanwhile is the next
    /// that [`Connection::next`] gives.
    pub async fn answer(&self, lines: &mut Connection, ask: &Value) -> io::Result<()> {
        self.answers(lines, ask, self.tasks.token()).await
    }

    /// The served stores.
    fn stores(&self) -> MutexGuard<'_, HashMap<String, Weak<OpenStore>>> {
        self.stores.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The store served by `id`, until its shut begins.
    fn served(&self, id: &str) -> Option<Arc<OpenStore>> {
        self.stores()
            .get(id)
            .and_then(Weak::upgrade)
            .filter(|store| !store.ending().is_cancelled())
    }

    /// Why the store `id` is not served: it stopped, where LiveStore shut it by
    /// itself, and otherwise it is shut or was never served.
    fn gone(&self, id: &str) -> CommitAtError {
        let store = self.stores().get(id).and_then(Weak::upgrade);
        store.map_or(CommitAtError::Shut, |store| store.gone())
    }

    /// The refusal of a read of the store `id`.
    fn unfollowed(&self, id: &str, why: &Unfollowed) -> Refusal {
        let (code, why, last) = match why {
            Unfollowed::Shut => return refused(id, &self.gone(id)),
            Unfollowed::Log => (
                Code::Unreadable,
                format!("the log of the store {id} does not read"),
                None,
            ),
            Unfollowed::PastEnd { last } => (
                Code::PastEnd,
                format!("the last event of the store {id} is {last}, so no event of it gave the number that the ask names"),
                Some(*last),
            ),
        };
        Refusal {
            store: Some(id.to_string()),
            last,
            ..Refusal::new(code, why)
        }
    }

    /// Answers a caller's hello and then each of its asks, until the
    /// connection ends or `stop` is cancelled.
    pub(crate) async fn converse<S>(&self, mut lines: Connection<S>, stop: &CancellationToken)
    where
        S: AsyncRead + AsyncWrite + Unpin + Send,
    {
        let hello = tokio::select! {
            biased;
            () = stop.cancelled() => return,
            hello = lines.hello() => hello,
        };
        let Some(hello) = hello else { return };
        let caller = Caller {
            hello,
            pid: lines.pid(),
            stop: stop.clone(),
        };
        let own = Line::Hello(Hello {
            version: self.about.version.clone(),
            revision: self.about.revision.clone(),
            build: self.about.build.clone(),
            protocol: self.about.protocol,
            stores: STORES,
            pid: std::process::id(),
        });
        let mut answered = answer(&mut lines, &own, stop).await;
        while answered.is_ok() {
            let ask = tokio::select! {
                biased;
                () = stop.cancelled() => return,
                ask = lines.next() => ask,
            };
            let Some(ask) = ask else { return };
            answered = match &self.asks {
                Some(asks) if ask.get("op").is_none() => {
                    let writer = Writer {
                        lines: &mut lines,
                        stop,
                    };
                    tokio::select! {
                        biased;
                        answered = asks.answer(&ask, &caller, writer) => answered,
                        () = past(stop, COMMIT_ENDS_WITHIN) => return,
                    }
                }
                _ => self.answers(&mut lines, &ask, stop).await,
            };
        }
    }

    /// Answers `ask` on `lines`.
    async fn answers<S>(
        &self,
        lines: &mut Connection<S>,
        ask: &Value,
        stop: &CancellationToken,
    ) -> io::Result<()>
    where
        S: AsyncRead + AsyncWrite + Unpin + Send,
    {
        match Ask::read(ask) {
            Err(Unread { why }) => refuse(lines, Refusal::new(Code::Unread, why), stop).await,
            Ok(Ask::After { store, after }) => {
                self.follows(lines, &store, Some(after), false, stop).await
            }
            Ok(Ask::Subscribe { store, after }) => {
                self.follows(lines, &store, after, true, stop).await
            }
            Ok(Ask::Commit {
                store,
                events,
                last,
            }) => self.commits(lines, &store, events, last, stop).await,
        }
    }

    /// Answers with the events of the store `id` after `after`, and, where
    /// it `goes_on`, with each later one as it enters the store.
    async fn follows<S>(
        &self,
        lines: &mut Connection<S>,
        id: &str,
        after: Option<u64>,
        goes_on: bool,
        stop: &CancellationToken,
    ) -> io::Result<()>
    where
        S: AsyncRead + AsyncWrite + Unpin + Send,
    {
        let Some(store) = self.served(id) else {
            return refuse(lines, self.unfollowed(id, &Unfollowed::Shut), stop).await;
        };
        // Neither what a wait holds, nor the wait, keeps the store open.
        let ending = store.ending();
        let held = Arc::downgrade(&store);
        let (Some(mut states), Some(mut causes)) = (store.states(), store.causes()) else {
            return refuse(lines, self.unfollowed(id, &Unfollowed::Shut), stop).await;
        };
        let started = self
            .tasks
            .core_caught(move |_| Follower::start(&store, after))
            .await;
        let mut follower = match started.unwrap_or(Err(Unfollowed::Log)) {
            Ok(follower) => follower,
            Err(why) => return refuse(lines, self.unfollowed(id, &why), stop).await,
        };
        let mut told: Option<At> = None;
        let mut gave = false;
        loop {
            if stop.is_cancelled() {
                return Err(stopping());
            }
            // Marked as seen before the look, so that a change that comes
            // during the look wakes the wait after it.
            states.borrow_and_update();
            let stopped = causes.borrow_and_update().is_some();
            let Some(store) = held.upgrade() else {
                return refuse(lines, self.unfollowed(id, &Unfollowed::Shut), stop).await;
            };
            let looked = self
                .tasks
                .core_caught(move |_| {
                    let look = follower.look(&store);
                    (follower, look)
                })
                .await;
            let look = match looked {
                Ok((back, Ok(look))) => {
                    follower = back;
                    look
                }
                Ok((_, Err(why))) => return refuse(lines, self.unfollowed(id, &why), stop).await,
                Err(_) => return refuse(lines, self.unfollowed(id, &Unfollowed::Log), stop).await,
            };
            if let Some(number) = look.renumbered {
                give(lines, &Line::Renumbered(number), stop).await?;
                gave = true;
            }
            for event in look.events {
                give(lines, &Line::Event(event), stop).await?;
                gave = true;
            }
            if !look.ended {
                continue;
            }
            if gave || told.is_none_or(|told| told.settled != look.at.settled) {
                give(lines, &Line::At(look.at), stop).await?;
                told = Some(look.at);
                gave = false;
            }
            if !goes_on {
                return Ok(());
            }
            if stopped {
                let refusal = refused(id, &CommitAtError::Stopped);
                return refuse(lines, refusal, stop).await;
            }
            loop {
                let reads = !lines.has_kept();
                tokio::select! {
                    biased;
                    () = stop.cancelled() => return Err(stopping()),
                    () = ending.cancelled() => {
                        return refuse(lines, self.unfollowed(id, &Unfollowed::Shut), stop).await;
                    }
                    line = lines.next(), if reads => match line {
                        Some(line) => lines.keep(line),
                        None => return Err(io::ErrorKind::UnexpectedEof.into()),
                    },
                    // A leader that goes says why first.
                    Ok(()) = causes.changed() => break,
                    Ok(()) = states.changed() => break,
                }
            }
        }
    }

    /// Commits `events` to the store `id`, and answers their numbers.
    async fn commits<S>(
        &self,
        lines: &mut Connection<S>,
        id: &str,
        events: Vec<NewEvent>,
        last: Option<u64>,
        stop: &CancellationToken,
    ) -> io::Result<()>
    where
        S: AsyncRead + AsyncWrite + Unpin + Send,
    {
        let events = events
            .into_iter()
            .map(|event| (event.name, event.args))
            .collect();
        // No log reaches the greatest number, so one past it has moved too.
        let last = last.map(|last| i64::try_from(last).unwrap_or(i64::MAX));
        let written = match self.served(id) {
            None => Err(self.gone(id)),
            Some(store) => tokio::select! {
                biased;
                written = store.commit_at(events, last) => written,
                () = past(stop, COMMIT_ENDS_WITHIN) => return Err(stopping()),
            },
        };
        match written {
            Ok(numbers) => {
                let numbers = numbers.into_iter().map(number).collect();
                answer(lines, &Line::Committed(numbers), stop).await
            }
            Err(why) => refuse(lines, refused(id, &why), stop).await,
        }
    }
}

/// A number of a log as a line gives it.
fn number(at: i64) -> u64 {
    u64::try_from(at).unwrap_or_default()
}

/// The end of a connection at the resident's stop.
fn stopping() -> io::Error {
    io::Error::new(io::ErrorKind::ConnectionAborted, "the resident is stopping")
}

/// Sends `line`, which ends an answer or is one, for a while after a stop
/// too.
async fn answer<S: AsyncRead + AsyncWrite + Unpin>(
    lines: &mut Connection<S>,
    line: &Line,
    stop: &CancellationToken,
) -> io::Result<()> {
    lines.send(line, stop, COMMIT_ENDS_WITHIN).await
}

/// Sends `line`, one of many of an answer that a stop cuts short.
async fn give<S: AsyncRead + AsyncWrite + Unpin>(
    lines: &mut Connection<S>,
    line: &Line,
    stop: &CancellationToken,
) -> io::Result<()> {
    lines.send(line, stop, Duration::ZERO).await
}

/// Sends `refusal` as an answer.
async fn refuse<S: AsyncRead + AsyncWrite + Unpin>(
    lines: &mut Connection<S>,
    refusal: Refusal,
    stop: &CancellationToken,
) -> io::Result<()> {
    answer(lines, &Line::Refused(refusal), stop).await
}

/// The refusal of a commit to the store `id`. It holds no word of
/// LiveStore's or of a materializer's, which can hold an argument's value;
/// the store's health names the cause of a stop.
fn refused(id: &str, why: &CommitAtError) -> Refusal {
    let (code, words) = match why {
        CommitAtError::Shut => (
            Code::Unserved,
            format!("the resident does not serve the store {id}, or has shut it"),
        ),
        CommitAtError::Restore => (
            Code::Restore,
            format!("the restored history of the store {id} was refused, so it takes no commit"),
        ),
        CommitAtError::Unfit(Misfit { at, event, why }) => (
            Code::Unfit,
            format!("the event {at} of the commit, `{event}`, does not fit the store {id}: {why}"),
        ),
        CommitAtError::Untaken { at, event } => (
            Code::Untaken,
            format!("the tables of the store {id} cannot take the event {at} of the commit, `{event}`"),
        ),
        CommitAtError::Moved { last } => (
            Code::Moved,
            format!("the last event of the store {id} is {last}, not the one that the commit names"),
        ),
        CommitAtError::Busy => (
            Code::Busy,
            format!("the store {id} was busy with other writes for the commit's whole time, so none of it is written or will be"),
        ),
        CommitAtError::Unheld => (
            Code::Unheld,
            format!("the store {id} did not say in time that it holds the commit's events, which may still be written"),
        ),
        CommitAtError::Stopped => (
            Code::Stopped,
            format!("the leader of the store {id} has stopped, so it takes no event until it is opened again"),
        ),
    };
    let (at, event) = match why {
        CommitAtError::Unfit(Misfit { at, event, .. }) | CommitAtError::Untaken { at, event } => {
            (Some(*at as u64), Some(event.clone()))
        }
        _ => (None, None),
    };
    let last = match why {
        CommitAtError::Moved { last } => Some(number(*last)),
        _ => None,
    };
    Refusal {
        store: Some(id.to_string()),
        at,
        event,
        last,
        ..Refusal::new(code, words)
    }
}
