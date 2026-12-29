//! Each entry of a drive's access, held to what its signer signed: whom it
//! names, by the kind that `is` of `to` says, and the signature over it. An
//! entry for a member counts only where the ledger holds a role of them at
//! its place, and one for a guest only where it holds none, so an entry that
//! was signed for a member never counts as a guest's once their role is
//! removed
//! (a-drives-access-entry-is-signed-in-timber-grant-after-the-drives-last-access-event).
//! The kind is read from `is`, and never from the form of an id.
//!
//! An entry that fails is passed over with why, [`PassedOver`], and refuses
//! no read: a cloud can have written one into a log, and it says nothing of
//! the teams, the keys or the heads. The module answers nobody who can see a
//! drive. It holds no entry to its place in the drive's chain, to the drive's
//! start, to a team that stands or to the signer's own role.

use std::fmt::{self, Write as _};

use crate::events::v1;
use crate::keys::{message, Entry, KeyFold};
use crate::plain::Plain;
use crate::read::Fault;
use crate::roles::{RoleFold, NAMESPACE};

/// The first line of the message of each entry of a drive's access, which the
/// ledger's schema fixes. A message of version 1 named no kind.
const VERSION: &str = "timber-grant/2";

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
    /// It names as a member a person who holds no role in the ledger at its
    /// place, as after their role was removed.
    NoRole {
        /// The person.
        member: String,
    },
    /// It names as a guest a person who holds a role in the ledger at its
    /// place.
    HasRole {
        /// The person.
        member: String,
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
            AccessFault::Signature(fault) => write!(f, "{fault}"),
        }
    }
}

/// The two lines that name `to` in a message: its kind, and its id.
fn named(to: &v1::Grantee) -> [&str; 2] {
    match to {
        v1::Grantee::Member { member } => ["member", &member.0],
        v1::Grantee::Guest { member } => ["guest", &member.0],
        v1::Grantee::Team { team } => ["team", &team.0],
    }
}

/// The message of a `v1.DriveAccessGranted` in the domain `domain`:
/// `timber-grant/2`, `drive-access-granted`, the domain, the drive, the kind
/// of whom it names, their id, the role, the previous digest or an empty
/// line, and the signer.
pub(crate) fn granted_message(domain: &str, event: &v1::DriveAccessGranted) -> Vec<u8> {
    let [is, id] = named(&event.to);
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
/// `timber-grant/2`, `drive-access-removed`, the domain, the drive, the kind
/// of whom it names, their id, the previous digest and the signer.
pub(crate) fn removed_message(domain: &str, event: &v1::DriveAccessRemoved) -> Vec<u8> {
    let [is, id] = named(&event.to);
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

impl AccessEvent {
    /// Holds the event at `entry` to the roles of `roles` and the keys of
    /// `keys` before it: whom it names, and then its signature.
    pub(crate) fn check(
        &self,
        roles: &RoleFold,
        keys: &KeyFold,
        entry: &Entry<'_>,
    ) -> Result<(), AccessFault> {
        let (to, by, signature, message) = match self {
            AccessEvent::Granted(granted) => (
                &granted.to,
                &granted.by,
                &granted.signature,
                granted_message(entry.domain, granted),
            ),
            AccessEvent::Removed(removed) => (
                &removed.to,
                &removed.by,
                &removed.signature,
                removed_message(entry.domain, removed),
            ),
        };
        match to {
            v1::Grantee::Member { member } if !roles.holds(&member.0) => {
                return Err(AccessFault::NoRole {
                    member: member.0.clone(),
                });
            }
            v1::Grantee::Guest { member } if roles.holds(&member.0) => {
                return Err(AccessFault::HasRole {
                    member: member.0.clone(),
                });
            }
            _ => {}
        }
        keys.signed_as(NAMESPACE, &by.0, &signature.0, &message, entry.number)
            .map_err(AccessFault::Signature)
    }
}
