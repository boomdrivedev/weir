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
//! Each team event is read through its version's check once, at the read,
//! and the whole copy is refused where one does not fold, so that every
//! later answer is a fold of events already found in order
//! (a-ledger-copy-whose-team-events-do-not-fold-answers-no-team).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use livestore_schema::Event as Defined;
use serde_json::Value;
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_instance::Refused;
use weir_resident::store::{OpenStore, ReadError};

use crate::events::{v1, v2, v3, Event};
use crate::heads::HeadEvent;
use crate::keys::KeyEvent;

/// The account's teams, read from the team events of the copy's log and
/// found in order, from which the teams that stand at any moment are
/// folded (weir-ledger-reads-each-teams-members-from-the-copys-log).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Teams {
    /// Each team event, in the log's order, with its time.
    steps: Vec<Step>,
}

/// One team event that the read found in order: its time and what it
/// changes.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Step {
    at: OffsetDateTime,
    change: Change,
}

/// What a team event changes.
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

/// Why a copy's teams were not read: an entry whose team event does not
/// fold, which refuses the whole copy, or the store's refusal of the read
/// of its log (a-ledger-copy-whose-team-events-do-not-fold-answers-no-team).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unread {
    /// The entry's team event fails its version's check, or comes out of
    /// its team's order.
    Entry {
        /// The entry's number in the copy's log.
        number: i64,
        /// The entry's event, `v<N>.<Name>`.
        event: String,
        /// Why it does not fold.
        why: Fault,
    },
    /// The store refused the read of its log.
    Log(ReadError),
}

/// Why a team event does not fold. Its text names ids, names and times,
/// and never a signature.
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

impl fmt::Display for Unread {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unread::Entry { number, event, why } => write!(
                f,
                "the ledger's copy answers no team, as its entry `{number}`, `{event}`, does not fold: {why}"
            ),
            Unread::Log(error) => write!(f, "the ledger's copy answers no team: {error}"),
        }
    }
}

impl std::error::Error for Unread {}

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

/// How the read classes an event of the ledger's definition
/// (a-reader-names-each-event-by-its-stores-generated-definition).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Class {
    /// A team event, which the team fold reads.
    Team,
    /// A key event, which the key fold reads.
    Key,
    /// A store's head, which the heads read.
    Head,
    /// An event that carries nothing for the teams, the keys or the
    /// heads.
    Nothing,
}

/// Each event of the ledger's definition, by its generated name and in the
/// order of the generated list of names, with its class. A renamed event
/// fails the build here, and a test holds the table to that list, so a new
/// event of the definition is classed before the reader builds and passes
/// (a-reader-names-each-event-by-its-stores-generated-definition).
pub(crate) const EVENTS: [(&str, Class); 25] = [
    (<v1::DriveStarted as Defined>::NAME, Class::Nothing),
    (<v1::FirstKeyRegistered as Defined>::NAME, Class::Key),
    (<v1::FirstRoleRegistered as Defined>::NAME, Class::Nothing),
    (<v1::HeadWritten as Defined>::NAME, Class::Head),
    (<v1::HostKeyRegistered as Defined>::NAME, Class::Key),
    (<v1::HostKeyRevoked as Defined>::NAME, Class::Key),
    (<v1::HourlyHeadWritten as Defined>::NAME, Class::Head),
    (<v1::MemberKeyRegistered as Defined>::NAME, Class::Key),
    (<v1::MemberKeyRevoked as Defined>::NAME, Class::Key),
    (<v1::RoleGranted as Defined>::NAME, Class::Nothing),
    (<v1::RoleRemoved as Defined>::NAME, Class::Nothing),
    (<v2::LocalDomainMade as Defined>::NAME, Class::Nothing),
    (
        <v2::LocalOwnerKeyRegistered as Defined>::NAME,
        Class::Nothing,
    ),
    (<v2::LocalOwnerKeyRevoked as Defined>::NAME, Class::Nothing),
    (<v2::MachineKeyRegistered as Defined>::NAME, Class::Key),
    (<v2::MachineKeyRevoked as Defined>::NAME, Class::Key),
    (<v3::DriveAccessGranted as Defined>::NAME, Class::Nothing),
    (<v3::DriveAccessRemoved as Defined>::NAME, Class::Nothing),
    (<v3::HostKeyRegistered as Defined>::NAME, Class::Key),
    (<v3::LocalDomainJoined as Defined>::NAME, Class::Nothing),
    (<v3::TeamMade as Defined>::NAME, Class::Team),
    (<v3::TeamMemberAdded as Defined>::NAME, Class::Team),
    (<v3::TeamMemberRemoved as Defined>::NAME, Class::Team),
    (<v3::TeamRemoved as Defined>::NAME, Class::Team),
    (<v3::TeamRenamed as Defined>::NAME, Class::Team),
];

/// The names of the events of `class`, each by its generated name, in the
/// order of [`EVENTS`]
/// (a-reader-names-each-event-by-its-stores-generated-definition).
pub(crate) fn of_class(class: Class) -> Vec<&'static str> {
    EVENTS
        .iter()
        .filter(|(_, of)| *of == class)
        .map(|(name, _)| *name)
        .collect()
}

/// The names of the team events, each by its generated name, in the order
/// of [`EVENTS`].
pub(crate) fn team_events() -> Vec<&'static str> {
    of_class(Class::Team)
}

/// What one event of the ledger is to the read, by its class: a team
/// event's time and change, a key event, a store's head, or nothing.
#[derive(Debug, Clone)]
pub(crate) enum Classed {
    /// A team event: its time, as the event holds it, and its change.
    Team(String, Change),
    /// A key event.
    Key(KeyEvent),
    /// A store's head.
    Head(HeadEvent),
    /// An event that carries nothing for the teams, the keys or the
    /// heads.
    Nothing,
}

impl Teams {
    /// The teams of the copy `copy`: the team events that its log holds,
    /// read in the log's order through `OpenStore::events` by the names of
    /// [`team_events`], each the generated definition's, and folded as
    /// [`Teams::fold`] folds them
    /// (a-reader-names-each-event-by-its-stores-generated-definition). It reads
    /// the log and never a table, so it reads the same teams whatever schema
    /// the tool opened the copy with, weir's opening or one of the tool's
    /// own (weir-ledger-reads-each-teams-members-from-the-copys-log). It
    /// refuses with [`Unread::Log`] where the store refuses the read, as a
    /// store that is shut does, and as [`Teams::fold`] refuses where a team
    /// event does not fold
    /// (a-ledger-copy-whose-team-events-do-not-fold-answers-no-team).
    pub fn read(copy: &OpenStore) -> Result<Teams, Unread> {
        let logged = copy.events(&team_events()).map_err(Unread::Log)?;
        Teams::fold(
            logged
                .into_iter()
                .map(|logged| (logged.number, logged.name, logged.args)),
        )
    }

    /// The teams of the team events `entries`, each `(number, name, args)`
    /// in the log's order: each read through its version's check, the
    /// generated `Event::read`, and folded in order. An entry of an event
    /// that is no team event is passed over. It refuses the whole copy
    /// with [`Unread::Entry`] at the first entry that its check refuses or
    /// that comes out of its team's order: a make of a team made already,
    /// an event of a team never made or removed, a name that another
    /// standing team holds, an addition of a member on the team, or a
    /// removal of one not on it
    /// (weir-ledger-reads-each-teams-members-from-the-copys-log,
    /// a-ledger-copy-whose-team-events-do-not-fold-answers-no-team).
    pub fn fold<I>(entries: I) -> Result<Teams, Unread>
    where
        I: IntoIterator<Item = (i64, String, Value)>,
    {
        let mut standing = Standing::default();
        let mut made = BTreeSet::new();
        let mut steps = Vec::new();
        for (number, name, args) in entries {
            let unread = |why: Fault| Unread::Entry {
                number,
                event: name.clone(),
                why,
            };
            let event =
                Event::read(&name, args).map_err(|refused| unread(Fault::Refused(refused)))?;
            let Classed::Team(at, change) = change_of(event) else {
                continue;
            };
            let at = OffsetDateTime::parse(&at, &Rfc3339)
                .map_err(|_| unread(Fault::Time { at: at.clone() }))?;
            standing.check(&made, &change).map_err(unread)?;
            if let Change::Made { team, .. } = &change {
                made.insert(team.clone());
            }
            standing.apply(&change);
            steps.push(Step { at, change });
        }
        Ok(Teams { steps })
    }

    /// The teams that stand at `moment`: the fold of the team events up to
    /// the first whose time is after it, an event written at the moment
    /// counting. The fold stops at that first event, so a time out of the
    /// log's order moves the boundary and never makes a fold that the read
    /// did not check (weir-ledger-reads-each-teams-members-from-the-copys-log).
    pub fn at(&self, moment: OffsetDateTime) -> Standing {
        let mut standing = Standing::default();
        for step in self.steps.iter().take_while(|step| step.at <= moment) {
            standing.apply(&step.change);
        }
        standing
    }

    /// The teams that stand after every team event of the copy.
    pub fn now(&self) -> Standing {
        let mut standing = Standing::default();
        for step in &self.steps {
            standing.apply(&step.change);
        }
        standing
    }
}

/// The step of `event` by its class: a team event's time and change, a
/// key event, a store's head, or nothing. It names each variant of the
/// generated `Event` and no wildcard, so a renamed or a new event of the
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
        Event::HostKeyRegistered(registered) => Classed::Key(KeyEvent::HostRegistered(registered)),
        Event::HostKeyRevoked(revoked) => Classed::Key(KeyEvent::HostRevoked(revoked)),
        Event::MachineKeyRegistered(registered) => {
            Classed::Key(KeyEvent::MachineRegistered(registered))
        }
        Event::MachineKeyRevoked(revoked) => Classed::Key(KeyEvent::MachineRevoked(revoked)),
        Event::V3HostKeyRegistered(signed) => Classed::Key(KeyEvent::HostSigned(signed)),
        Event::HeadWritten(written) => Classed::Head(HeadEvent::Written(written)),
        Event::HourlyHeadWritten(hourly) => Classed::Head(HeadEvent::Hourly(hourly)),
        Event::DriveStarted(_)
        | Event::FirstRoleRegistered(_)
        | Event::RoleGranted(_)
        | Event::RoleRemoved(_)
        | Event::LocalDomainMade(_)
        | Event::LocalOwnerKeyRegistered(_)
        | Event::LocalOwnerKeyRevoked(_)
        | Event::DriveAccessGranted(_)
        | Event::DriveAccessRemoved(_)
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
        }
    }
}
