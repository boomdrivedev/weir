//! A command's asks of its tool's resident, over the resident's own Unix
//! socket (residents-speak-json-lines-over-a-unix-socket). A client is
//! synchronous: it starts no thread and builds no runtime
//! (a-residents-core-stays-synchronous-behind-a-tokio-edge).
//!
//! A resident can end while it answers, as at a hand-over to a newer version
//! or at the end of the run that it lives in. A client that saw its resident
//! end waits for the next one, and starts none itself
//! (the-service-manager-starts-each-resident). What it then does rests on the
//! ask:
//!
//! - **A read** ([`Client::read`], [`Client::after`]) is asked once more, from
//!   its start, and its caller gets the lines of the second answer alone.
//! - **A commit** ([`Client::commit`]) is never sent again blindly, since the
//!   resident can have written it before it ended. The client looks in the
//!   store for the ids that the events hold, and sends them again only where
//!   the store holds none, and only onto the last event of that look: where
//!   any event came since, the store refuses and the client looks again. What
//!   the client can't know, it says as [`Unanswered::Unknown`], and any other
//!   failure of a commit means that the store holds none of its events.
//! - **A change of the tool's own** ([`Client::once`]) is asked one time. Where
//!   the resident ended in the middle of it, the tool looks for the change's
//!   event by its id.
//!
//! The next resident can be of another version. A client asks nothing of one
//! that is older than the one that ended, or that speaks other lines.
//!
//! ```no_run
//! # fn main() -> Result<(), weir_resident::client::Unanswered> {
//! use std::time::Duration;
//! use weir_resident::client::Client;
//! use weir_resident::serve::wire::CallerHello;
//!
//! let resident = Client {
//!     path: "/home/someone/.local/state/tool/host.sock".into(),
//!     hello: CallerHello { client: "tool".into(), version: "1.2.0".into() },
//!     within: Duration::from_secs(60),
//!     next: Duration::from_secs(5),
//! };
//! let (events, at) = resident.after("notes_local", 0)?;
//! println!("{} events, settled up to {}", events.len(), at.settled);
//! # Ok(())
//! # }
//! ```

use std::cell::Cell;
use std::fmt;
use std::io::{self, BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde::{Deserialize as _, Serialize};
use serde_json::Value;

use crate::serve::wire::{Ask, At, CallerHello, Code, Event, Line, NewEvent, Refusal};
use crate::version::{older, Version};

/// The pause between two looks for the next resident.
const LOOK: Duration = Duration::from_millis(20);

/// How many times a commit is sent onto the last event of a look, where other
/// events come between each look and the commit.
const SENDS: usize = 10;

/// A client of the resident of its tool. Each ask is a connection of its own.
#[derive(Clone, Debug)]
pub struct Client {
    /// The path of the resident's socket.
    pub path: PathBuf,
    /// The client's hello.
    pub hello: CallerHello,
    /// How long the resident may take for each part of an answer, and to take
    /// each part of an ask. A commit is answered within
    /// [`HELD_WITHIN`](crate::store::HELD_WITHIN), so one needs more.
    pub within: Duration,
    /// How long the client waits for the next resident, once it saw one end.
    pub next: Duration,
}

/// The events that a client commits as one, and how it knows them again.
#[derive(Clone, Copy)]
pub struct Commit<'a> {
    /// The store's id.
    pub store: &'a str,
    /// The events, each holding an id that no other event of the store has.
    pub events: &'a [NewEvent],
    /// The number of the last event that the caller read, or none to write
    /// the events after whatever came.
    pub last: Option<u64>,
    /// A settled number of the store from before the caller made the events,
    /// or 0: a look for them reads the events after it.
    pub since: u64,
    /// The id that the event of a name and its arguments holds, or none for an
    /// event that holds none.
    pub id: &'a dyn Fn(&str, &Value) -> Option<String>,
}

impl fmt::Debug for Commit<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The arguments can hold a value that no line may show.
        f.debug_struct("Commit")
            .field("store", &self.store)
            .field("events", &self.events.len())
            .finish_non_exhaustive()
    }
}

/// Why an ask got no whole answer.
#[derive(Debug)]
pub enum Unanswered {
    /// No resident answers on the socket, so nothing was asked.
    Absent(io::Error),
    /// The resident ended before its answer did. A read met that twice, or
    /// found no next resident in time.
    Ended,
    /// The resident did not answer in time. It may still do what was asked.
    Late,
    /// The resident refused the ask, and did nothing of it.
    Refused(Refusal),
    /// It is not known whether the store holds the commit's events, for the
    /// reason given, so the caller does not commit them again.
    /// [`Client::taken`] says it once a resident answers.
    Unknown(Box<Unanswered>),
    /// The next resident is older than the one that ended, so nothing was
    /// asked of it: the service that starts it needs an update.
    Older {
        /// The version of the resident that ended.
        ended: String,
        /// The version of the next one.
        next: String,
    },
    /// The next resident speaks other lines than the one that ended, so nothing
    /// was asked of it: the program that asks needs an update.
    Changed {
        /// The version of the resident that ended.
        ended: String,
        /// The version of the next one.
        next: String,
    },
    /// The ask or a line of the answer is not in its form, as the words say.
    Unread(String),
    /// The operating system refused a step.
    Failed(io::Error),
}

impl fmt::Display for Unanswered {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unanswered::Absent(error) => write!(f, "no resident answers: {error}"),
            Unanswered::Ended => f.write_str("the resident ended before it had answered"),
            Unanswered::Late => f.write_str("the resident did not answer in time"),
            Unanswered::Refused(refusal) => f.write_str(&refusal.why),
            Unanswered::Unknown(why) => {
                write!(f, "it is not known whether the events are written: {why}")
            }
            Unanswered::Older { ended, next } => write!(
                f,
                "the resident that answers is {next}, older than {ended}, which ran before it: \
                 update the service that starts it"
            ),
            Unanswered::Changed { ended, next } => write!(
                f,
                "the resident is now {next}, which speaks other lines than {ended}: \
                 run the ask again with the new version"
            ),
            Unanswered::Unread(why) => f.write_str(why),
            Unanswered::Failed(error) => write!(f, "the resident could not be asked: {error}"),
        }
    }
}

impl std::error::Error for Unanswered {}

impl Client {
    /// Asks `ask`, which changes nothing, and gives the lines of its answer up
    /// to the first that `ends` it. A line `refused` in weir's form is
    /// [`Unanswered::Refused`]. Where the resident ends in the middle, it is
    /// asked once more, and the lines are those of the second answer alone. A
    /// commit is no read, so it is not asked: [`Client::commit`] takes it.
    pub fn read(
        &self,
        ask: &Value,
        ends: impl Fn(&Value) -> bool,
    ) -> Result<Vec<Value>, Unanswered> {
        if ask.get("op").and_then(Value::as_str) == Some("commit") {
            let why = "a commit is no read, which can be asked twice";
            return Err(Unanswered::Unread(why.to_string()));
        }
        let ask = |talk: &mut Talk| talk.lines(ask, &ends);
        self.twice(ask, ask)
    }

    /// Asks `ask`, which can change something, one time, and gives the lines of
    /// its answer as [`Client::read`] does. On [`Unanswered::Ended`],
    /// [`Unanswered::Late`] and [`Unanswered::Unknown`] the change can have
    /// been made.
    pub fn once(
        &self,
        ask: &Value,
        ends: impl Fn(&Value) -> bool,
    ) -> Result<Vec<Value>, Unanswered> {
        self.reach()?.lines(ask, &ends)
    }

    /// The events of `store` after the number `after`, and where its log ends.
    /// Where the resident ends in the middle, it is asked once more.
    pub fn after(&self, store: &str, after: u64) -> Result<(Vec<Event>, At), Unanswered> {
        let ask = |talk: &mut Talk| talk.events(store, after, |_| true);
        self.twice(ask, ask)
    }

    /// Commits the events of `commit` as one, and gives their numbers. Where
    /// the resident ends in the middle, the events are looked for in the store
    /// by their ids, and sent again only where it holds none of them.
    ///
    /// Is [`Unanswered::Unknown`] wherever the store may hold the events or
    /// take them still. On any other failure it holds none of them.
    pub fn commit(&self, commit: &Commit) -> Result<Vec<u64>, Unanswered> {
        let ids = commit.ids()?;
        let open = Cell::new(false);
        self.twice(
            |talk| talk.send_commit(commit, commit.last, &open),
            |talk| talk.commit_unless_taken(commit, &ids, &open),
        )
        .map_err(|why| match why {
            why @ Unanswered::Unknown(_) => why,
            why if open.get() => Unanswered::Unknown(Box::new(why)),
            why => why,
        })
    }

    /// The numbers of the events of `commit` where the store holds them, or
    /// none where it holds none of them. Where the resident ends in the
    /// middle, it is asked once more.
    pub fn taken(&self, commit: &Commit) -> Result<Option<Vec<u64>>, Unanswered> {
        let ids = commit.ids()?;
        let ask = |talk: &mut Talk| Ok(talk.look(commit, &ids)?.0);
        self.twice(ask, ask)
    }

    /// The answer to `first`, or that of the next resident to `then` where this
    /// one ended in the middle or serves the store no more.
    fn twice<T>(
        &self,
        first: impl FnOnce(&mut Talk) -> Result<T, Unanswered>,
        then: impl Fn(&mut Talk) -> Result<T, Unanswered>,
    ) -> Result<T, Unanswered> {
        let mut talk = match self.reach() {
            Err(Unanswered::Ended) => return self.next(None, false, then),
            reached => reached?,
        };
        let answered = first(&mut talk);
        // An ending resident waits for its connections to go.
        let Talk { lines, said } = talk;
        drop(lines);
        match answered {
            Err(Unanswered::Ended) => self.next(Some(&said), false, then),
            Err(Unanswered::Refused(why)) if why.code == Code::Unserved => {
                self.next(Some(&said), true, then)
            }
            answered => answered,
        }
    }

    /// The answer of the next resident to `ask`, once one answers and serves
    /// the store that `ask` names. `ended` is what the last one said of itself.
    /// An answer that is cut short is asked `again` one time.
    fn next<T>(
        &self,
        ended: Option<&Said>,
        mut again: bool,
        ask: impl Fn(&mut Talk) -> Result<T, Unanswered>,
    ) -> Result<T, Unanswered> {
        let until = Instant::now() + self.next;
        loop {
            // A connection that ends before its hello is answered is one that
            // the resident that ends left waiting, and nothing was asked on it.
            let (waits, answered) = match self.reach() {
                Err(Unanswered::Absent(_) | Unanswered::Ended) => (true, Err(Unanswered::Ended)),
                Err(why) => (false, Err(why)),
                Ok(mut talk) => match talk.said.follows(ended).and_then(|()| ask(&mut talk)) {
                    // It opens its stores still, or has shut them as it ends.
                    Err(Unanswered::Refused(why)) => {
                        (why.code == Code::Unserved, Err(Unanswered::Refused(why)))
                    }
                    Err(Unanswered::Ended) => (std::mem::take(&mut again), Err(Unanswered::Ended)),
                    answered => (false, answered),
                },
            };
            if !waits || Instant::now() >= until {
                return answered;
            }
            std::thread::sleep(LOOK);
        }
    }

    /// A connection to the resident, whose hello is answered.
    fn reach(&self) -> Result<Talk, Unanswered> {
        let stream = UnixStream::connect(&self.path).map_err(|error| match error.kind() {
            io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused => Unanswered::Absent(error),
            _ => Unanswered::Failed(error),
        })?;
        // No time at all is no limit to the operating system.
        let within = Some(self.within.max(Duration::from_millis(1)));
        stream
            .set_read_timeout(within)
            .and_then(|()| stream.set_write_timeout(within))
            .map_err(|error| match error.kind() {
                // macOS says so of a connection whose other end has closed.
                io::ErrorKind::InvalidInput => Unanswered::Ended,
                _ => Unanswered::Failed(error),
            })?;
        let mut talk = Talk {
            lines: BufReader::new(stream),
            said: Said::default(),
        };
        talk.say(&self.hello)?;
        talk.said = Said::of(&talk.hear()?);
        Ok(talk)
    }
}

impl Commit<'_> {
    /// The id of each event, in their order.
    fn ids(&self) -> Result<Vec<String>, Unanswered> {
        let mut ids: Vec<String> = Vec::with_capacity(self.events.len());
        for event in self.events {
            let id = (self.id)(&event.name, &event.args).filter(|id| !id.is_empty());
            let at = ids.len() + 1;
            let id = id.ok_or_else(|| {
                Unanswered::Unread(format!("the event {at} of the commit holds no id"))
            })?;
            if ids.contains(&id) {
                return Err(Unanswered::Unread(format!(
                    "the event {at} of the commit holds the id of one before it"
                )));
            }
            ids.push(id);
        }
        Ok(ids)
    }
}

/// What a resident's hello says of it. The form of a tool's own hello is the
/// tool's, so each part that is not in weir's form is none.
#[derive(Default)]
struct Said {
    version: Option<Version>,
    /// The versions of the tool's own protocol and of weir's three asks.
    speaks: [Option<u64>; 2],
}

impl Said {
    /// What the hello `line` says.
    fn of(line: &Value) -> Said {
        let hello = line.get("hello");
        let field = |name: &str| hello.and_then(|hello| hello.get(name));
        Said {
            version: field("version")
                .and_then(Value::as_str)
                .and_then(Version::parse),
            speaks: ["protocol", "stores"].map(|name| field(name).and_then(Value::as_u64)),
        }
    }

    /// Whether this resident can be asked what the one that `ended` was, where
    /// that one said something of itself.
    fn follows(&self, ended: Option<&Said>) -> Result<(), Unanswered> {
        let Some(ended) = ended else {
            return Ok(());
        };
        let named = |said: &Said| match &said.version {
            Some(version) => version.to_string(),
            None => "of no version".to_string(),
        };
        if older(self.version.as_ref(), ended.version.as_ref()) {
            return Err(Unanswered::Older {
                ended: named(ended),
                next: named(self),
            });
        }
        if self.speaks != ended.speaks {
            return Err(Unanswered::Changed {
                ended: named(ended),
                next: named(self),
            });
        }
        Ok(())
    }
}

/// A connection to the resident, and what the resident said of itself.
struct Talk {
    lines: BufReader<UnixStream>,
    said: Said,
}

impl Talk {
    /// Sends `line` as one line.
    fn say(&mut self, line: &impl Serialize) -> Result<(), Unanswered> {
        let mut line = serde_json::to_vec(line)
            .map_err(|_| Unanswered::Unread("the ask is not JSON".to_string()))?;
        line.push(b'\n');
        self.lines.get_mut().write_all(&line).map_err(cut)
    }

    /// The next line of the answer, unless it refuses the ask.
    fn hear(&mut self) -> Result<Value, Unanswered> {
        let mut line = Vec::new();
        self.lines.read_until(b'\n', &mut line).map_err(cut)?;
        if !line.ends_with(b"\n") {
            return Err(Unanswered::Ended);
        }
        let line: Value = serde_json::from_slice(&line)
            .map_err(|_| Unanswered::Unread("a line of the answer is not JSON".to_string()))?;
        match line.get("refused").map(Refusal::deserialize) {
            // The one refusal of an ask that may still be done.
            Some(Ok(refusal)) if refusal.code == Code::Unheld => {
                Err(Unanswered::Unknown(Box::new(Unanswered::Refused(refusal))))
            }
            Some(Ok(refusal)) => Err(Unanswered::Refused(refusal)),
            _ => Ok(line),
        }
    }

    /// The next line of an answer to one of weir's asks.
    fn line(&mut self) -> Result<Line, Unanswered> {
        Line::deserialize(self.hear()?).map_err(|_| strange())
    }

    /// The lines of the answer to `ask`, up to the first that `ends` it.
    fn lines(
        &mut self,
        ask: &Value,
        ends: &impl Fn(&Value) -> bool,
    ) -> Result<Vec<Value>, Unanswered> {
        self.say(ask)?;
        let mut lines = Vec::new();
        loop {
            let line = self.hear()?;
            let ended = ends(&line);
            lines.push(line);
            if ended {
                return Ok(lines);
            }
        }
    }

    /// The events of `store` after the number `after` that `keeps` says to
    /// keep, and where the log ends.
    fn events(
        &mut self,
        store: &str,
        after: u64,
        keeps: impl Fn(&Event) -> bool,
    ) -> Result<(Vec<Event>, At), Unanswered> {
        let store = store.to_string();
        self.say(&Ask::After { store, after })?;
        let mut events: Vec<Event> = Vec::new();
        loop {
            match self.line()? {
                Line::Event(event) if keeps(&event) => events.push(event),
                Line::Event(_) => {}
                // Each event after the number follows again as it now is.
                Line::Renumbered(number) => events.retain(|event| event.number <= number),
                Line::At(at) => return Ok((events, at)),
                _ => return Err(strange()),
            }
        }
    }

    /// Commits the events of `commit` onto the event `last`, where one is
    /// named, and gives their numbers.
    fn commit(&mut self, commit: &Commit, last: Option<u64>) -> Result<Vec<u64>, Unanswered> {
        self.say(&Ask::Commit {
            store: commit.store.to_string(),
            events: commit.events.to_vec(),
            last,
        })?;
        match self.line()? {
            Line::Committed(numbers) => Ok(numbers),
            _ => Err(strange()),
        }
    }

    /// [`Talk::commit`], which leaves `open` set where the store may hold the
    /// events, or take them still, though the answer does not say so.
    fn send_commit(
        &mut self,
        commit: &Commit,
        last: Option<u64>,
        open: &Cell<bool>,
    ) -> Result<Vec<u64>, Unanswered> {
        open.set(true);
        let answered = self.commit(commit, last);
        open.set(match &answered {
            Ok(_) => false,
            // A store that shuts or stops as it is given the events is refused
            // so too, and can have written them.
            Err(Unanswered::Refused(why)) => {
                matches!(why.code, Code::Unheld | Code::Unserved | Code::Stopped)
            }
            Err(_) => true,
        });
        answered
    }

    /// The numbers of the events of `commit`, whose ids are `ids`, where the
    /// store holds them, and where its log ends. An event that holds one of the
    /// ids and is not the commit's is no answer, and no reason to commit.
    fn look(
        &mut self,
        commit: &Commit,
        ids: &[String],
    ) -> Result<(Option<Vec<u64>>, At), Unanswered> {
        let place = |event: &Event| {
            let id = (commit.id)(&event.name, &event.args)?;
            ids.iter().position(|own| *own == id)
        };
        let ours = |event: &Event| place(event).is_some();
        let (events, at) = self.events(commit.store, commit.since, ours)?;
        let mut held = vec![None; ids.len()];
        let mut other = None;
        for event in &events {
            let Some(place) = place(event) else {
                continue;
            };
            let own = &commit.events[place];
            if own.name == event.name && own.args == event.args {
                held[place] = Some(event.number);
            } else {
                other = Some(place + 1);
            }
        }
        let numbers: Vec<u64> = held.iter().flatten().copied().collect();
        if numbers.len() == ids.len() {
            return Ok((Some(numbers), at));
        }
        if let Some(place) = other {
            return Err(Unanswered::Unread(format!(
                "the store holds another event with the id of the event {place} of the commit"
            )));
        }
        if numbers.is_empty() {
            return Ok((None, at));
        }
        Err(Unanswered::Unread(
            "the store holds some of the commit's ids and not the others".to_string(),
        ))
    }

    /// The numbers of the events of `commit`, whose ids are `ids`: those that
    /// the store holds them at, or those that it writes them at now. Sets
    /// `open` as [`Talk::send_commit`] does.
    fn commit_unless_taken(
        &mut self,
        commit: &Commit,
        ids: &[String],
        open: &Cell<bool>,
    ) -> Result<Vec<u64>, Unanswered> {
        let mut sent = 0;
        loop {
            let (taken, at) = self.look(commit, ids)?;
            if let Some(numbers) = taken {
                return Ok(numbers);
            }
            let last = Some(commit.last.unwrap_or(at.last));
            match self.send_commit(commit, last, open) {
                Err(Unanswered::Refused(refusal)) if refusal.code == Code::Moved => {
                    // What came can be the commit's own events, written as the
                    // look ended, so the next look says.
                    sent += 1;
                    if sent > SENDS || (commit.last.is_some() && sent > 1) {
                        return Err(Unanswered::Refused(refusal));
                    }
                }
                answered => return answered,
            }
        }
    }
}

/// A line that answers another ask than the client's.
fn strange() -> Unanswered {
    Unanswered::Unread("a line of the answer is none of the ask's".to_string())
}

/// What the error `error` of a connection says of the resident.
fn cut(error: io::Error) -> Unanswered {
    match error.kind() {
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut => Unanswered::Late,
        io::ErrorKind::BrokenPipe
        | io::ErrorKind::ConnectionAborted
        | io::ErrorKind::ConnectionReset
        | io::ErrorKind::NotConnected
        | io::ErrorKind::UnexpectedEof => Unanswered::Ended,
        _ => Unanswered::Failed(error),
    }
}
