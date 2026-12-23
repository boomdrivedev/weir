//! The lines of a connection, each one JSON object: a caller's hello and
//! its three asks, and the lines that answer them
//! (each-resident-serves-its-stores-to-a-caller-on-the-host,
//! residents-speak-json-lines-over-a-unix-socket). Each type writes and
//! reads its line, so a tool's own command speaks to its resident through
//! them. [`STORES`] is their version: a change of a line takes the next.
//!
//! # What a caller keeps as its position
//!
//! A caller that follows a store and must lose no event and count none
//! twice keeps the *settled* number of an [`At`], once it has acted on the
//! events up to it, and asks from there the next time
//! (a-reader-keeps-its-own-position). The number of an event past it can
//! still change: an event of this host that waits to go to the store's
//! object gets a later number where another host's event took its own
//! first. While a caller is connected, [`Line::Renumbered`] tells it so.
//! While it is away nothing can, and a caller that kept the *last* number
//! would then miss the other host's event.
//!
//! # What a commit promises
//!
//! The events of one [`Ask::Commit`] are written on this host as one, and
//! where it names `last`, only where that is still the store's last event
//! as they are written. The numbers of [`Line::Committed`] are those that
//! this host wrote them at. A store that syncs sends them to its object
//! after that. Another host can have written the same numbers there first,
//! and the events then get later ones. LiveStore sends at most 50 events at
//! a time, so once a longer commit is numbered again, another host's event
//! can come between two parts of it. The settled number says up to where
//! none of that can happen any more.
//!
//! # What a refusal holds
//!
//! [`Refusal::code`] is for the program and [`Refusal::why`] for the
//! person. Neither holds any part of an argument's value, since a value may
//! hold a token (no-record-of-weirs-holds-a-secret). So an ask is read here
//! field by field, since serde's own errors quote the value that did not
//! read.

use std::fmt;

use serde::{Deserialize, Serialize, Serializer};
use serde_json::{json, Map, Value};

/// The version of the lines, which a resident's hello gives as `stores`.
pub const STORES: u32 = 1;

/// Why a line that a caller sent does not read: the field and what is
/// wrong with it, and never its value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unread {
    /// What does not read, in words.
    pub why: String,
}

impl fmt::Display for Unread {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.why)
    }
}

impl std::error::Error for Unread {}

/// An [`Unread`] of these words.
fn unread(why: impl Into<String>) -> Unread {
    Unread { why: why.into() }
}

/// A caller's first line, `{"hello": "<client>/<version>"}`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(try_from = "Value")]
pub struct CallerHello {
    /// The caller's name, with no `/`.
    pub client: String,
    /// The caller's version.
    pub version: String,
}

impl CallerHello {
    /// Reads a caller's first line.
    pub fn read(line: &Value) -> Result<CallerHello, Unread> {
        let form =
            || unread("the first line is not a hello, `{\"hello\": \"<client>/<version>\"}`");
        let fields = line.as_object().ok_or_else(form)?;
        let hello = fields
            .get("hello")
            .and_then(Value::as_str)
            .ok_or_else(form)?;
        if fields.len() > 1 {
            return Err(form());
        }
        match hello.split_once('/') {
            Some((client, version)) if !client.is_empty() && !version.is_empty() => {
                Ok(CallerHello {
                    client: client.to_string(),
                    version: version.to_string(),
                })
            }
            _ => Err(form()),
        }
    }
}

impl TryFrom<Value> for CallerHello {
    type Error = Unread;

    fn try_from(line: Value) -> Result<CallerHello, Unread> {
        CallerHello::read(&line)
    }
}

impl Serialize for CallerHello {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        json!({"hello": format!("{}/{}", self.client, self.version)}).serialize(serializer)
    }
}

/// An event that a caller commits.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NewEvent {
    /// The event's name, `v<N>.<Name>`.
    pub name: String,
    /// The event's arguments, an object.
    pub args: Value,
}

/// One of the three asks, marked by its `op`, so that they stand beside a
/// tool's own asks on one socket.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(try_from = "Value")]
pub enum Ask {
    /// `{"op": "after", "store": "<id>", "after": <number>}`: each event of
    /// the store after the number, and then an [`At`].
    After {
        /// The store's id.
        store: String,
        /// The number of the last event that the caller holds, or 0.
        after: u64,
    },
    /// `{"op": "subscribe", "store": "<id>", "after": <number>}`: what
    /// [`Ask::After`] answers, and then each event as it enters the store.
    Subscribe {
        /// The store's id.
        store: String,
        /// The number of the last event that the caller holds, or none to
        /// get only the events that come from now on.
        after: Option<u64>,
    },
    /// `{"op": "commit", "store": "<id>", "event": {…}, "last": <number>}`,
    /// or `events`, a list, in place of `event`: the events written as one.
    Commit {
        /// The store's id.
        store: String,
        /// The events, never none.
        events: Vec<NewEvent>,
        /// The number of the last event that the caller read, or none to
        /// write the events after whatever came.
        last: Option<u64>,
    },
}

/// The fields of one object of an ask, read by name.
struct Fields<'a> {
    fields: &'a Map<String, Value>,
    /// What the object is, as a refusal names it.
    what: String,
}

impl<'a> Fields<'a> {
    /// The fields of `value`, which is `what`, each one of `named`.
    fn of(value: &'a Value, what: String, named: &[&str]) -> Result<Fields<'a>, Unread> {
        let Some(fields) = value.as_object() else {
            return Err(unread(format!("{what} is not an object")));
        };
        match fields.keys().find(|field| !named.contains(&field.as_str())) {
            Some(field) => Err(unread(format!("{what} names no field `{field}`"))),
            None => Ok(Fields { fields, what }),
        }
    }

    /// A refusal of the field `name`, which `is` so.
    fn wrong(&self, name: &str, is: &str) -> Unread {
        unread(format!("the field `{name}` of {} is {is}", self.what))
    }

    /// The text in the field `name`.
    fn text(&self, name: &str) -> Result<String, Unread> {
        match self.fields.get(name) {
            None => Err(self.wrong(name, "missing")),
            Some(Value::String(text)) => Ok(text.clone()),
            Some(_) => Err(self.wrong(name, "not a text")),
        }
    }

    /// The number in the field `name`, or none where it is left out.
    fn number(&self, name: &str) -> Result<Option<u64>, Unread> {
        match self.fields.get(name) {
            None => Ok(None),
            Some(number) => match number.as_u64() {
                Some(number) => Ok(Some(number)),
                None => Err(self.wrong(name, "not a whole number from 0")),
            },
        }
    }
}

/// The event in `value`, which is `what` of an ask.
fn event_of(value: &Value, what: String) -> Result<NewEvent, Unread> {
    let fields = Fields::of(value, what, &["name", "args"])?;
    let name = fields.text("name")?;
    match fields.fields.get("args") {
        None => Err(fields.wrong("args", "missing")),
        Some(args @ Value::Object(_)) => Ok(NewEvent {
            name,
            args: args.clone(),
        }),
        Some(_) => Err(fields.wrong("args", "not an object")),
    }
}

impl Ask {
    /// Reads an ask field by field. A field that the ask does not name
    /// refuses it, since a misspelled `last` would otherwise write with no
    /// guard.
    pub fn read(line: &Value) -> Result<Ask, Unread> {
        let op = line.get("op").and_then(Value::as_str);
        let named: &[&str] = match op {
            Some("after" | "subscribe") => &["op", "store", "after"],
            Some("commit") => &["op", "store", "event", "events", "last"],
            _ => {
                return Err(unread(
                    "the field `op` of the ask is none of `after`, `subscribe` and `commit`",
                ))
            }
        };
        let op = op.unwrap_or_default();
        let fields = Fields::of(line, format!("the ask `{op}`"), named)?;
        let store = fields.text("store")?;
        match op {
            "after" => match fields.number("after")? {
                Some(after) => Ok(Ask::After { store, after }),
                None => Err(fields.wrong("after", "missing")),
            },
            "subscribe" => Ok(Ask::Subscribe {
                store,
                after: fields.number("after")?,
            }),
            _ => {
                let events = match (fields.fields.get("event"), fields.fields.get("events")) {
                    (Some(event), None) => vec![event_of(event, "the field `event`".to_string())?],
                    (None, Some(Value::Array(events))) if !events.is_empty() => events
                        .iter()
                        .enumerate()
                        .map(|(at, event)| event_of(event, format!("the event {}", at + 1)))
                        .collect::<Result<_, _>>()?,
                    (None, Some(_)) => {
                        return Err(fields.wrong("events", "not a list of one event or more"))
                    }
                    (None, None) => {
                        return Err(unread(
                            "the ask `commit` holds neither `event` nor `events`",
                        ))
                    }
                    (Some(_), Some(_)) => {
                        return Err(unread("the ask `commit` holds both `event` and `events`"))
                    }
                };
                Ok(Ask::Commit {
                    store,
                    events,
                    last: fields.number("last")?,
                })
            }
        }
    }
}

impl TryFrom<Value> for Ask {
    type Error = Unread;

    fn try_from(line: Value) -> Result<Ask, Unread> {
        Ask::read(&line)
    }
}

impl Serialize for Ask {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let (mut line, number) = match self {
            Ask::After { store, after } => (
                json!({"op": "after", "store": store}),
                Some(("after", *after)),
            ),
            Ask::Subscribe { store, after } => (
                json!({"op": "subscribe", "store": store}),
                after.map(|after| ("after", after)),
            ),
            Ask::Commit {
                store,
                events,
                last,
            } => (
                match events.as_slice() {
                    [event] => json!({"op": "commit", "store": store, "event": event}),
                    events => json!({"op": "commit", "store": store, "events": events}),
                },
                last.map(|last| ("last", last)),
            ),
        };
        if let Some((name, number)) = number {
            line[name] = number.into();
        }
        line.serialize(serializer)
    }
}

/// One line of an answer, an object with one key.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Line {
    /// The resident's answer to the caller's hello.
    Hello(Hello),
    /// An event of the store.
    Event(Event),
    /// The store's last number and its settled number, once the answer has
    /// given each event up to the last.
    At(At),
    /// Events that the answer gave, or that waited to go as the caller
    /// asked, got new numbers: what the caller holds up to this number
    /// still stands, and each event after it follows as the log now holds
    /// it.
    Renumbered(u64),
    /// The numbers of a commit's events, in their order.
    Committed(Vec<u64>),
    /// The ask did nothing, but for [`Code::Unheld`].
    Refused(Refusal),
}

/// The resident's hello.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hello {
    /// The tool's version.
    pub version: String,
    /// The tool's revision.
    pub revision: String,
    /// What built the tool.
    pub build: String,
    /// The version of the tool's own protocol.
    pub protocol: u32,
    /// The version of the three asks, [`STORES`].
    pub stores: u32,
    /// The resident's process id.
    pub pid: u32,
}

/// An event of a store's log.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    /// The event's number in the log.
    pub number: u64,
    /// The number of the event before it.
    pub parent: u64,
    /// The event's name, `v<N>.<Name>`.
    pub name: String,
    /// The event's arguments, as the log holds them.
    pub args: Value,
    /// The client that wrote it.
    pub client: String,
    /// The client's session that wrote it.
    pub session: String,
}

/// Where a store's log ends, and up to where its numbers are final.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct At {
    /// The number of the store's last event.
    pub last: u64,
    /// The settled number: that of the last event whose number can no
    /// longer change, which a caller keeps as its position.
    pub settled: u64,
}

/// Why an ask was refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Refusal {
    /// The reason, for the program.
    pub code: Code,
    /// The reason in words, for the person.
    pub why: String,
    /// The store's id, where the ask named one that reads.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub store: Option<String>,
    /// The place in the commit of the event that was refused, counted from
    /// 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<u64>,
    /// The name of the event that was refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub event: Option<String>,
    /// The number of the store's last event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last: Option<u64>,
}

impl Refusal {
    /// A refusal with `code` for `why`, which names nothing more.
    pub(crate) fn new(code: Code, why: String) -> Refusal {
        Refusal {
            code,
            why,
            store: None,
            at: None,
            event: None,
            last: None,
        }
    }
}

/// The code of a refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Code {
    /// The line is not in its form.
    Unread,
    /// The store is not served, or it is shut.
    Unserved,
    /// The store's log does not read.
    Unreadable,
    /// The number is past the store's last event, so no event of this store
    /// gave it.
    PastEnd,
    /// An event does not fit the store as the cloud speaks it.
    Unfit,
    /// The store's tables cannot take an event.
    Untaken,
    /// The store's last event is not the one that the commit names.
    Moved,
    /// The commit's turn did not come in time. None of it is ever written.
    Busy,
    /// The store's leader has the events and did not say in time that it
    /// holds them. They may still be written.
    Unheld,
    /// The store's leader has stopped.
    Stopped,
    /// The store's restored history was refused, so it takes no commit.
    Restore,
}
