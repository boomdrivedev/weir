//! Each entry of a drive's access, held to what its signer signed: whom it
//! names, by the kind that `is` of `to` says, and the signature over it. A
//! grant to a member counts only where the ledger holds a role of them at
//! its place, and one to a guest only where it holds none, so a grant that
//! was signed for a member never counts as a guest's once their role is
//! removed. A removal names its receiver as the standing grant does, by the
//! same kind and the same id, whatever role they hold by then, so that an
//! owner can end each grant that stands, and one that names no standing grant
//! ends nothing
//! (a-drives-access-entry-is-signed-in-timber-grant-after-the-drives-last-access-event).
//! The kind is read from `is`, and never from the form of an id.
//!
//! [`AccessFold`] holds which grants stand, for the removals alone. The end of
//! a member's role ends each grant to them, as it does in the cloud, and a
//! later role brings none back.
//!
//! An entry that fails is passed over with why, [`PassedOver`], and refuses
//! no read: a cloud can have written one into a log, and it says nothing of
//! the teams, the keys or the heads. The module answers nobody who can see a
//! drive. It holds no entry to its place in the drive's chain, to the drive's
//! start, to a team that stands or to the signer's own role.

use std::collections::BTreeMap;
use std::fmt::{self, Write as _};

use crate::events::v1;
use crate::keys::{message, Entry, KeyFold};
use crate::plain::Plain;
use crate::read::Fault;
use crate::roles::{RoleFold, NAMESPACE, VERSION};

/// An entry of a drive's access, as its version's check read it.
#[derive(Debug, Clone)]
pub(crate) enum AccessEvent {
    /// A role on a drive given, or the role of a standing grant changed.
    Granted(v1::DriveAccessGranted),
    /// A standing grant on a drive ended.
    Removed(v1::DriveAccessRemoved),
}

/// An entry of a drive's access that counts for nothing, and why. The rest of
/// the ledger is read all the same.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PassedOver {
    /// The entry's number in the ledger.
    pub entry: u64,
    /// The entry's event, `v<N>.<Name>`.
    pub event: String,
    /// Why it counts for nothing.
    pub why: AccessFault,
}

impl fmt::Display for PassedOver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            Plain(f),
            "entry {}, `{}`, counts for nothing: {}",
            self.entry,
            self.event,
            self.why
        )
    }
}

/// Why an entry of a drive's access counts for nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccessFault {
    /// A grant that names as a member a person who holds no role in the ledger
    /// at its place, as after their role was removed.
    NoRole {
        /// The person.
        member: String,
    },
    /// A grant that names as a guest a person who holds a role in the ledger at
    /// its place.
    HasRole {
        /// The person.
        member: String,
    },
    /// A removal that names no grant that stands on the drive at its place: no
    /// grant to the id stands, or the one that stands names them by another
    /// kind.
    NoGrant {
        /// The kind by which it names them: `member`, `guest` or `team`.
        is: &'static str,
        /// The person or the team, by their id.
        to: String,
    },
    /// Its signature fails, as the read says of any other entry's.
    Signature(Fault),
}

impl fmt::Display for AccessFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let f = &mut Plain(f);
        match self {
            AccessFault::NoRole { member } => {
                write!(f, "its member `{member}` holds no role in the ledger")
            }
            AccessFault::HasRole { member } => write!(
                f,
                "its guest `{member}` holds a role in the ledger, so they are no guest"
            ),
            AccessFault::NoGrant { is, to } => write!(
                f,
                "its drive grants nothing to the {is} `{to}`, so it ends nothing"
            ),
            AccessFault::Signature(fault) => write!(f, "{fault}"),
        }
    }
}

/// The two lines that name `to` in a message: its kind, and its id.
fn named(to: &v1::Grantee) -> (&'static str, &str) {
    match to {
        v1::Grantee::Member { member } => ("member", &member.0),
        v1::Grantee::Guest { member } => ("guest", &member.0),
        v1::Grantee::Team { team } => ("team", &team.0),
    }
}

/// The message of a `v1.DriveAccessGranted` in the domain `domain`:
/// `timber-grant/1`, `drive-access-granted`, the domain, the drive, the kind
/// of whom it names, their id, the role, the previous digest or an empty
/// line, and the signer.
pub(crate) fn granted_message(domain: &str, event: &v1::DriveAccessGranted) -> Vec<u8> {
    let (is, id) = named(&event.to);
    message(&[
        VERSION,
        "drive-access-granted",
        domain,
        &event.drive.0,
        is,
        id,
        &event.role.0,
        event.previous.as_ref().map_or("", |previous| &previous.0),
        &event.by.0,
    ])
}

/// The message of a `v1.DriveAccessRemoved` in the domain `domain`:
/// `timber-grant/1`, `drive-access-removed`, the domain, the drive, the kind
/// of whom it names, their id, the previous digest and the signer.
pub(crate) fn removed_message(domain: &str, event: &v1::DriveAccessRemoved) -> Vec<u8> {
    let (is, id) = named(&event.to);
    message(&[
        VERSION,
        "drive-access-removed",
        domain,
        &event.drive.0,
        is,
        id,
        &event.previous.0,
        &event.by.0,
    ])
}

/// The grants of the drives' access that stand as the read walks the copy's
/// events, by which each removal is held.
#[derive(Debug, Default)]
pub(crate) struct AccessFold {
    /// The kind by which each standing grant names its receiver, by its drive
    /// and the receiver's id: a drive has one grant to an id at most, and a
    /// later one takes its place, by whichever kind it names them.
    standing: BTreeMap<(String, String), &'static str>,
}

impl AccessFold {
    /// Reads the event `event` at `entry`, held to the roles of `roles` and the
    /// keys of `keys` before it, or passes it over with the first check that it
    /// fails, and nothing changes: whom it names, and then its signature.
    pub(crate) fn event(
        &mut self,
        roles: &RoleFold,
        keys: &KeyFold,
        entry: &Entry<'_>,
        event: &AccessEvent,
    ) -> Result<(), AccessFault> {
        let signed = |by: &v1::Member, signature: &v1::Sshsig, message: &[u8]| {
            keys.signed_as(NAMESPACE, &by.0, &signature.0, message, entry.number)
                .map_err(AccessFault::Signature)
        };
        match event {
            AccessEvent::Granted(granted) => {
                names_as_they_are(&granted.to, roles)?;
                let message = granted_message(entry.domain, granted);
                signed(&granted.by, &granted.signature, &message)?;
                let (is, id) = named(&granted.to);
                self.standing
                    .insert((granted.drive.0.clone(), id.to_string()), is);
            }
            AccessEvent::Removed(removed) => {
                let (is, id) = named(&removed.to);
                let grant = (removed.drive.0.clone(), id.to_string());
                if self.standing.get(&grant) != Some(&is) {
                    return Err(AccessFault::NoGrant { is, to: grant.1 });
                }
                let message = removed_message(entry.domain, removed);
                signed(&removed.by, &removed.signature, &message)?;
                self.standing.remove(&grant);
            }
        }
        Ok(())
    }

    /// Ends each grant to `member`, on every drive and by whichever kind it
    /// names them, where their role ends.
    pub(crate) fn role_ended(&mut self, member: &str) {
        self.standing.retain(|(_, to), _| to != member);
    }
}

/// Holds whom a grant names in `to` to the roles of `roles` before it: a
/// member holds one, and a guest none.
fn names_as_they_are(to: &v1::Grantee, roles: &RoleFold) -> Result<(), AccessFault> {
    match to {
        v1::Grantee::Member { member } if !roles.holds(&member.0) => Err(AccessFault::NoRole {
            member: member.0.clone(),
        }),
        v1::Grantee::Guest { member } if roles.holds(&member.0) => Err(AccessFault::HasRole {
            member: member.0.clone(),
        }),
        _ => Ok(()),
    }
}
