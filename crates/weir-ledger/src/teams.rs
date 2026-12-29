//! The teams of an account's ledger, read from the team events of the
//! copy's log in the log's order, and the teams that stand at a moment
//! (weir-ledger-reads-each-teams-members-from-the-copys-log). A team is
//! kept in the account's ledger, a file names it by the word after `@`,
//! and a record names a member by their id
//! (team, a-team-is-kept-in-the-accounts-ledger,
//! a-member-is-named-by-id-in-records-and-by-alias-to-people). A gate
//! counts an approval from a member on one of its teams when they sign, so
//! the teams are read as they stood at the approval's time, and a team
//! that holds no member is told apart from a name that no team holds
//! (a-gate-counts-an-approval-only-from-its-teams).
//!
//! The entry that ends a member's role takes them off each team that they are
//! on, with no team event, so each team's last event stays the one it was. A
//! later role puts them on no team, and a later addition to one does
//! (a-teams-member-holds-a-role-in-the-ledger).
//!
//! The one read, [`crate::Ledger::read`], gives the team events under the
//! copy's last head taken to the team fold, each read through its
//! version's check once, and the whole copy is refused where any event
//! does not fold, so that every later answer is a fold of events already
//! found in order
//! (weir-gives-nothing-from-a-ledger-copy-whose-events-do-not-fold). The
//! module also classes each event of the ledger's definition, and gives
//! each event's step by its class
//! (a-reader-names-each-event-by-its-stores-generated-definition).

use std::collections::{BTreeMap, BTreeSet};

use crate::access::AccessEvent;
use crate::events::{self, v1, Event};
use crate::keys::KeyEvent;
use crate::local::DomainEvent;
use crate::read::{Fault, Unread};
use crate::roles::RoleEvent;
use livestore_schema::Event as Defined;
use serde_json::Value;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_resident::check::HeldCheckers;

/// The account's teams, read from the team events of the copy's log and the
/// ends of its members' roles, and found in order, from which the teams that
/// stand at any moment are folded
/// (weir-ledger-reads-each-teams-members-from-the-copys-log).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Teams {
    /// Each team event and each end of a role, in the log's order, with its
    /// time.
    steps: Vec<Step>,
}

/// One team event or end of a role that the read found in order: its time
/// and what it changes.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Step {
    at: OffsetDateTime,
    change: Change,
}

/// What a team event or the end of a role changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Change {
    Made {
        team: String,
        name: String,
        description: String,
    },
    Renamed {
        team: String,
        name: String,
        description: String,
    },
    Added {
        team: String,
        member: String,
    },
    Taken {
        team: String,
        member: String,
    },
    Removed {
        team: String,
    },
    /// The member's role ended, and with it their place on each team
    /// (a-teams-member-holds-a-role-in-the-ledger).
    RoleEnded {
        member: String,
    },
}

/// The teams that stand at a moment, each with its members
/// (a-gate-counts-an-approval-only-from-its-teams).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Standing {
    /// Each standing team, by its id.
    teams: BTreeMap<String, Team>,
}

/// A team that stands: its id, its name, its description and its members,
/// each by their member id
/// (team, a-member-is-named-by-id-in-records-and-by-alias-to-people).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    /// The team's id, `team-` and a UUID, which its make's signer minted and
    /// which a rename keeps.
    pub id: String,
    /// The team's name, the word that a file writes after `@`, which no
    /// other standing team holds.
    pub name: String,
    /// What the team does, in one line, or empty.
    pub description: String,
    /// The team's members, each by their member id, `mbr-` and a UUID.
    pub members: BTreeSet<String>,
}

/// A team's members at a moment, asked by its name: its members, that the
/// team holds no member, or that no team that stands has the name
/// (a-gate-counts-an-approval-only-from-its-teams).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Members {
    /// The team's members, each by their member id; never empty.
    Members(BTreeSet<String>),
    /// The team stands and holds no member, so a gate that names it passes
    /// nothing.
    NoMember {
        /// The team's id.
        id: String,
        /// The team's name.
        name: String,
    },
    /// No team that stands has the name.
    NoTeam {
        /// The name asked.
        name: String,
    },
}

/// How the read classes an event of the ledger's definition
/// (a-reader-names-each-event-by-its-stores-generated-definition).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Class {
    /// A team event, which the team fold reads.
    Team,
    /// A key event, the setting of plain keys among them, which the key
    /// fold reads.
    Key,
    /// A local domain's own event, which the key fold of a local domain's
    /// ledger reads, and which carries nothing in an account's.
    Domain,
    /// A member's role given or ended, which the role fold reads, and whose
    /// end the team fold reads too.
    Role,
    /// An entry of a drive's access, which the read holds to the roles, the
    /// keys and the grants that stand before it.
    Access,
    /// A store's head, which the heads read.
    Head,
    /// An event that carries nothing for the teams, the keys, the roles, the
    /// drives' access or the heads.
    Nothing,
}

/// Each event of the ledger's definition, by its generated name and in the
/// order of the generated list of names, with its class. A renamed event
/// fails the build here, and a test holds the table to that list, so a new
/// event of the definition is classed before the reader builds and passes
/// (a-reader-names-each-event-by-its-stores-generated-definition).
pub(crate) const EVENTS: [(&str, Class); 25] = [
    (<v1::DriveAccessGranted as Defined>::NAME, Class::Access),
    (<v1::DriveAccessRemoved as Defined>::NAME, Class::Access),
    (<v1::DriveRetired as Defined>::NAME, Class::Nothing),
    (<v1::DriveRetirementAsked as Defined>::NAME, Class::Nothing),
    (<v1::DriveStarted as Defined>::NAME, Class::Nothing),
    (<v1::FirstKeyRegistered as Defined>::NAME, Class::Key),
    (<v1::HeadWritten as Defined>::NAME, Class::Head),
    (<v1::HostKeyRegistered as Defined>::NAME, Class::Key),
    (<v1::HostKeyRevoked as Defined>::NAME, Class::Key),
    (<v1::LocalDomainJoined as Defined>::NAME, Class::Nothing),
    (<v1::LocalDomainMade as Defined>::NAME, Class::Domain),
    (
        <v1::LocalOwnerKeyRegistered as Defined>::NAME,
        Class::Domain,
    ),
    (<v1::LocalOwnerKeyRevoked as Defined>::NAME, Class::Domain),
    (<v1::MachineKeyRegistered as Defined>::NAME, Class::Key),
    (<v1::MachineKeyRevoked as Defined>::NAME, Class::Key),
    (<v1::MemberKeyRegistered as Defined>::NAME, Class::Key),
    (<v1::MemberKeyRevoked as Defined>::NAME, Class::Key),
    (<v1::PlainKeyPolicyChanged as Defined>::NAME, Class::Key),
    (<v1::RoleGranted as Defined>::NAME, Class::Role),
    (<v1::RoleRemoved as Defined>::NAME, Class::Role),
    (<v1::TeamMade as Defined>::NAME, Class::Team),
    (<v1::TeamMemberAdded as Defined>::NAME, Class::Team),
    (<v1::TeamMemberRemoved as Defined>::NAME, Class::Team),
    (<v1::TeamRemoved as Defined>::NAME, Class::Team),
    (<v1::TeamRenamed as Defined>::NAME, Class::Team),
];

/// The class of the event named `name`, or none where weir's pinned
/// definition lacks it, which ends the read just before it
/// (a-reader-names-each-event-by-its-stores-generated-definition,
/// each-event-is-critical-unless-its-schema-marks-it-skippable).
pub(crate) fn class_of(name: &str) -> Option<Class> {
    EVENTS
        .iter()
        .find(|(named, _)| *named == name)
        .map(|(_, class)| *class)
}

/// The names of the events of `class`, each by its generated name, in the
/// order of [`EVENTS`]
/// (a-reader-names-each-event-by-its-stores-generated-definition).
#[cfg(test)]
pub(crate) fn of_class(class: Class) -> Vec<&'static str> {
    EVENTS
        .iter()
        .filter(|(_, of)| *of == class)
        .map(|(name, _)| *name)
        .collect()
}

/// The names of the team events, each by its generated name, in the order
/// of [`EVENTS`].
#[cfg(test)]
pub(crate) fn team_events() -> Vec<&'static str> {
    of_class(Class::Team)
}

/// What one event of the ledger is to the read, by its class: a team
/// event's time and change, a key event, a member's role, an entry of a
/// drive's access, a store's head, or nothing.
#[derive(Debug, Clone)]
pub(crate) enum Classed {
    /// A team event: its time, as the event holds it, and its change.
    Team(String, Change),
    /// A key event.
    Key(KeyEvent),
    /// A local domain's own event.
    Domain(DomainEvent),
    /// A member's role given or ended.
    Role(RoleEvent),
    /// An entry of a drive's access.
    Access(AccessEvent),
    /// A store's head.
    Head(v1::HeadWritten),
    /// An event that carries nothing for the teams, the keys, the roles, the
    /// drives' access or the heads.
    Nothing,
}

/// The team fold as the read walks the copy's events: the teams that
/// stand after each team event so far, each team id ever made, and each
/// step found in order
/// (weir-ledger-reads-each-teams-members-from-the-copys-log).
#[derive(Debug, Default)]
pub(crate) struct TeamFold {
    standing: Standing,
    made: BTreeSet<String>,
    steps: Vec<Step>,
}

impl TeamFold {
    /// Folds the event of time `at` and change `change`, or refuses it
    /// where its time is no RFC 3339 time or it comes out of its team's
    /// order (weir-gives-nothing-from-a-ledger-copy-whose-events-do-not-fold).
    pub(crate) fn step(&mut self, at: String, change: Change) -> Result<(), Fault> {
        let at =
            OffsetDateTime::parse(&at, &Rfc3339).map_err(|_| Fault::Time { at: at.clone() })?;
        self.standing.check(&self.made, &change)?;
        if let Change::Made { team, .. } = &change {
            self.made.insert(team.clone());
        }
        self.standing.apply(&change);
        self.steps.push(Step { at, change });
        Ok(())
    }

    /// The teams of the steps folded.
    pub(crate) fn teams(self) -> Teams {
        Teams { steps: self.steps }
    }
}

impl Teams {
    /// The teams of the team events `entries`, each `(number, name, args)`
    /// in the log's order: each read through the generated `Event::read_by`,
    /// by checkers that the fold builds once for each event kind and then
    /// lets go, without each property that its version lacks and with the
    /// rest held to the version's check, and folded in order. A
    /// `v1.RoleRemoved` takes its member off each team, so the caller gives
    /// those entries too
    /// (a-teams-member-holds-a-role-in-the-ledger). An entry of
    /// any other event is passed over, and no signature is checked. It
    /// computes no digest: the digests of [`Ledger::read`](crate::Ledger::read) are of the event as
    /// the log holds it. It refuses the whole copy with
    /// [`Unread::Entry`] at the first entry whose rest its check refuses or
    /// that comes out of its team's order: a make of a team made already,
    /// an event of a team never made or removed, a name that another
    /// standing team holds, an addition of a member on the team, or a
    /// removal of one not on it
    /// (a-reader-ignores-properties-its-pinned-set-lacks,
    /// weir-ledger-reads-each-teams-members-from-the-copys-log,
    /// a-ledger-copy-whose-team-events-do-not-fold-answers-no-team).
    pub fn fold<I>(entries: I) -> Result<Teams, Unread>
    where
        I: IntoIterator<Item = (i64, String, Value)>,
    {
        Teams::fold_by(entries, &HeldCheckers::new(events::checker))
    }

    /// [`Teams::fold`], by the checkers that `checkers` hold.
    pub(crate) fn fold_by<I>(entries: I, checkers: &HeldCheckers) -> Result<Teams, Unread>
    where
        I: IntoIterator<Item = (i64, String, Value)>,
    {
        let mut fold = TeamFold::default();
        for (number, name, args) in entries {
            let unread = |why: Fault| Unread::Entry {
                number,
                event: name.clone(),
                why,
            };
            let event = Event::read_by(&name, args, checkers)
                .map_err(|refused| unread(Fault::Refused(refused)))?;
            let (at, change) = match change_of(event) {
                Classed::Team(at, change) => (at, change),
                Classed::Role(role) => match role.ended() {
                    Some((at, member)) => (at, Change::RoleEnded { member }),
                    None => continue,
                },
                _ => continue,
            };
            fold.step(at, change).map_err(unread)?;
        }
        Ok(fold.teams())
    }

    /// The teams that stand at `moment`: the fold of the team events and the
    /// ends of roles up to the first whose time is after it, an event written
    /// at the moment counting. The fold stops at that first event, so a time out of the
    /// log's order moves the boundary and never makes a fold that the read
    /// did not check (weir-ledger-reads-each-teams-members-from-the-copys-log).
    pub fn at(&self, moment: OffsetDateTime) -> Standing {
        let mut standing = Standing::default();
        for step in self.steps.iter().take_while(|step| step.at <= moment) {
            standing.apply(&step.change);
        }
        standing
    }

    /// The teams that stand after every entry that the read counted.
    pub fn now(&self) -> Standing {
        let mut standing = Standing::default();
        for step in &self.steps {
            standing.apply(&step.change);
        }
        standing
    }
}

/// The step of `event` by its class: a team event's time and change, a
/// key event, a member's role, an entry of a drive's access, a store's head, or
/// nothing. It names each variant of the generated `Event` and no wildcard, so a renamed or a new event of the
/// definition fails the build until the reader classes it
/// (a-reader-names-each-event-by-its-stores-generated-definition).
pub(crate) fn change_of(event: Event) -> Classed {
    match event {
        Event::TeamMade(made) => Classed::Team(
            made.at,
            Change::Made {
                team: made.team.0,
                name: made.name.0,
                description: made.description.0,
            },
        ),
        Event::TeamRenamed(renamed) => Classed::Team(
            renamed.at,
            Change::Renamed {
                team: renamed.team.0,
                name: renamed.name.0,
                description: renamed.description.0,
            },
        ),
        Event::TeamMemberAdded(added) => Classed::Team(
            added.at,
            Change::Added {
                team: added.team.0,
                member: added.member.0,
            },
        ),
        Event::TeamMemberRemoved(taken) => Classed::Team(
            taken.at,
            Change::Taken {
                team: taken.team.0,
                member: taken.member.0,
            },
        ),
        Event::TeamRemoved(removed) => Classed::Team(
            removed.at,
            Change::Removed {
                team: removed.team.0,
            },
        ),
        Event::FirstKeyRegistered(first) => Classed::Key(KeyEvent::First(first)),
        Event::MemberKeyRegistered(registered) => {
            Classed::Key(KeyEvent::MemberRegistered(registered))
        }
        Event::MemberKeyRevoked(revoked) => Classed::Key(KeyEvent::MemberRevoked(revoked)),
        Event::PlainKeyPolicyChanged(changed) => Classed::Key(KeyEvent::PlainKeysSet(changed)),
        Event::HostKeyRegistered(registered) => Classed::Key(KeyEvent::HostRegistered(registered)),
        Event::HostKeyRevoked(revoked) => Classed::Key(KeyEvent::HostRevoked(revoked)),
        Event::MachineKeyRegistered(registered) => {
            Classed::Key(KeyEvent::MachineRegistered(registered))
        }
        Event::MachineKeyRevoked(revoked) => Classed::Key(KeyEvent::MachineRevoked(revoked)),
        Event::RoleGranted(granted) => Classed::Role(RoleEvent::Granted(granted)),
        Event::RoleRemoved(removed) => Classed::Role(RoleEvent::Removed(removed)),
        Event::HeadWritten(written) => Classed::Head(written),
        Event::LocalDomainMade(made) => Classed::Domain(DomainEvent::Made(made)),
        Event::LocalOwnerKeyRegistered(registered) => {
            Classed::Domain(DomainEvent::Registered(registered))
        }
        Event::LocalOwnerKeyRevoked(revoked) => Classed::Domain(DomainEvent::Revoked(revoked)),
        Event::DriveAccessGranted(granted) => Classed::Access(AccessEvent::Granted(granted)),
        Event::DriveAccessRemoved(removed) => Classed::Access(AccessEvent::Removed(removed)),
        Event::DriveStarted(_)
        | Event::DriveRetired(_)
        | Event::DriveRetirementAsked(_)
        | Event::LocalDomainJoined(_) => Classed::Nothing,
    }
}

impl Standing {
    /// Each team that stands, by its id's order.
    pub fn teams(&self) -> impl Iterator<Item = &Team> {
        self.teams.values()
    }

    /// The team that stands with the name `name`, the word that a file
    /// writes after `@`, or none (team).
    pub fn named(&self, name: &str) -> Option<&Team> {
        self.teams.values().find(|team| team.name == name)
    }

    /// The members of the team that stands with the name `name`: its
    /// member ids, that it holds no member, naming it, or that no team that
    /// stands has the name, naming the name
    /// (a-gate-counts-an-approval-only-from-its-teams).
    pub fn members(&self, name: &str) -> Members {
        match self.named(name) {
            Some(team) if team.members.is_empty() => Members::NoMember {
                id: team.id.clone(),
                name: team.name.clone(),
            },
            Some(team) => Members::Members(team.members.clone()),
            None => Members::NoTeam {
                name: name.to_string(),
            },
        }
    }

    /// Whether `change` comes in its team's order, given each team id that
    /// was ever made, `made`.
    fn check(&self, made: &BTreeSet<String>, change: &Change) -> Result<(), Fault> {
        let standing = |team: &str| -> Result<&Team, Fault> {
            if !made.contains(team) {
                return Err(Fault::NeverMade {
                    team: team.to_string(),
                });
            }
            self.teams.get(team).ok_or_else(|| Fault::Removed {
                team: team.to_string(),
            })
        };
        let free = |team: &str, name: &str| match self.named(name) {
            Some(holder) if holder.id != team => Err(Fault::NameHeld {
                name: name.to_string(),
                holder: holder.id.clone(),
            }),
            _ => Ok(()),
        };
        match change {
            Change::Made { team, name, .. } => {
                if made.contains(team) {
                    return Err(Fault::MadeAlready { team: team.clone() });
                }
                free(team, name)
            }
            Change::Renamed { team, name, .. } => {
                standing(team)?;
                free(team, name)
            }
            Change::Added { team, member } => {
                if standing(team)?.members.contains(member) {
                    return Err(Fault::OnTeam {
                        member: member.clone(),
                    });
                }
                Ok(())
            }
            Change::Taken { team, member } => {
                if !standing(team)?.members.contains(member) {
                    return Err(Fault::NotOnTeam {
                        member: member.clone(),
                    });
                }
                Ok(())
            }
            Change::Removed { team } => standing(team).map(|_| ()),
            Change::RoleEnded { .. } => Ok(()),
        }
    }

    /// Applies `change`, which the read found in its team's order.
    fn apply(&mut self, change: &Change) {
        match change {
            Change::Made {
                team,
                name,
                description,
            } => {
                self.teams.insert(
                    team.clone(),
                    Team {
                        id: team.clone(),
                        name: name.clone(),
                        description: description.clone(),
                        members: BTreeSet::new(),
                    },
                );
            }
            Change::Renamed {
                team,
                name,
                description,
            } => {
                if let Some(team) = self.teams.get_mut(team) {
                    team.name.clone_from(name);
                    team.description.clone_from(description);
                }
            }
            Change::Added { team, member } => {
                if let Some(team) = self.teams.get_mut(team) {
                    team.members.insert(member.clone());
                }
            }
            Change::Taken { team, member } => {
                if let Some(team) = self.teams.get_mut(team) {
                    team.members.remove(member);
                }
            }
            Change::Removed { team } => {
                self.teams.remove(team);
            }
            Change::RoleEnded { member } => {
                for team in self.teams.values_mut() {
                    team.members.remove(member);
                }
            }
        }
    }
}
