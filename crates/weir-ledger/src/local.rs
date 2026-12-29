//! A computer's own ledger, a local trust domain's, which has no cloud and
//! no signed head: its owner's signatures prove it
//! (a-key-event-counts-only-with-its-domains-proof,
//! a-local-trust-domain-holds-one-person-its-owner).
//!
//! Its first entry makes the domain and is signed by the key that it names,
//! the owner's first. The entry's digest is the domain's and the owner's id.
//! Each later entry is signed by a key that stands for the owner before it, in
//! the log's order: a further key of the owner's, a revocation of one, or a
//! machine's key registered or revoked. The owner's keys sign with a touch or
//! as plain keys, as the owner chose. No other entry is proved, so any other refuses the read
//! (weir-gives-nothing-from-a-ledger-copy-whose-events-do-not-fold), but for a
//! store's head. The key of the host's machine signs one, and a head that is
//! not so proved, one that names the cloud as its writer among them, counts for
//! nothing and refuses nothing, as `heads` gives
//! (each-store-writes-its-signed-head-into-the-ledger).
//!
//! The ledger comes in two ways, as an opened store and as the list of
//! entries that the store's one holder hands over, and one judgment takes
//! both (a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself).
//! With a list, the caller says what it knows of the ledger, [`Known`], which
//! shows another ledger, and an entry that was cut or changed since its last
//! read.

use livestore_schema::Event as _;
use weir_resident::ledger_head::{HeadAt, HeadError};
use weir_resident::store::{OpenStore, ReadError, LEDGER};
use weir_tree::{leaf, Event, RightEdge, TreeHash};

use crate::events::v1;
use crate::keys::{
    key_of, machine_head, message, Change, Entry, KeyFold, Part, Principal, Step, NAMESPACE,
    VERSION,
};
use crate::read::{digest_of, Fault, Unread};

/// What a computer's own ledger is opened with in place of an account's id,
/// through [`opening`](crate::opening), so that its store is `ledger_local`.
/// The one read reads that store alone without a cloud.
pub const LOCAL: &str = "local";

/// What a caller knows of a computer's own ledger before it reads its entries
/// again, which its own data folder keeps and no entry of it
/// (a-tool-asks-timber-for-a-hosts-own-ledger-and-checks-each-entry-itself).
/// There is no value that stands for one left out: a caller that knows nothing
/// says so.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Known {
    /// Nothing: the caller never took this ledger, and no policy pins it. The
    /// read then rests on the holder's word that the entries are this
    /// computer's and are whole.
    Nothing,
    /// The first entry's digest alone, as a policy pins it. Nothing shows
    /// then that the entries are whole.
    Domain(String),
    /// What the caller's last read gave.
    Last {
        /// The digest of the first entry, as
        /// [`Ledger::domain`](crate::Ledger::domain) gives it.
        domain: String,
        /// The size and the root, as [`Ledger::head`](crate::Ledger::head)
        /// gives them.
        head: HeadAt,
    },
}

impl Known {
    /// The digest that the first entry must have, where the caller knows it.
    fn domain(&self) -> Option<&String> {
        match self {
            Known::Nothing => None,
            Known::Domain(domain) | Known::Last { domain, .. } => Some(domain),
        }
    }

    /// The head that the entries must go on from, where the caller took one.
    fn head(&self) -> Option<HeadAt> {
        match self {
            Known::Nothing | Known::Domain(_) => None,
            Known::Last { head, .. } => Some(*head),
        }
    }
}

/// The entries of `copy`, which has no backend, where it is a computer's own
/// ledger, or none: its store is the ledger of [`LOCAL`], and its first entry
/// makes a local domain. An account's copy is never one, whatever entries it
/// holds.
pub(crate) fn entries(copy: &OpenStore) -> Result<Option<Vec<Event>>, HeadError> {
    if copy.id() != format!("{LEDGER}_{LOCAL}") {
        return Ok(None);
    }
    let events = copy.history().map_err(|error| match error {
        ReadError::Shut { store } => HeadError::Shut { store },
        ReadError::Log { store, why } => HeadError::Log { store, why },
    })?;
    Ok(makes_domain(&events).then_some(events))
}

/// Whether the first of `events` makes a local domain.
fn makes_domain(events: &[Event]) -> bool {
    events
        .first()
        .is_some_and(|first| first.name == v1::LocalDomainMade::NAME)
}

/// The size and the root of `events`, a computer's own ledger from its first
/// entry, once each is in its place, they go on from what the caller knew,
/// and the first makes a local domain. Each is judged after it, whichever way
/// the entries came.
pub(crate) fn head_of(events: &[Event], known: &Known) -> Result<HeadAt, Unread> {
    in_place(events)?;
    let found = events.first().map(digest_of);
    if let Some(pinned) = known
        .domain()
        .filter(|pinned| found.as_ref() != Some(*pinned))
    {
        return Err(Unread::AnotherDomain {
            pinned: pinned.clone(),
            found,
        });
    }
    let mut edge = RightEdge::default();
    let rooted = |edge: &RightEdge| -> Option<TreeHash> {
        known
            .head()
            .filter(|last| last.size == edge.size())
            .map(|_| edge.root())
    };
    let mut root = rooted(&edge);
    for event in events {
        edge.push(leaf(event));
        root = root.or_else(|| rooted(&edge));
    }
    if let Some(last) = known.head().filter(|last| root != Some(last.root)) {
        return Err(Unread::NotFromLast {
            last,
            size: edge.size(),
            root,
        });
    }
    if !makes_domain(events) {
        return Err(Unread::NoDomain {
            first: events.first().map(|first| first.name.clone()),
        });
    }
    Ok(HeadAt {
        size: edge.size(),
        root: edge.root(),
    })
}

/// Holds each of `events` to its place, the first numbered 1 and each later
/// one straight after the one before it, or refuses the first that is not.
fn in_place(events: &[Event]) -> Result<(), Unread> {
    for (last, (at, event)) in (0u64..).zip(events.iter().enumerate()) {
        let next = last + 1;
        let why = if event.number == next {
            if event.parent == last {
                continue;
            }
            Fault::Parent {
                parent: event.parent,
                last,
            }
        } else if (1..next).contains(&event.number) {
            Fault::Twice
        } else if event.number == 0 || events[at..].iter().any(|later| later.number == next) {
            Fault::Order { next }
        } else {
            Fault::Gap { next }
        };
        return Err(Unread::entry(event, why));
    }
    Ok(())
}

/// An event of a local domain, as its version's check read it. An account's
/// ledger takes none.
#[derive(Debug, Clone)]
pub(crate) enum DomainEvent {
    /// The domain's first entry.
    Made(v1::LocalDomainMade),
    /// A further key of the owner's.
    Registered(v1::LocalOwnerKeyRegistered),
    /// A key of the owner's revoked.
    Revoked(v1::LocalOwnerKeyRevoked),
}

/// The message of a domain's first entry: `timber-key/1`, `domain-made`, the
/// key and the entry's time.
pub(crate) fn made_message(made: &v1::LocalDomainMade) -> Vec<u8> {
    message(&[VERSION, "domain-made", &made.key.0, &made.at])
}

/// The message of a further owner key's `signature` in the domain `domain`:
/// `timber-key/1`, `owner-registered`, the domain, the key, the previous
/// digest, the size and the head.
pub(crate) fn owner_registered_message(
    domain: &str,
    event: &v1::LocalOwnerKeyRegistered,
) -> Vec<u8> {
    message(&[
        VERSION,
        "owner-registered",
        domain,
        &event.key.0,
        &event.previous.0,
        &event.size.0.to_string(),
        &event.head.0,
    ])
}

/// The message of an owner key's revocation in the domain `domain`:
/// `timber-key/1`, `owner-revoked`, and what a further key's holds.
pub(crate) fn owner_revoked_message(domain: &str, event: &v1::LocalOwnerKeyRevoked) -> Vec<u8> {
    message(&[
        VERSION,
        "owner-revoked",
        domain,
        &event.key.0,
        &event.previous.0,
        &event.size.0.to_string(),
        &event.head.0,
    ])
}

/// The message of a further owner key's `possession`: `timber-key/1`,
/// `holds`, the owner's id, which is the domain's digest, and the key.
pub(crate) fn owner_holds_message(domain: &str, key: &str) -> Vec<u8> {
    message(&[VERSION, "holds", domain, key])
}

impl KeyFold {
    /// Reads the event `event` of the local domain whose fold this is at
    /// `entry`, or refuses it with the first check that it fails: its chain,
    /// the head that its signer read, each signature, and then its step.
    pub(crate) fn domain_event(
        &mut self,
        entry: &Entry<'_>,
        event: DomainEvent,
    ) -> Result<(), Fault> {
        let owner = Principal::Member(entry.domain.to_string());
        let registered = |key| Step {
            entry: entry.number,
            principal: owner.clone(),
            key,
            change: Change::Registered { credential: None },
        };
        let fault = |part, refusal: weir_sign::Refusal| Fault::Signature {
            part,
            signer: entry.domain.to_string(),
            why: refusal.to_string(),
        };
        match event {
            DomainEvent::Made(made) => {
                self.chain(&owner, None, true, entry)?;
                let key = key_of(&made.key.0)?;
                weir_sign::verify(NAMESPACE, &key, &made_message(&made), &made.signature.0)
                    .map_err(|refusal| fault(Part::Signature, refusal))?;
                self.step(registered(key))
            }
            DomainEvent::Registered(further) => {
                self.chain(&owner, Some(&further.previous.0), false, entry)?;
                machine_head(entry, further.size.0, &further.head.0)?;
                let key = key_of(&further.key.0)?;
                self.signed_as(
                    NAMESPACE,
                    entry.domain,
                    &further.signature.0,
                    &owner_registered_message(entry.domain, &further),
                    entry.number,
                )?;
                let holds = owner_holds_message(entry.domain, &further.key.0);
                weir_sign::verify(NAMESPACE, &key, &holds, &further.possession.0)
                    .map_err(|refusal| fault(Part::Possession, refusal))?;
                self.step(registered(key))
            }
            DomainEvent::Revoked(revoked) => {
                self.chain(&owner, Some(&revoked.previous.0), false, entry)?;
                machine_head(entry, revoked.size.0, &revoked.head.0)?;
                let key = key_of(&revoked.key.0)?;
                self.signed_as(
                    NAMESPACE,
                    entry.domain,
                    &revoked.signature.0,
                    &owner_revoked_message(entry.domain, &revoked),
                    entry.number,
                )?;
                self.revoke(entry, owner, key)
            }
        }
    }
}
