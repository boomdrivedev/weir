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
//!   any event came since, the store refuses and the client looks again.
//! - **A change of the tool's own** ([`Client::once`]) is asked one time. Where
//!   the resident ended in the middle of it, the tool looks for the change's
//!   event by its id.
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

use std::collections::HashMap;
use std::fmt;
use std::io::{self, BufRead as _, BufReader, Write as _};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde::{Deserialize as _, Serialize};
use serde_json::Value;

use crate::serve::wire::{Ask, At, CallerHello, Code, Event, Line, NewEvent, Refusal};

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
    /// The resident refused the ask.
    Refused(Refusal),
    /// It is not known whether the store holds the commit's events, for the
    /// reason given. [`Client::taken`] says it once a resident answers.
    Unknown(Box<Unanswered>),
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
    /// asked once more, and the lines are those of the second answer alone.
    pub fn read(
        &self,
        ask: &Value,
        ends: impl Fn(&Value) -> bool,
    ) -> Result<Vec<Value>, Unanswered> {
        self.twice(|talk| talk.lines(ask, &ends))
    }

    /// Asks `ask`, which can change something, one time, and gives the lines of
    /// its answer as [`Client::read`] does. On [`Unanswered::Ended`] and
    /// [`Unanswered::Late`] the change can have been made.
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
        self.twice(|talk| talk.events(store, after, |_| true))
    }

    /// Commits the events of `commit` as one, and gives their numbers. Where
    /// the resident ends in the middle, the events are looked for in the store
    /// by their ids, and sent again only where it holds none of them.
    pub fn commit(&self, commit: &Commit) -> Result<Vec<u64>, Unanswered> {
        let ids = commit.ids()?;
        match self
            .reach()
            .and_then(|mut talk| talk.commit(commit, commit.last))
        {
            Err(Unanswered::Ended) => {}
            Err(Unanswered::Late) => return Err(Unanswered::Unknown(Box::new(Unanswered::Late))),
            answered => return answered,
        }
        self.next(|talk| talk.commit_unless_taken(commit, &ids))
            .map_err(|why| Unanswered::Unknown(Box::new(why)))?
            .map_err(Unanswered::Refused)
    }

    /// The numbers of the events of `commit` where the store holds them, or
    /// none where it holds none of them. Where the resident ends in the
    /// middle, it is asked once more.
    pub fn taken(&self, commit: &Commit) -> Result<Option<Vec<u64>>, Unanswered> {
        let ids = commit.ids()?;
        self.twice(|talk| Ok(talk.look(commit, &ids)?.0))
    }

    /// The answer to the read `ask`, asked once more where the resident ended
    /// in the middle.
    fn twice<T>(&self, ask: impl Fn(&mut Talk) -> Result<T, Unanswered>) -> Result<T, Unanswered> {
        match self.reach().and_then(|mut talk| ask(&mut talk)) {
            Err(Unanswered::Ended) => self.next(ask),
            answered => answered,
        }
    }

    /// The answer of the next resident to `ask`, once one answers and serves
    /// the store that `ask` names.
    fn next<T>(&self, ask: impl Fn(&mut Talk) -> Result<T, Unanswered>) -> Result<T, Unanswered> {
        let until = Instant::now() + self.next;
        loop {
            // A connection that ends before its hello is answered is one that
            // the resident that ends left waiting, and nothing was asked on it.
            let (waits, answered) = match self.reach() {
                Err(Unanswered::Absent(_) | Unanswered::Ended) => (true, Err(Unanswered::Ended)),
                Err(why) => (false, Err(why)),
                Ok(mut talk) => match ask(&mut talk) {
                    // It opens its stores still.
                    Err(Unanswered::Refused(why)) => {
                        (why.code == Code::Unserved, Err(Unanswered::Refused(why)))
                    }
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
        let mut talk = Talk(BufReader::new(stream));
        talk.say(&self.hello)?;
        // The form of a tool's own hello is the tool's.
        talk.hear()?;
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

/// A connection to the resident.
struct Talk(BufReader<UnixStream>);

impl Talk {
    /// Sends `line` as one line.
    fn say(&mut self, line: &impl Serialize) -> Result<(), Unanswered> {
        let mut line = serde_json::to_vec(line)
            .map_err(|_| Unanswered::Unread("the ask is not JSON".to_string()))?;
        line.push(b'\n');
        self.0.get_mut().write_all(&line).map_err(cut)
    }

    /// The next line of the answer, unless it refuses the ask.
    fn hear(&mut self) -> Result<Value, Unanswered> {
        let mut line = Vec::new();
        self.0.read_until(b'\n', &mut line).map_err(cut)?;
        if !line.ends_with(b"\n") {
            return Err(Unanswered::Ended);
        }
        let line: Value = serde_json::from_slice(&line)
            .map_err(|_| Unanswered::Unread("a line of the answer is not JSON".to_string()))?;
        match line.get("refused").map(Refusal::deserialize) {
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

    /// The numbers of the events of `commit`, whose ids are `ids`, where the
    /// store holds them, and where its log ends.
    fn look(
        &mut self,
        commit: &Commit,
        ids: &[String],
    ) -> Result<(Option<Vec<u64>>, At), Unanswered> {
        let id = |event: &Event| (commit.id)(&event.name, &event.args);
        let ours = |event: &Event| id(event).is_some_and(|id| ids.contains(&id));
        let (events, at) = self.events(commit.store, commit.since, ours)?;
        let numbers: HashMap<_, _> = events
            .iter()
            .filter_map(|event| Some((id(event)?, event.number)))
            .collect();
        if numbers.is_empty() {
            return Ok((None, at));
        }
        let held: Option<Vec<u64>> = ids.iter().map(|id| numbers.get(id).copied()).collect();
        match held {
            Some(held) => Ok((Some(held), at)),
            None => Err(Unanswered::Unread(
                "the store holds some of the commit's ids and not the others".to_string(),
            )),
        }
    }

    /// The numbers of the events of `commit`, whose ids are `ids`: those that
    /// the store holds them at, or those that it writes them at now, or its
    /// refusal to write them.
    fn commit_unless_taken(
        &mut self,
        commit: &Commit,
        ids: &[String],
    ) -> Result<Result<Vec<u64>, Refusal>, Unanswered> {
        let mut sent = 0;
        loop {
            let (taken, at) = self.look(commit, ids)?;
            if let Some(numbers) = taken {
                return Ok(Ok(numbers));
            }
            match self.commit(commit, Some(commit.last.unwrap_or(at.last))) {
                Err(Unanswered::Refused(refusal)) if refusal.code == Code::Moved => {
                    // What came can be the commit's own events, written as the
                    // look ended, so the next look says.
                    sent += 1;
                    if sent > SENDS || (commit.last.is_some() && sent > 1) {
                        return Ok(Err(refusal));
                    }
                }
                Err(Unanswered::Refused(refusal)) => return Ok(Err(refusal)),
                answered => return answered.map(Ok),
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
