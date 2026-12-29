//! Each member's role events, in the log's order, each held to what stands
//! for it. A grant says so in `givenBy`: the member's own membership, which
//! nobody signed and which gives only a member's first role event
//! (the-cloud-writes-a-first-role-only-where-the-ledger-holds-no-role-of-the-member),
//! or a member, whose key signed it. A removal's `by` signed it. Each entry
//! but a member's first names the digest of the one before it, and each
//! signature is in `timber-grant`, under a key that stands for its signer
//! before the entry.
//!
//! The fold answers no role, and says only who holds one, for the entries of a
//! drive's access. weir holds no definition of the roles, so it
//! judges no signer's own role: that the signer's role grants roles, the
//! ledger's object judged before it wrote the entry
//! (a-role-changes-only-by-a-signer-whose-role-in-the-ledger-grants-roles).

use std::collections::{BTreeMap, BTreeSet};

use crate::events::v1;
use crate::keys::{message, Entry, KeyFold};
use crate::read::Fault;

/// The namespace of the signature of every role event and every entry of a
/// drive's access, which the ledger's schema fixes.
pub(crate) const NAMESPACE: &str = "timber-grant";

/// The first line of the message of every role event and every entry of a
/// drive's access, which the ledger's schema fixes.
pub(crate) const VERSION: &str = "timber-grant/1";

/// A role event of the ledger, as its version's check read it.
#[derive(Debug, Clone)]
pub(crate) enum RoleEvent {
    /// A member's role given, their first or in place of the one they hold.
    Granted(v1::RoleGranted),
    /// A member's role ended.
    Removed(v1::RoleRemoved),
}

impl RoleEvent {
    /// The time of the event and the member, where it ends their role, which
    /// takes them off each team
    /// (a-teams-member-holds-a-role-in-the-ledger).
    pub(crate) fn ended(&self) -> Option<(String, String)> {
        match self {
            RoleEvent::Granted(_) => None,
            RoleEvent::Removed(removed) => Some((removed.at.clone(), removed.member.0.clone())),
        }
    }
}

/// The message of a grant of `role` to `member` in the domain `domain`,
/// signed by `signer`: `timber-grant/1`, `role-granted`, the domain, the
/// member, the role, the previous digest or an empty line, and the signer.
pub(crate) fn granted_message(
    domain: &str,
    member: &str,
    role: &str,
    previous: Option<&str>,
    signer: &str,
) -> Vec<u8> {
    message(&[
        VERSION,
        "role-granted",
        domain,
        member,
        role,
        previous.unwrap_or_default(),
        signer,
    ])
}

/// The message of a `v1.RoleRemoved` in the domain `domain`:
/// `timber-grant/1`, `role-removed`, the domain, the member, the role, the
/// previous digest and the signer.
pub(crate) fn removed_message(domain: &str, event: &v1::RoleRemoved) -> Vec<u8> {
    message(&[
        VERSION,
        "role-removed",
        domain,
        &event.member.0,
        &event.role.0,
        &event.previous.0,
        &event.by.0,
    ])
}

/// The role fold as the read walks the copy's events: the digest of each
/// member's last role event, and the members who hold a role.
#[derive(Debug, Default)]
pub(crate) struct RoleFold {
    last: BTreeMap<String, String>,
    holders: BTreeSet<String>,
}

impl RoleFold {
    /// Whether `member` holds a role after the events read so far: their last
    /// role event gives them one.
    pub(crate) fn holds(&self, member: &str) -> bool {
        self.holders.contains(member)
    }

    /// Reads the role event `event` at `entry`, whose signer's keys are of
    /// `keys`, or refuses it with the first check that it fails: its place
    /// among its member's role events, and then its signature
    /// (weir-gives-nothing-from-a-ledger-copy-whose-events-do-not-fold).
    pub(crate) fn event(
        &mut self,
        keys: &KeyFold,
        entry: &Entry<'_>,
        event: RoleEvent,
    ) -> Result<(), Fault> {
        let member = match event {
            RoleEvent::Granted(granted) => {
                let member = granted.member.0;
                match &granted.given_by {
                    v1::Giver::Membership { .. } => {
                        if let Some(last) = self.last.get(&member) {
                            return Err(Fault::FirstRole {
                                member,
                                last: last.clone(),
                            });
                        }
                    }
                    v1::Giver::Member {
                        member: signer,
                        previous,
                        signature,
                    } => {
                        self.follows(&member, previous.as_deref())?;
                        keys.signed_as(
                            NAMESPACE,
                            &signer.0,
                            &signature.0,
                            &granted_message(
                                entry.domain,
                                &member,
                                &granted.role.0,
                                previous.as_deref(),
                                &signer.0,
                            ),
                            entry.number,
                        )?;
                    }
                }
                self.holders.insert(member.clone());
                member
            }
            RoleEvent::Removed(removed) => {
                self.follows(&removed.member.0, Some(&removed.previous.0))?;
                keys.signed_as(
                    NAMESPACE,
                    &removed.by.0,
                    &removed.signature.0,
                    &removed_message(entry.domain, &removed),
                    entry.number,
                )?;
                self.holders.remove(&removed.member.0);
                removed.member.0
            }
        };
        self.last.insert(member, entry.digest.to_string());
        Ok(())
    }

    /// Holds `previous`, as a signed role event of `member` names it, to the
    /// digest of the member's last role event, and to none where they have
    /// none.
    fn follows(&self, member: &str, previous: Option<&str>) -> Result<(), Fault> {
        let last = self.last.get(member);
        if last.map(String::as_str) == previous {
            return Ok(());
        }
        Err(Fault::RoleChain {
            member: member.to_string(),
            named: previous.map(str::to_string),
            last: last.cloned(),
        })
    }
}
