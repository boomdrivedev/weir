//! The one read of an account's ledger copy, bounded by the last head that
//! the copy took (weir-reads-the-hosts-copy-of-the-ledger-for-every-tool,
//! a-host-takes-a-ledger-head-only-when-it-extends-the-last-it-took,
//! a-key-event-counts-only-with-its-domains-proof).
//!
//! [`Ledger::read`] takes these steps, each answer of a later step resting
//! on the earlier:
//!
//! 1. A copy with no backend answers that it has none, [`Unread::NoBackend`].
//! 2. It reads the copy's events under its last head taken through
//!    weir-resident, which holds them to the head's root again: a copy that
//!    has taken no head answers behind, [`Unread::NoHead`], and
//!    weir-resident's refusal is [`Unread::Head`].
//! 3. It walks the events in the log's order. An event whose name weir's
//!    pinned definition lacks ends the walk just before it, as a [`Stop`]
//!    (each-event-is-critical-unless-its-schema-marks-it-skippable). Any
//!    other event is read through its version's check and classed: a team
//!    event goes to the team fold, a key event to the key fold and a store's
//!    head to the heads. The first fault of any kind refuses the whole read,
//!    [`Unread::Entry`], so no team, no key and no head comes from a copy
//!    whose events do not fold
//!    (weir-gives-nothing-from-a-ledger-copy-whose-events-do-not-fold).
//! 4. It answers from the folds. Each answer about keys or heads names the
//!    head, as an [`Answer`]; a question asked at an entry past it answers
//!    [`Behind`], and one that needs an entry at or past a stop is marked
//!    stale (a-gate-check-fails-what-it-cannot-read).
//!
//! The read keeps nothing after its call, and opens or writes nothing
//! (no-crate-keeps-state-or-outlives-its-call).

use std::fmt;

use weir_attach::{CallLabels, HeadWords};
use weir_instance::Refused;
use weir_resident::ledger_head::HeadError;
use weir_resident::store::OpenStore;
use weir_resident::sync::Backend;
use weir_tree::leaf;

/// A head's size and root, as weir-resident gives them.
pub use weir_resident::ledger_head::HeadAt;

use crate::events::Event;
use crate::teams::{change_of, class_of, Classed, TeamFold, Teams};

/// The two words that the read takes from its tool, and weir names neither
/// of (weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller):
/// the words of the cloud's heads, which give the kept head's origin, and
/// the calls' first word, which a host's statement begins with.
#[derive(Debug, Clone)]
pub struct Words {
    head: HeadWords,
    calls: CallLabels,
}

impl Words {
    /// The words of the cloud's heads `head` and the call labels `calls`.
    pub fn new(head: HeadWords, calls: CallLabels) -> Words {
        Words { head, calls }
    }

    /// The words of the cloud's heads.
    pub fn head(&self) -> &HeadWords {
        &self.head
    }

    /// The call labels, whose first word begins a host's statement.
    pub fn calls(&self) -> &CallLabels {
        &self.calls
    }
}

/// Where the read stopped: the first entry under the head whose event
/// weir's pinned definition lacks. Every fold holds the entries before it
/// (each-event-is-critical-unless-its-schema-marks-it-skippable).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stop {
    /// The entry's number.
    pub number: u64,
    /// The entry's event, as the log names it.
    pub event: String,
}

impl fmt::Display for Stop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the read stopped before entry {}, `{}`, which weir's definition lacks",
            self.number, self.event
        )
    }
}

/// Why a copy was not read: no team, no key and no head comes from it
/// (weir-gives-nothing-from-a-ledger-copy-whose-events-do-not-fold).
#[derive(Debug)]
pub enum Unread {
    /// The copy has no backend, so it has taken no head and syncs no event
    /// that a head proves.
    NoBackend {
        /// The copy's store id.
        store: String,
    },
    /// The copy is behind: it has taken no head, so no entry of it is
    /// proved, however many events it holds.
    NoHead {
        /// The copy's store id.
        store: String,
    },
    /// weir-resident did not give the copy's events under its last head:
    /// its events do not give the head, its kept head does not read, or the
    /// copy is shut.
    Head(HeadError),
    /// The entry's event fails its version's check, fails a check of the
    /// keys, or comes out of order.
    Entry {
        /// The entry's number in the copy's log.
        number: i64,
        /// The entry's event, `v<N>.<Name>`.
        event: String,
        /// Why it does not fold.
        why: Fault,
    },
}

impl PartialEq for Unread {
    /// Two refusals are equal where each part is. weir-resident's refusal
    /// holds a call's error, which has no equality of its own, so two of
    /// them are compared by their every field, as their debug forms write
    /// them.
    fn eq(&self, other: &Unread) -> bool {
        match (self, other) {
            (Unread::NoBackend { store: a }, Unread::NoBackend { store: b })
            | (Unread::NoHead { store: a }, Unread::NoHead { store: b }) => a == b,
            (Unread::Head(a), Unread::Head(b)) => format!("{a:?}") == format!("{b:?}"),
            (
                Unread::Entry {
                    number: a,
                    event: e,
                    why: w,
                },
                Unread::Entry {
                    number: b,
                    event: f,
                    why: v,
                },
            ) => a == b && e == f && w == v,
            _ => false,
        }
    }
}

impl Eq for Unread {}

impl fmt::Display for Unread {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unread::NoBackend { store } => write!(
                f,
                "the ledger's copy `{store}` has no backend, so it has taken no head, and it answers no team, no key and no head"
            ),
            Unread::NoHead { store } => write!(
                f,
                "the ledger's copy `{store}` is behind: it has taken no head, so it answers no team, no key and no head"
            ),
            Unread::Head(error) => write!(
                f,
                "the ledger's copy answers no team, no key and no head: {error}"
            ),
            Unread::Entry { number, event, why } => write!(
                f,
                "the ledger's copy answers no team, no key and no head, as its entry `{number}`, `{event}`, does not fold: {why}"
            ),
        }
    }
}

impl std::error::Error for Unread {}

/// Why an event does not fold. Its text names ids, keys, digests, names
/// and times, and never a signature.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
    /// Its version's check refuses it, as the check refuses it.
    Refused(Refused),
    /// Its time passed its check and is still no RFC 3339 time.
    Time {
        /// The time, as the event holds it.
        at: String,
    },
    /// A make of a team that was made already.
    MadeAlready {
        /// The team.
        team: String,
    },
    /// An event of a team that no make made.
    NeverMade {
        /// The team.
        team: String,
    },
    /// An event of a team that was removed.
    Removed {
        /// The team.
        team: String,
    },
    /// A make or a rename to a name that another standing team holds.
    NameHeld {
        /// The name.
        name: String,
        /// The standing team that holds it.
        holder: String,
    },
    /// An addition of a member who is on the team.
    OnTeam {
        /// The member.
        member: String,
    },
    /// A removal of a member who is not on the team.
    NotOnTeam {
        /// The member.
        member: String,
    },
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Fault::Refused(refused) => write!(f, "its check refuses it: {refused}"),
            Fault::Time { at } => write!(f, "its time `{at}` is no RFC 3339 time"),
            Fault::MadeAlready { team } => write!(f, "its team `{team}` was made already"),
            Fault::NeverMade { team } => write!(f, "its team `{team}` was never made"),
            Fault::Removed { team } => write!(f, "its team `{team}` was removed"),
            Fault::NameHeld { name, holder } => write!(
                f,
                "its name `{name}` is the name of another team that stands, `{holder}`"
            ),
            Fault::OnTeam { member } => {
                write!(f, "its member `{member}` is on the team already")
            }
            Fault::NotOnTeam { member } => write!(f, "its member `{member}` is not on the team"),
        }
    }
}

/// What the read of a copy gives: the head it read up to, the stop where
/// there is one, the domain's digest, and the teams of the team events that
/// it counts. It is a value: it keeps nothing of the copy, and the copy
/// may move on after it (no-crate-keeps-state-or-outlives-its-call).
#[derive(Debug, Clone)]
pub struct Ledger {
    head: HeadAt,
    stop: Option<Stop>,
    domain: Option<String>,
    teams: Teams,
}

/// `sha256:` and the lowercase hex of `event`'s leaf in the ledger's tree,
/// through the tree's crate: the event's digest, which every copy computes
/// alike (a-capability-is-built-once-in-the-context-responsible-for-it).
pub(crate) fn digest_of(event: &weir_tree::Event) -> String {
    let hex: String = leaf(event).0.iter().map(|b| format!("{b:02x}")).collect();
    format!("sha256:{hex}")
}

impl Ledger {
    /// The one read of the ledger copy `copy`, from its first entry up to
    /// the last head that it took, with the tool's `words`, as the
    /// module's steps give it. It counts no entry past that head, whether
    /// the object took the later entry or it waits on the host.
    pub fn read(copy: &OpenStore, words: &Words) -> Result<Ledger, Unread> {
        let store = copy.id().to_string();
        if *copy.backend() == Backend::None {
            return Err(Unread::NoBackend { store });
        }
        let under = match copy.under_ledger_head(words.head()) {
            Ok(Some(under)) => under,
            Ok(None) => return Err(Unread::NoHead { store }),
            Err(error) => return Err(Unread::Head(error)),
        };
        let head = under.head.at();
        let domain = under.events.first().map(digest_of);
        let mut teams = TeamFold::default();
        let mut stop = None;
        for event in under.events {
            if class_of(&event.name).is_none() {
                stop = Some(Stop {
                    number: event.number,
                    event: event.name,
                });
                break;
            }
            let number = i64::try_from(event.number).unwrap_or(i64::MAX);
            let unread = |why: Fault| Unread::Entry {
                number,
                event: event.name.clone(),
                why,
            };
            let read = Event::read(&event.name, event.args.clone())
                .map_err(|refused| unread(Fault::Refused(refused)))?;
            match change_of(read) {
                Classed::Team(at, change) => teams.step(at, change).map_err(unread)?,
                Classed::Key(_) | Classed::Head(_) | Classed::Nothing => {}
            }
        }
        Ok(Ledger {
            head,
            stop,
            domain,
            teams: teams.teams(),
        })
    }

    /// The head that the read counted up to: its size and its root.
    pub fn head(&self) -> HeadAt {
        self.head
    }

    /// Where the read stopped, before an event that weir's definition
    /// lacks, or none where it read every entry under the head.
    pub fn stop(&self) -> Option<&Stop> {
        self.stop.as_ref()
    }

    /// The domain's digest, the digest of the copy's first entry, or none
    /// where the head holds no entry.
    pub fn domain(&self) -> Option<&str> {
        self.domain.as_deref()
    }

    /// The teams of the team events that the read counted: those under the
    /// head, and before the stop where there is one
    /// (weir-ledger-reads-each-teams-members-from-the-copys-log).
    pub fn teams(&self) -> &Teams {
        &self.teams
    }
}
