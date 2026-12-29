//! The one read of an account's ledger copy, bounded by the last head that
//! the copy took, and of a computer's own ledger, proved by its owner's
//! signatures (weir-reads-the-hosts-copy-of-the-ledger-for-every-tool,
//! a-host-takes-a-ledger-head-only-when-it-extends-the-last-it-took,
//! a-key-event-counts-only-with-its-domains-proof).
//!
//! [`Ledger::read`] takes these steps, each answer of a later step resting
//! on the earlier:
//!
//! 1. A copy with no backend answers that it has none, [`Unread::NoBackend`].
//!    A computer's own ledger, the store of [`LOCAL`](crate::LOCAL), has none
//!    either, and [`Ledger::read_local`] reads it, going on from here. Its
//!    owner's signatures prove its entries, and nothing in them shows that its
//!    end is there, so the caller says what it knows of the ledger, [`Known`].
//!    It is read from its first
//!    entry to its last with no head of a cloud, and any entry that no key
//!    that stood for the owner there signed refuses the read, naming its
//!    number, but for a store's head, which a machine's key signs and which
//!    counts for nothing where it is not so proved (a-key-event-counts-only-with-its-domains-proof,
//!    a-local-trust-domain-holds-one-person-its-owner).
//!    [`Ledger::read_entries`] takes such a ledger as the list of its entries
//!    in place of the store, and goes on from here by the same code
//!    (a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself).
//! 2. It reads the copy's events under its last head taken through
//!    weir-resident, which holds them to the head's root again: a copy that
//!    has taken no head answers behind, [`Unread::NoHead`], and
//!    weir-resident's refusal is [`Unread::Head`].
//! 3. It walks the events in the log's order. An event whose name weir's
//!    pinned definition lacks ends the walk just before it, as a [`Stop`]
//!    (each-event-is-critical-unless-its-schema-marks-it-skippable). Any
//!    other event is read without each property that its version lacks, the
//!    rest held to the version's check, and classed: a team
//!    event goes to the team fold, a key event to the key fold, a signed first
//!    key, a member's plain key and the account's setting of plain keys
//!    among them, a member's role to the role fold, and a store's head to the
//!    heads. An entry of a drive's access is held to the roles, the keys and
//!    the grants that stand before it, and one that fails is passed over with
//!    why
//!    (a-drives-access-entry-is-signed-in-timber-grant-after-the-drives-last-access-event).
//!    The first fault of any other kind refuses the whole read,
//!    [`Unread::Entry`], so no team, no key and no head comes from a copy
//!    whose events do not fold
//!    (weir-gives-nothing-from-a-ledger-copy-whose-events-do-not-fold).
//! 4. It answers from the folds. Each answer about keys, the setting of
//!    plain keys or heads names the head, as an [`Answer`]; a question asked at an entry past it answers
//!    [`Behind`], and one that needs an entry at or past a stop is marked
//!    stale (a-gate-check-fails-what-it-cannot-read).
//!
//! The read keeps nothing after its call, and opens or writes nothing
//! (no-crate-keeps-state-or-outlives-its-call).

use std::fmt::{self, Write as _};

use ssh_key::PublicKey;
use weir_attach::{CallLabels, HeadWords};
use weir_instance::Refused;
use weir_resident::check::HeldCheckers;
use weir_resident::ledger_head::HeadError;
use weir_resident::store::OpenStore;
use weir_resident::sync::Backend;
use weir_tree::{leaf, TreeHash};

/// A head's size and root, as weir-resident gives them.
pub use weir_resident::ledger_head::HeadAt;

use crate::access::{AccessFold, PassedOver};
use crate::events::{self, Event};
use crate::heads::{Act, Counted, StoreHead, Uncounted};
use crate::keys::{
    is_members_plain, Entry, Held, KeyFold, Part, PlainKeys, Principal, StandingKey,
};
use crate::local::{self, Known};
use crate::plain::Plain;
use crate::roles::RoleFold;
use crate::teams::{change_of, class_of, Change, Classed, TeamFold, Teams};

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
        let f = &mut Plain(f);
        write!(
            f,
            "the read stopped before entry {}, `{}`, which weir's definition lacks",
            self.number, self.event
        )
    }
}

/// The entry at which a question is asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum At {
    /// The entry `e`, from 1 to the head's size: the answer is of the
    /// entries before it.
    Entry(u64),
    /// The head: the answer is of every entry that the read counts.
    Head,
}

/// Which kind of trust domain's ledger was read, and so whose word its
/// answers go by, as a tool can say to a person.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrustDomain {
    /// An account's: the head that the account's cloud signed proves each
    /// entry.
    Account,
    /// A computer's own, with no cloud: the signatures of its one person, its
    /// owner, prove each entry. Nothing outside the computer signs its head,
    /// which is the size and the root of the entries that it holds.
    Local,
}

/// An answer of the read, which names the head that it was read up to, and
/// the stop where the answer needs an entry at or past it
/// (a-gate-check-fails-what-it-cannot-read).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer<T> {
    /// The answer, of the entries that it is asked of, and before the stop
    /// where there is one.
    pub value: T,
    /// Which kind of trust domain's ledger it was read from.
    pub trust: TrustDomain,
    /// The head that the read counted up to.
    pub head: HeadAt,
    /// The stop, where the answer needs an entry at or past it, so that it
    /// is given as of the entry before the stop.
    pub stale: Option<Stop>,
}

/// A question asked at an entry past the head that the read counted up
/// to: it names the entry asked and the head, and gives nothing
/// (a-gate-check-fails-what-it-cannot-read).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Behind {
    /// The entry asked.
    pub asked: u64,
    /// The head that the read counted up to.
    pub head: HeadAt,
}

impl fmt::Display for Behind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "entry {} is past the head that the read counted up to, at size {} with the root {}",
            self.asked, self.head.size, self.head.root
        )
    }
}

impl std::error::Error for Behind {}

/// Why a copy was not read: no team, no key and no head comes from it
/// (weir-gives-nothing-from-a-ledger-copy-whose-events-do-not-fold).
#[derive(Debug)]
pub enum Unread {
    /// The copy has no backend, so it has taken no head and syncs no event
    /// that a head proves. [`Ledger::read_local`] reads a computer's own
    /// ledger, which has none.
    NoBackend {
        /// The copy's store id.
        store: String,
    },
    /// The copy given to [`Ledger::read_local`] is no computer's own ledger:
    /// its store is not that of [`LOCAL`](crate::LOCAL), or it syncs with a
    /// cloud.
    NotLocal {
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
    /// The entries given are no computer's own ledger: there is none, or the
    /// first makes no local domain.
    NoDomain {
        /// The first entry's event, or none where no entry was given.
        first: Option<String>,
    },
    /// The first entry is another than the one that the caller pinned, so
    /// this is another ledger.
    AnotherDomain {
        /// The digest that the caller pinned.
        pinned: String,
        /// The digest of the first entry given, or none where no entry was.
        found: Option<String>,
    },
    /// The first entries, to the size that the caller last took, do not give
    /// the root that it took there: an entry was cut or changed since.
    NotFromLast {
        /// The size and the root that the caller last took.
        last: HeadAt,
        /// The number of the entries given.
        size: u64,
        /// Their root at the size of `last`, or none where they are fewer.
        root: Option<TreeHash>,
    },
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

impl Unread {
    /// The refusal of the entry `event`, for `why`.
    pub(crate) fn entry(event: &weir_tree::Event, why: Fault) -> Unread {
        Unread::Entry {
            number: i64::try_from(event.number).unwrap_or(i64::MAX),
            event: event.name.clone(),
            why,
        }
    }
}

impl PartialEq for Unread {
    /// Two refusals are equal where each part is. weir-resident's refusal
    /// holds a call's error, which has no equality of its own, so two of
    /// them are compared by their every field, as their debug forms write
    /// them.
    fn eq(&self, other: &Unread) -> bool {
        match (self, other) {
            (Unread::NoBackend { store: a }, Unread::NoBackend { store: b })
            | (Unread::NotLocal { store: a }, Unread::NotLocal { store: b })
            | (Unread::NoHead { store: a }, Unread::NoHead { store: b }) => a == b,
            (Unread::Head(a), Unread::Head(b)) => format!("{a:?}") == format!("{b:?}"),
            (Unread::NoDomain { first: a }, Unread::NoDomain { first: b }) => a == b,
            (
                Unread::AnotherDomain {
                    pinned: a,
                    found: f,
                },
                Unread::AnotherDomain {
                    pinned: b,
                    found: g,
                },
            ) => a == b && f == g,
            (
                Unread::NotFromLast {
                    last: a,
                    size: s,
                    root: r,
                },
                Unread::NotFromLast {
                    last: b,
                    size: t,
                    root: q,
                },
            ) => a == b && s == t && r == q,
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
        let f = &mut Plain(f);
        match self {
            Unread::NoBackend { store } => write!(
                f,
                "the ledger's copy `{store}` has no backend, so it has taken no head, and it answers no team, no key and no head"
            ),
            Unread::NotLocal { store } => write!(
                f,
                "the ledger's copy `{store}` is no computer's own ledger, so this read answers no team, no key and no head"
            ),
            Unread::NoHead { store } => write!(
                f,
                "the ledger's copy `{store}` is behind: it has taken no head, so it answers no team, no key and no head"
            ),
            Unread::Head(error) => write!(
                f,
                "the ledger's copy answers no team, no key and no head: {error}"
            ),
            Unread::NoDomain { first: None } => {
                write!(f, "no entry was given, so there is no ledger to read")
            }
            Unread::NoDomain { first: Some(first) } => write!(
                f,
                "the entries are no computer's own ledger, as the first, `{first}`, makes no local domain"
            ),
            Unread::AnotherDomain { pinned, found } => {
                write!(f, "the ledger is another than the one pinned: its first entry was `{pinned}`, and ")?;
                match found {
                    Some(found) => write!(f, "it is `{found}`"),
                    None => write!(f, "no entry was given"),
                }
            }
            Unread::NotFromLast { last, size, root } => {
                write!(
                    f,
                    "the ledger does not go on from its last read, at size {} with the root {}: ",
                    last.size, last.root
                )?;
                match root {
                    Some(root) => write!(
                        f,
                        "an entry up to {} was changed, as they give the root {root} there",
                        last.size
                    ),
                    None => write!(f, "its end was cut, as {size} entries were given"),
                }
            }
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
    /// A key event that does not follow its principal's chain: a first
    /// event of a principal that has key events, or one that names a
    /// previous digest other than its principal's last
    /// (each-principals-key-events-form-their-own-chain).
    Chain {
        /// Whose chain it is.
        principal: Principal,
        /// The previous digest that the event names, or none.
        named: Option<String>,
        /// The digest of the principal's last key event, or none where it
        /// has none.
        last: Option<String>,
    },
    /// A registration of a key that the ledger has held for a principal,
    /// standing or revoked
    /// (a-key-the-ledger-has-held-is-never-registered-in-it-again).
    HeldAlready {
        /// The key, as OpenSSH writes it, with no comment.
        key: String,
        /// The principal it was registered for.
        holder: Principal,
    },
    /// A revocation of a key that does not stand for its principal before
    /// the revocation's entry.
    NotHeld {
        /// The key, as OpenSSH writes it, with no comment.
        key: String,
        /// The principal it names.
        principal: Principal,
    },
    /// A registration of a member's plain key where the account's setting
    /// forbids plain keys
    /// (an-accounts-ledger-forbids-a-persons-plain-ssh-key-until-an-owner-allows-it).
    PlainForbidden {
        /// The key, as OpenSSH writes it, with no comment.
        key: String,
        /// The member it was registered for.
        member: String,
        /// The entry of the setting that forbids it, or none where no
        /// setting comes before the registration.
        entry: Option<u64>,
    },
    /// A setting of plain keys that does not follow the one before it: it
    /// names a previous digest other than the last setting's.
    Setting {
        /// The previous digest that the setting names, or none.
        named: Option<String>,
        /// The digest of the ledger's last setting, or none where it has
        /// none.
        last: Option<String>,
    },
    /// A machine event whose `size` does not come before its own entry, or
    /// whose `head` is not the digest of the entry `size`.
    MachineHead {
        /// The size it names.
        size: i64,
        /// The head it names.
        head: String,
    },
    /// A person's signature, in `timber-key` or `timber-grant`, that fails, that no key that stands for its
    /// signer before the entry made, or that needs a touch and was made by
    /// a plain key.
    Signature {
        /// Which of the event's signatures.
        part: Part,
        /// Its signer, as the event names them.
        signer: String,
        /// Why it fails.
        why: String,
    },
    /// A first key that the member's sign-in alone vouches for, written more
    /// than ten minutes after that sign-in
    /// (the-cloud-writes-a-first-key-only-at-a-sign-in).
    SignInOld {
        /// The time of the sign-in, as the event holds it.
        signed_in: String,
        /// The time of the entry, as the event holds it.
        at: String,
    },
    /// A role that a membership gives to a member who has a role event
    /// already, a removal among them
    /// (the-cloud-writes-a-first-role-only-where-the-ledger-holds-no-role-of-the-member).
    FirstRole {
        /// The member whose role it is.
        member: String,
        /// The digest of the member's last role event.
        last: String,
    },
    /// A signed role event that does not follow its member's last one: it
    /// names a previous digest other than that one's.
    RoleChain {
        /// The member whose role it is.
        member: String,
        /// The previous digest that the event names, or none.
        named: Option<String>,
        /// The digest of the member's last role event, or none where they
        /// have none.
        last: Option<String>,
    },
    /// A host's signed registration whose statement fails its check.
    Statement {
        /// Why it fails.
        why: String,
    },
    /// An entry of a local domain's ledger of a kind that no signature of
    /// its owner proves.
    Unproved,
    /// An entry of a local domain's ledger that comes after a gap: the entry
    /// `next` is nowhere in the ledger.
    Gap {
        /// The number of the first entry that is missing.
        next: u64,
    },
    /// An entry of a local domain's ledger whose number an entry before it has.
    Twice,
    /// An entry of a local domain's ledger that stands in the place of
    /// another.
    Order {
        /// The number of the entry that belongs there.
        next: u64,
    },
    /// An entry of a local domain's ledger that names as its parent another
    /// entry than the one before it.
    Parent {
        /// The parent that it names.
        parent: u64,
        /// The number of the entry before it, 0 for the first.
        last: u64,
    },
    /// A key whose OpenSSH line does not read.
    KeyLine {
        /// The line, as the event holds it.
        line: String,
        /// Why it does not read.
        why: String,
    },
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let f = &mut Plain(f);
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
            Fault::Chain {
                principal,
                named,
                last,
            } => match (named, last) {
                (None, Some(last)) => write!(
                    f,
                    "{principal} has key events already, the last `{last}`, and it names no previous"
                ),
                (Some(named), None) => write!(
                    f,
                    "{principal} has no key event, and it names the previous `{named}`"
                ),
                (Some(named), Some(last)) => write!(
                    f,
                    "it names the previous `{named}`, and the last key event of {principal} is `{last}`"
                ),
                (None, None) => write!(f, "it names no previous of {principal}"),
            },
            Fault::HeldAlready { key, holder } => {
                write!(f, "its key `{key}` is held already, by {holder}")
            }
            Fault::NotHeld { key, principal } => {
                write!(f, "its key `{key}` does not stand for {principal}")
            }
            Fault::PlainForbidden { key, member, entry } => {
                write!(
                    f,
                    "its key `{key}` is a plain key of the member `{member}`, and "
                )?;
                match entry {
                    Some(entry) => write!(f, "entry {entry} forbids plain keys"),
                    None => write!(f, "no entry allows plain keys"),
                }
            }
            Fault::Setting { named, last } => {
                match named {
                    Some(named) => write!(f, "it names the previous setting `{named}`, and ")?,
                    None => write!(f, "it names no previous setting, and ")?,
                }
                match last {
                    Some(last) => write!(f, "the ledger's last setting is `{last}`"),
                    None => write!(f, "the ledger holds no setting before it"),
                }
            }
            Fault::MachineHead { size, head } => write!(
                f,
                "its size {size} and its head `{head}` name no entry before it whose digest is that head"
            ),
            Fault::Signature { part, signer, why } => {
                write!(f, "its {part} by `{signer}` fails: {why}")
            }
            Fault::SignInOld { signed_in, at } => write!(
                f,
                "the sign-in at `{signed_in}` that vouches for it is more than ten minutes before it was written, at `{at}`"
            ),
            Fault::FirstRole { member, last } => write!(
                f,
                "a membership gives only a first role, and the member `{member}` has role events already, the last `{last}`"
            ),
            Fault::RoleChain {
                member,
                named,
                last,
            } => {
                match named {
                    Some(named) => write!(f, "it names the previous role event `{named}`, and ")?,
                    None => write!(f, "it names no previous role event, and ")?,
                }
                match last {
                    Some(last) => write!(f, "the last role event of the member `{member}` is `{last}`"),
                    None => write!(f, "the member `{member}` has no role event"),
                }
            }
            Fault::Statement { why } => write!(f, "its statement fails: {why}"),
            Fault::Unproved => write!(f, "no signature of the domain's owner proves it"),
            Fault::Gap { next } => write!(f, "it comes after a gap: entry {next} is missing"),
            Fault::Twice => write!(f, "an entry before it has the same number"),
            Fault::Order { next } => {
                write!(f, "it is out of order: entry {next} belongs in its place")
            }
            Fault::Parent { parent, last } => write!(
                f,
                "it names the parent {parent}, and the entry before it is {last}"
            ),
            Fault::KeyLine { line, why } => write!(f, "its key `{line}` does not read: {why}"),
        }
    }
}

/// What the read of a copy gives: the head it read up to, the stop where
/// there is one, the domain's digest, and the teams of the team events that
/// it counts. It is a value: it keeps nothing of the copy, and the copy
/// may move on after it (no-crate-keeps-state-or-outlives-its-call).
#[derive(Debug, Clone)]
pub struct Ledger {
    trust: TrustDomain,
    head: HeadAt,
    stop: Option<Stop>,
    domain: Option<String>,
    teams: Teams,
    keys: KeyFold,
    heads: Vec<StoreHead>,
    uncounted: Vec<Uncounted>,
    passed_over: Vec<PassedOver>,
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
    /// the object took the later entry or it waits on the host. It reads
    /// each event without each property that weir's pinned definition
    /// lacks, which neither refuses the copy nor marks an answer stale. The
    /// head's root and each entry's digest are of the event as the log
    /// holds it, with the property
    /// (a-reader-ignores-properties-its-pinned-set-lacks).
    ///
    /// It builds the checker of each event kind once, from weir's definition
    /// of the ledger whatever schema the tool opened the copy with, and keeps
    /// none after it
    /// (no-crate-keeps-state-or-outlives-its-call).
    ///
    /// It reads no computer's own ledger, whose end no head shows:
    /// [`Ledger::read_local`] does.
    pub fn read(copy: &OpenStore, words: &Words) -> Result<Ledger, Unread> {
        Ledger::read_by(copy, words, &HeldCheckers::new(events::checker))
    }

    /// The read of a computer's own ledger from its opened store `copy`, the
    /// store of [`LOCAL`](crate::LOCAL) with no backend, for the one process
    /// that holds it. The entries are judged as
    /// [`read_entries`](Ledger::read_entries) judges them, by what the caller
    /// says in `known`: a store whose last entries are gone, a key's
    /// revocation among them, reads as whole to a caller that knows nothing.
    pub fn read_local(copy: &OpenStore, known: &Known, words: &Words) -> Result<Ledger, Unread> {
        if copy.id() != local::store_id() || *copy.backend() != Backend::None {
            return Err(Unread::NotLocal {
                store: copy.id().to_string(),
            });
        }
        let entries = local::entries(copy).map_err(Unread::Head)?;
        Ledger::read_entries(entries, known, words)
    }

    /// The read of a computer's own ledger from `entries`, all of them from
    /// the first in the ledger's order, as the one holder of its store hands
    /// them over. They are judged by the same code as an opened store's: an
    /// owner's signature proves each, or it refuses the read, and a store's
    /// head that no machine's key proves is given as [`Uncounted`].
    ///
    /// Nothing outside the entries proves that they are whole, so the caller
    /// says in `known` what it knows of the ledger, and the read is refused
    /// where the entries do not go on from there. Of a read that it takes, the
    /// caller keeps [`Ledger::domain`] and [`Ledger::head`], and gives them as
    /// [`Known::Last`] at the next.
    ///
    /// It reaches no network, no file and no process. The holder's answer
    /// around the entries is its own form, which its caller reads
    /// (a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself).
    pub fn read_entries(
        entries: Vec<weir_tree::Event>,
        known: &Known,
        words: &Words,
    ) -> Result<Ledger, Unread> {
        let head = local::head_of(&entries, known)?;
        let checkers = HeldCheckers::new(events::checker);
        Ledger::judged(TrustDomain::Local, head, entries, words, &checkers)
    }

    /// [`Ledger::read`], by the checkers that `checkers` hold.
    pub(crate) fn read_by(
        copy: &OpenStore,
        words: &Words,
        checkers: &HeldCheckers,
    ) -> Result<Ledger, Unread> {
        let store = copy.id().to_string();
        if *copy.backend() == Backend::None {
            return Err(Unread::NoBackend { store });
        }
        match copy.under_ledger_head(words.head()) {
            Ok(Some(under)) => {
                let head = under.head.at();
                Ledger::judged(TrustDomain::Account, head, under.events, words, checkers)
            }
            Ok(None) => Err(Unread::NoHead { store }),
            Err(error) => Err(Unread::Head(error)),
        }
    }

    /// The walk of `events`, every entry under `head` in the ledger's order,
    /// of the kind of trust domain `trust`.
    fn judged(
        trust: TrustDomain,
        head: HeadAt,
        events: Vec<weir_tree::Event>,
        words: &Words,
        checkers: &HeldCheckers,
    ) -> Result<Ledger, Unread> {
        let domain = events.first().map(digest_of);
        let mut teams = TeamFold::default();
        let mut keys = match (trust, &domain) {
            (TrustDomain::Local, Some(domain)) => KeyFold::local(domain),
            _ => KeyFold::default(),
        };
        let mut roles = RoleFold::default();
        let mut accesses = AccessFold::default();
        let mut heads = Vec::new();
        let mut uncounted = Vec::new();
        let mut passed_over = Vec::new();
        let mut digests: Vec<String> = Vec::with_capacity(events.len());
        let mut stop = None;
        for event in events {
            if class_of(&event.name).is_none() {
                stop = Some(Stop {
                    number: event.number,
                    event: event.name,
                });
                break;
            }
            let unread = |why: Fault| Unread::entry(&event, why);
            let digest = digest_of(&event);
            let read = Event::read_by(&event.name, event.args.clone(), checkers)
                .map_err(|refused| unread(Fault::Refused(refused)))?;
            let entry = Entry {
                number: event.number,
                digest: &digest,
                before: &digests,
                domain: domain.as_deref().unwrap_or_default(),
                calls: words.calls(),
            };
            match change_of(read) {
                Classed::Domain(change) if trust == TrustDomain::Local => {
                    keys.domain_event(&entry, change).map_err(unread)?;
                }
                Classed::Key(key) if trust == TrustDomain::Account || key.is_machines() => {
                    keys.event(&entry, key).map_err(unread)?;
                }
                Classed::Head(written) => {
                    let head = StoreHead::of(event.number, written);
                    let proved = match trust {
                        TrustDomain::Account => Ok(()),
                        TrustDomain::Local => head.proved(words.head().domain(), keys.keys()),
                    };
                    match proved {
                        Ok(()) => heads.push(head),
                        Err(why) => uncounted.push(Uncounted { head, why }),
                    }
                }
                _ if trust == TrustDomain::Local => return Err(unread(Fault::Unproved)),
                Classed::Team(at, change) => teams.step(at, change).map_err(unread)?,
                Classed::Role(role) => {
                    let ended = role.ended();
                    roles.event(&keys, &entry, role).map_err(unread)?;
                    if let Some((at, member)) = ended {
                        accesses.role_ended(&member);
                        teams
                            .step(at, Change::RoleEnded { member })
                            .map_err(unread)?;
                    }
                }
                Classed::Access(access) => {
                    if let Err(why) = accesses.event(&roles, &keys, &entry, &access) {
                        passed_over.push(PassedOver {
                            entry: event.number,
                            event: event.name.clone(),
                            why,
                        });
                    }
                }
                Classed::Key(_) | Classed::Domain(_) | Classed::Nothing => {}
            }
            digests.push(digest);
        }
        Ok(Ledger {
            trust,
            head,
            stop,
            domain,
            teams: teams.teams(),
            keys,
            heads,
            uncounted,
            passed_over,
        })
    }

    /// Which kind of trust domain's ledger was read, an account's or a
    /// computer's own.
    pub fn trust(&self) -> TrustDomain {
        self.trust
    }

    /// The owner of a computer's own ledger, whose id is the domain's
    /// digest, or none for an account's ledger, which names no one person.
    pub fn owner(&self) -> Option<Principal> {
        self.keys
            .owner()
            .map(|owner| Principal::Member(owner.to_string()))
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

    /// The teams of the team events and the ends of roles that the read
    /// counted: those under the head, and before the stop where there is one
    /// (weir-ledger-reads-each-teams-members-from-the-copys-log).
    pub fn teams(&self) -> &Teams {
        &self.teams
    }

    /// The entry before which an answer at `at` is folded, and the stop
    /// that it carries as stale: the entries before `e` at `At::Entry(e)`,
    /// stale where `e` is past the stop, and every entry at the head,
    /// stale where the read stopped. An entry past the head is behind.
    fn before(&self, at: At) -> Result<(u64, Option<Stop>), Behind> {
        match at {
            At::Entry(asked) if asked > self.head.size => Err(Behind {
                asked,
                head: self.head,
            }),
            At::Entry(asked) => Ok((asked, self.stop.clone().filter(|stop| asked > stop.number))),
            At::Head => Ok((self.head.size.saturating_add(1), self.stop.clone())),
        }
    }

    /// `value`, answered as of the head, with the stop `stale`.
    fn answer<T>(&self, value: T, stale: Option<Stop>) -> Answer<T> {
        Answer {
            value,
            trust: self.trust,
            head: self.head,
            stale,
        }
    }

    /// The id of `principal`: the digest of its first key event that the
    /// read counted, or none where it has none.
    pub fn id(&self, principal: &Principal) -> Option<String> {
        self.keys.id(principal)
    }

    /// The keys that stand for `principal` at `at`: each registered for it
    /// before the entry and not revoked before it, with its registration's
    /// entry, a passkey's credential and whether the account's setting
    /// before the entry forbids it, in the order of their registrations, or
    /// behind where `at` is past the head.
    pub fn keys(&self, principal: &Principal, at: At) -> Result<Answer<Vec<StandingKey>>, Behind> {
        let (before, stale) = self.before(at)?;
        Ok(self.answer(self.keys.keys().standing(principal, before), stale))
    }

    /// The account's setting of persons' plain SSH keys at `at`: that of the
    /// last setting before the entry, or forbidden with no entry where none
    /// comes before it, or behind where `at` is past the head. It is read
    /// at an entry, and never by a time
    /// (an-accounts-ledger-forbids-a-persons-plain-ssh-key-until-an-owner-allows-it).
    pub fn plain_keys(&self, at: At) -> Result<Answer<PlainKeys>, Behind> {
        let (before, stale) = self.before(at)?;
        Ok(self.answer(self.keys.keys().plain_keys(before), stale))
    }

    /// Each store's head that the read counted, in the ledger's order, as
    /// the ledger holds it (each-store-writes-its-signed-head-into-the-ledger).
    /// Of a computer's own ledger, each is proved by the key of a machine that
    /// the ledger held at the head's entry.
    pub fn heads(&self) -> &[StoreHead] {
        &self.heads
    }

    /// Each store's head of a computer's own ledger that counts for nothing,
    /// in the ledger's order, with why. None of them holds an act. An
    /// account's ledger gives none.
    pub fn uncounted(&self) -> &[Uncounted] {
        &self.uncounted
    }

    /// Each entry of a drive's access, a grant or a removal, that counts for
    /// nothing, in the ledger's order, with why: a grant that names as a member a
    /// person who holds no role at its place, or as a guest one who holds a
    /// role, a removal that names no grant that stands there, by its kind and
    /// its id, or either whose signature fails. weir gives no answer yet about who can see a drive
    /// (a-drives-access-entry-is-signed-in-timber-grant-after-the-drives-last-access-event).
    pub fn passed_over(&self) -> &[PassedOver] {
        &self.passed_over
    }

    /// The first head that the read counted that holds `act`, or none: of its
    /// store and its drive, of its host for the drive `local`, of a size of at
    /// least its number, and of the store's own tree. The ledger holds no
    /// store's tree, so `own` answers the last: whether the store that holds
    /// the act, as it lies now, has the head's root at the head's size. It is
    /// asked of each head that reaches the act, in the ledger's order, until
    /// one is the store's own, and a store that cannot tell is its error,
    /// which this gives. A head found is exact, since no later entry comes
    /// before it; none found is stale where the read stopped.
    pub fn holding<E>(
        &self,
        act: &Act,
        mut own: impl FnMut(&StoreHead) -> Result<bool, E>,
    ) -> Result<Answer<Option<StoreHead>>, E> {
        let mut held = None;
        for head in self.heads.iter().filter(|head| head.reaches(act)) {
            if own(head)? {
                held = Some(head.clone());
                break;
            }
        }
        let stale = if held.is_some() {
            None
        } else {
            self.stop.clone()
        };
        Ok(self.answer(held, stale))
    }

    /// Whether `key` stood for `principal` for `act`
    /// (an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation,
    /// a-signers-standing-is-read-where-its-acts-head-entered-the-ledger).
    /// With E the entry of the first head that holds the act, it is for
    /// good at E where the key was registered for the principal before E,
    /// no revocation of it comes before E and the setting before E does not
    /// forbid it, revoked where a revocation does, forbidden where the key
    /// is a member's plain key and the setting before E forbids plain keys,
    /// and never held where no registration of it for the principal comes
    /// before E: a registration after E never counts the act, since its
    /// head entered the ledger before the key. With no head that holds the
    /// act, it is on the host only where the key stands for the principal
    /// at the head and the setting there does not forbid it, forbidden where
    /// it does, revoked where its revocation comes under the head, and never
    /// held otherwise, and never for good. `own` answers which heads are of
    /// the store's own tree, as for [`Ledger::holding`].
    pub fn counts<E>(
        &self,
        key: &PublicKey,
        principal: &Principal,
        act: &Act,
        own: impl FnMut(&StoreHead) -> Result<bool, E>,
    ) -> Result<Answer<Counted>, E> {
        let keys = self.keys.keys();
        let data = key.key_data();
        let holding = self.holding(act, own)?;
        let (before, stale) = match &holding.value {
            Some(head) => (head.entry, holding.stale),
            None => (self.head.size.saturating_add(1), self.stop.clone()),
        };
        let registered = keys
            .registered_for(data, principal)
            .filter(|registered| *registered < before);
        let counted = match (registered, keys.revoked_before(data, principal, before)) {
            (None, _) => Counted::NeverHeld,
            (Some(_), Some(revoked)) => Counted::Revoked { entry: revoked },
            (Some(_), None) => match (keys.plain_keys(before), holding.value) {
                (PlainKeys::Forbidden { entry }, _) if is_members_plain(principal, key) => {
                    Counted::Forbidden { entry }
                }
                (_, Some(head)) => Counted::ForGood { entry: head.entry },
                (_, None) => Counted::HostOnly,
            },
        };
        Ok(self.answer(counted, stale))
    }

    /// The holder of `key` at `at`: the one principal that the ledger
    /// registered it for before the entry, with its registration's entry,
    /// its revocation's where one comes before the entry and whether the
    /// account's setting before the entry forbids the key, found by the
    /// key asked and never by a key that a signature carries, or none, or
    /// behind where `at` is past the head.
    pub fn holder(&self, key: &PublicKey, at: At) -> Result<Answer<Option<Held>>, Behind> {
        let (before, stale) = self.before(at)?;
        Ok(self.answer(self.keys.keys().holder(key.key_data(), before), stale))
    }
}
