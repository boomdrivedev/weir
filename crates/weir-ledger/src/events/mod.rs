// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.
#![allow(dead_code, missing_docs, clippy::all, clippy::pedantic, clippy::nursery)]
pub mod v1;
/// The number of each version of the schema, in order.
pub const VERSIONS: &[u32] = &[1];
/// The name `v<N>.<Name>` of each event or body, by version and
/// then by name.
pub const NAMES: &[&str] = &[
    "v1.DriveAccessGranted",
    "v1.DriveAccessRemoved",
    "v1.DriveRetired",
    "v1.DriveRetirementAsked",
    "v1.DriveStarted",
    "v1.FirstKeyRegistered",
    "v1.HeadWritten",
    "v1.HostKeyRegistered",
    "v1.HostKeyRevoked",
    "v1.LocalDomainJoined",
    "v1.LocalDomainMade",
    "v1.LocalOwnerKeyRegistered",
    "v1.LocalOwnerKeyRevoked",
    "v1.MachineKeyRegistered",
    "v1.MachineKeyRevoked",
    "v1.MemberKeyRegistered",
    "v1.MemberKeyRevoked",
    "v1.PlainKeyPolicyChanged",
    "v1.RoleGranted",
    "v1.RoleRemoved",
    "v1.TeamMade",
    "v1.TeamMemberAdded",
    "v1.TeamMemberRemoved",
    "v1.TeamRemoved",
    "v1.TeamRenamed",
];
/// The text of each version's files.
const SCHEMA: &[::weir_instance::Version<'static>] = &[v1::SCHEMA];
/// Holds `args` to the file of `name`, `v<N>.<Name>`, as weir's one
/// check does: every limit and format of the file, with the
/// version's own shared definitions, fetching nothing.
pub fn check(
    name: &str,
    args: &::serde_json::Value,
) -> ::std::result::Result<(), ::weir_instance::Refused> {
    ::weir_instance::check(SCHEMA, name, args)
}
/// Builds the checker of `name`, `v<N>.<Name>`, as weir's one check
/// builds it: it holds any number of values to the file and builds
/// nothing more. The caller keeps it. A name of no event is refused.
pub fn checker(
    name: &str,
) -> ::std::result::Result<::weir_instance::Checker, ::weir_instance::Refused> {
    ::weir_instance::checker(SCHEMA, name)
}
/// The name `v<N>.<Name>` of each event marked skippable, by
/// version and then by name: a reader that does not know one of
/// these events may pass over it. Every other event is critical,
/// and a reader that does not know it stops at it.
pub const SKIPPABLE: &[&str] = &[];
/// Each event of each version: `<Name>` in the lowest version that
/// holds `<Name>`, and `V<N><Name>` in each later version `<N>`.
#[derive(Clone, Debug)]
pub enum Event {
    DriveAccessGranted(v1::DriveAccessGranted),
    DriveAccessRemoved(v1::DriveAccessRemoved),
    DriveRetired(v1::DriveRetired),
    DriveRetirementAsked(v1::DriveRetirementAsked),
    DriveStarted(v1::DriveStarted),
    FirstKeyRegistered(v1::FirstKeyRegistered),
    HeadWritten(v1::HeadWritten),
    HostKeyRegistered(v1::HostKeyRegistered),
    HostKeyRevoked(v1::HostKeyRevoked),
    LocalDomainJoined(v1::LocalDomainJoined),
    LocalDomainMade(v1::LocalDomainMade),
    LocalOwnerKeyRegistered(v1::LocalOwnerKeyRegistered),
    LocalOwnerKeyRevoked(v1::LocalOwnerKeyRevoked),
    MachineKeyRegistered(v1::MachineKeyRegistered),
    MachineKeyRevoked(v1::MachineKeyRevoked),
    MemberKeyRegistered(v1::MemberKeyRegistered),
    MemberKeyRevoked(v1::MemberKeyRevoked),
    PlainKeyPolicyChanged(v1::PlainKeyPolicyChanged),
    RoleGranted(v1::RoleGranted),
    RoleRemoved(v1::RoleRemoved),
    TeamMade(v1::TeamMade),
    TeamMemberAdded(v1::TeamMemberAdded),
    TeamMemberRemoved(v1::TeamMemberRemoved),
    TeamRemoved(v1::TeamRemoved),
    TeamRenamed(v1::TeamRenamed),
}
impl ::std::convert::From<v1::DriveAccessGranted> for Event {
    fn from(event: v1::DriveAccessGranted) -> Self {
        Event::DriveAccessGranted(event)
    }
}
impl ::std::convert::From<v1::DriveAccessRemoved> for Event {
    fn from(event: v1::DriveAccessRemoved) -> Self {
        Event::DriveAccessRemoved(event)
    }
}
impl ::std::convert::From<v1::DriveRetired> for Event {
    fn from(event: v1::DriveRetired) -> Self {
        Event::DriveRetired(event)
    }
}
impl ::std::convert::From<v1::DriveRetirementAsked> for Event {
    fn from(event: v1::DriveRetirementAsked) -> Self {
        Event::DriveRetirementAsked(event)
    }
}
impl ::std::convert::From<v1::DriveStarted> for Event {
    fn from(event: v1::DriveStarted) -> Self {
        Event::DriveStarted(event)
    }
}
impl ::std::convert::From<v1::FirstKeyRegistered> for Event {
    fn from(event: v1::FirstKeyRegistered) -> Self {
        Event::FirstKeyRegistered(event)
    }
}
impl ::std::convert::From<v1::HeadWritten> for Event {
    fn from(event: v1::HeadWritten) -> Self {
        Event::HeadWritten(event)
    }
}
impl ::std::convert::From<v1::HostKeyRegistered> for Event {
    fn from(event: v1::HostKeyRegistered) -> Self {
        Event::HostKeyRegistered(event)
    }
}
impl ::std::convert::From<v1::HostKeyRevoked> for Event {
    fn from(event: v1::HostKeyRevoked) -> Self {
        Event::HostKeyRevoked(event)
    }
}
impl ::std::convert::From<v1::LocalDomainJoined> for Event {
    fn from(event: v1::LocalDomainJoined) -> Self {
        Event::LocalDomainJoined(event)
    }
}
impl ::std::convert::From<v1::LocalDomainMade> for Event {
    fn from(event: v1::LocalDomainMade) -> Self {
        Event::LocalDomainMade(event)
    }
}
impl ::std::convert::From<v1::LocalOwnerKeyRegistered> for Event {
    fn from(event: v1::LocalOwnerKeyRegistered) -> Self {
        Event::LocalOwnerKeyRegistered(event)
    }
}
impl ::std::convert::From<v1::LocalOwnerKeyRevoked> for Event {
    fn from(event: v1::LocalOwnerKeyRevoked) -> Self {
        Event::LocalOwnerKeyRevoked(event)
    }
}
impl ::std::convert::From<v1::MachineKeyRegistered> for Event {
    fn from(event: v1::MachineKeyRegistered) -> Self {
        Event::MachineKeyRegistered(event)
    }
}
impl ::std::convert::From<v1::MachineKeyRevoked> for Event {
    fn from(event: v1::MachineKeyRevoked) -> Self {
        Event::MachineKeyRevoked(event)
    }
}
impl ::std::convert::From<v1::MemberKeyRegistered> for Event {
    fn from(event: v1::MemberKeyRegistered) -> Self {
        Event::MemberKeyRegistered(event)
    }
}
impl ::std::convert::From<v1::MemberKeyRevoked> for Event {
    fn from(event: v1::MemberKeyRevoked) -> Self {
        Event::MemberKeyRevoked(event)
    }
}
impl ::std::convert::From<v1::PlainKeyPolicyChanged> for Event {
    fn from(event: v1::PlainKeyPolicyChanged) -> Self {
        Event::PlainKeyPolicyChanged(event)
    }
}
impl ::std::convert::From<v1::RoleGranted> for Event {
    fn from(event: v1::RoleGranted) -> Self {
        Event::RoleGranted(event)
    }
}
impl ::std::convert::From<v1::RoleRemoved> for Event {
    fn from(event: v1::RoleRemoved) -> Self {
        Event::RoleRemoved(event)
    }
}
impl ::std::convert::From<v1::TeamMade> for Event {
    fn from(event: v1::TeamMade) -> Self {
        Event::TeamMade(event)
    }
}
impl ::std::convert::From<v1::TeamMemberAdded> for Event {
    fn from(event: v1::TeamMemberAdded) -> Self {
        Event::TeamMemberAdded(event)
    }
}
impl ::std::convert::From<v1::TeamMemberRemoved> for Event {
    fn from(event: v1::TeamMemberRemoved) -> Self {
        Event::TeamMemberRemoved(event)
    }
}
impl ::std::convert::From<v1::TeamRemoved> for Event {
    fn from(event: v1::TeamRemoved) -> Self {
        Event::TeamRemoved(event)
    }
}
impl ::std::convert::From<v1::TeamRenamed> for Event {
    fn from(event: v1::TeamRenamed) -> Self {
        Event::TeamRenamed(event)
    }
}
impl Event {
    /// The name `v<N>.<Name>` of each event, by version and then by
    /// name.
    pub const NAMES: &'static [&'static str] = self::NAMES;
    /// The event's name, `v<N>.<Name>`.
    pub fn name(&self) -> &'static str {
        match self {
            Event::DriveAccessGranted(_) => "v1.DriveAccessGranted",
            Event::DriveAccessRemoved(_) => "v1.DriveAccessRemoved",
            Event::DriveRetired(_) => "v1.DriveRetired",
            Event::DriveRetirementAsked(_) => "v1.DriveRetirementAsked",
            Event::DriveStarted(_) => "v1.DriveStarted",
            Event::FirstKeyRegistered(_) => "v1.FirstKeyRegistered",
            Event::HeadWritten(_) => "v1.HeadWritten",
            Event::HostKeyRegistered(_) => "v1.HostKeyRegistered",
            Event::HostKeyRevoked(_) => "v1.HostKeyRevoked",
            Event::LocalDomainJoined(_) => "v1.LocalDomainJoined",
            Event::LocalDomainMade(_) => "v1.LocalDomainMade",
            Event::LocalOwnerKeyRegistered(_) => "v1.LocalOwnerKeyRegistered",
            Event::LocalOwnerKeyRevoked(_) => "v1.LocalOwnerKeyRevoked",
            Event::MachineKeyRegistered(_) => "v1.MachineKeyRegistered",
            Event::MachineKeyRevoked(_) => "v1.MachineKeyRevoked",
            Event::MemberKeyRegistered(_) => "v1.MemberKeyRegistered",
            Event::MemberKeyRevoked(_) => "v1.MemberKeyRevoked",
            Event::PlainKeyPolicyChanged(_) => "v1.PlainKeyPolicyChanged",
            Event::RoleGranted(_) => "v1.RoleGranted",
            Event::RoleRemoved(_) => "v1.RoleRemoved",
            Event::TeamMade(_) => "v1.TeamMade",
            Event::TeamMemberAdded(_) => "v1.TeamMemberAdded",
            Event::TeamMemberRemoved(_) => "v1.TeamMemberRemoved",
            Event::TeamRemoved(_) => "v1.TeamRemoved",
            Event::TeamRenamed(_) => "v1.TeamRenamed",
        }
    }
    /// The number of the event's version.
    pub fn version(&self) -> u32 {
        match self {
            Event::DriveAccessGranted(_) => 1,
            Event::DriveAccessRemoved(_) => 1,
            Event::DriveRetired(_) => 1,
            Event::DriveRetirementAsked(_) => 1,
            Event::DriveStarted(_) => 1,
            Event::FirstKeyRegistered(_) => 1,
            Event::HeadWritten(_) => 1,
            Event::HostKeyRegistered(_) => 1,
            Event::HostKeyRevoked(_) => 1,
            Event::LocalDomainJoined(_) => 1,
            Event::LocalDomainMade(_) => 1,
            Event::LocalOwnerKeyRegistered(_) => 1,
            Event::LocalOwnerKeyRevoked(_) => 1,
            Event::MachineKeyRegistered(_) => 1,
            Event::MachineKeyRevoked(_) => 1,
            Event::MemberKeyRegistered(_) => 1,
            Event::MemberKeyRevoked(_) => 1,
            Event::PlainKeyPolicyChanged(_) => 1,
            Event::RoleGranted(_) => 1,
            Event::RoleRemoved(_) => 1,
            Event::TeamMade(_) => 1,
            Event::TeamMemberAdded(_) => 1,
            Event::TeamMemberRemoved(_) => 1,
            Event::TeamRemoved(_) => 1,
            Event::TeamRenamed(_) => 1,
        }
    }
    /// The event's arguments, the JSON its type writes: null where
    /// its type could not write it, which its check refuses.
    pub fn args(&self) -> ::serde_json::Value {
        let written = match self {
            Event::DriveAccessGranted(event) => ::serde_json::to_value(event),
            Event::DriveAccessRemoved(event) => ::serde_json::to_value(event),
            Event::DriveRetired(event) => ::serde_json::to_value(event),
            Event::DriveRetirementAsked(event) => ::serde_json::to_value(event),
            Event::DriveStarted(event) => ::serde_json::to_value(event),
            Event::FirstKeyRegistered(event) => ::serde_json::to_value(event),
            Event::HeadWritten(event) => ::serde_json::to_value(event),
            Event::HostKeyRegistered(event) => ::serde_json::to_value(event),
            Event::HostKeyRevoked(event) => ::serde_json::to_value(event),
            Event::LocalDomainJoined(event) => ::serde_json::to_value(event),
            Event::LocalDomainMade(event) => ::serde_json::to_value(event),
            Event::LocalOwnerKeyRegistered(event) => ::serde_json::to_value(event),
            Event::LocalOwnerKeyRevoked(event) => ::serde_json::to_value(event),
            Event::MachineKeyRegistered(event) => ::serde_json::to_value(event),
            Event::MachineKeyRevoked(event) => ::serde_json::to_value(event),
            Event::MemberKeyRegistered(event) => ::serde_json::to_value(event),
            Event::MemberKeyRevoked(event) => ::serde_json::to_value(event),
            Event::PlainKeyPolicyChanged(event) => ::serde_json::to_value(event),
            Event::RoleGranted(event) => ::serde_json::to_value(event),
            Event::RoleRemoved(event) => ::serde_json::to_value(event),
            Event::TeamMade(event) => ::serde_json::to_value(event),
            Event::TeamMemberAdded(event) => ::serde_json::to_value(event),
            Event::TeamMemberRemoved(event) => ::serde_json::to_value(event),
            Event::TeamRemoved(event) => ::serde_json::to_value(event),
            Event::TeamRenamed(event) => ::serde_json::to_value(event),
        };
        written.unwrap_or(::serde_json::Value::Null)
    }
    /// Holds the event's arguments to its version. A writer makes its
    /// event from JSON with `write`, which refuses a property that the
    /// version lacks and names its place. It builds a checker for
    /// this one event: for many events, call `check_by`.
    pub fn check(&self) -> ::std::result::Result<(), ::weir_instance::Refused> {
        self::check(self.name(), &self.args())
    }
    /// `check`, by the checker of the event's name that `checkers`
    /// hold.
    pub fn check_by(
        &self,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<(), ::weir_instance::Refused> {
        checkers.checker(self.name())?.check(&self.args())
    }
    /// Reads the event of `name`, which a store gave, from its
    /// arguments: leaves out each property that the event's version
    /// lacks, at any depth, and holds the rest to the version. A
    /// name of no event is refused, and so are arguments whose rest
    /// the check refuses, as it refuses it. A writer makes its event
    /// with `write`, which refuses a property that this read would
    /// leave out. It builds a checker for this one event: for many
    /// events, call `read_by`.
    pub fn read(
        name: &str,
        args: ::serde_json::Value,
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        let args = ::weir_instance::read(SCHEMA, name, args)?;
        Event::typed(name, args)
    }
    /// `read`, by the checker of `name` that `checkers` hold.
    pub fn read_by(
        name: &str,
        args: ::serde_json::Value,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        let args = checkers.checker(name)?.read(args)?;
        Event::typed(name, args)
    }
    /// Makes the event of `name`, which a tool means to write, from
    /// its arguments. It refuses a property that the event's version
    /// lacks, at any depth, naming the place of each, and then what
    /// the check refuses. It writes nothing. It builds a checker for
    /// this one event: for many events, call `write_by`.
    pub fn write(
        name: &str,
        args: ::serde_json::Value,
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        ::weir_instance::write(SCHEMA, name, &args)?;
        Event::typed(name, args)
    }
    /// `write`, by the checker of `name` that `checkers` hold.
    pub fn write_by(
        name: &str,
        args: ::serde_json::Value,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        checkers.checker(name)?.write(&args)?;
        Event::typed(name, args)
    }
    /// The event of `name` from arguments that its version takes.
    fn typed(
        name: &str,
        args: ::serde_json::Value,
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        let unread = || ::weir_instance::Refused::Unread {
            name: name.to_string(),
        };
        match name {
            "v1.DriveAccessGranted" => {
                ::serde_json::from_value(args)
                    .map(Event::DriveAccessGranted)
                    .map_err(|_| unread())
            }
            "v1.DriveAccessRemoved" => {
                ::serde_json::from_value(args)
                    .map(Event::DriveAccessRemoved)
                    .map_err(|_| unread())
            }
            "v1.DriveRetired" => {
                ::serde_json::from_value(args)
                    .map(Event::DriveRetired)
                    .map_err(|_| unread())
            }
            "v1.DriveRetirementAsked" => {
                ::serde_json::from_value(args)
                    .map(Event::DriveRetirementAsked)
                    .map_err(|_| unread())
            }
            "v1.DriveStarted" => {
                ::serde_json::from_value(args)
                    .map(Event::DriveStarted)
                    .map_err(|_| unread())
            }
            "v1.FirstKeyRegistered" => {
                ::serde_json::from_value(args)
                    .map(Event::FirstKeyRegistered)
                    .map_err(|_| unread())
            }
            "v1.HeadWritten" => {
                ::serde_json::from_value(args)
                    .map(Event::HeadWritten)
                    .map_err(|_| unread())
            }
            "v1.HostKeyRegistered" => {
                ::serde_json::from_value(args)
                    .map(Event::HostKeyRegistered)
                    .map_err(|_| unread())
            }
            "v1.HostKeyRevoked" => {
                ::serde_json::from_value(args)
                    .map(Event::HostKeyRevoked)
                    .map_err(|_| unread())
            }
            "v1.LocalDomainJoined" => {
                ::serde_json::from_value(args)
                    .map(Event::LocalDomainJoined)
                    .map_err(|_| unread())
            }
            "v1.LocalDomainMade" => {
                ::serde_json::from_value(args)
                    .map(Event::LocalDomainMade)
                    .map_err(|_| unread())
            }
            "v1.LocalOwnerKeyRegistered" => {
                ::serde_json::from_value(args)
                    .map(Event::LocalOwnerKeyRegistered)
                    .map_err(|_| unread())
            }
            "v1.LocalOwnerKeyRevoked" => {
                ::serde_json::from_value(args)
                    .map(Event::LocalOwnerKeyRevoked)
                    .map_err(|_| unread())
            }
            "v1.MachineKeyRegistered" => {
                ::serde_json::from_value(args)
                    .map(Event::MachineKeyRegistered)
                    .map_err(|_| unread())
            }
            "v1.MachineKeyRevoked" => {
                ::serde_json::from_value(args)
                    .map(Event::MachineKeyRevoked)
                    .map_err(|_| unread())
            }
            "v1.MemberKeyRegistered" => {
                ::serde_json::from_value(args)
                    .map(Event::MemberKeyRegistered)
                    .map_err(|_| unread())
            }
            "v1.MemberKeyRevoked" => {
                ::serde_json::from_value(args)
                    .map(Event::MemberKeyRevoked)
                    .map_err(|_| unread())
            }
            "v1.PlainKeyPolicyChanged" => {
                ::serde_json::from_value(args)
                    .map(Event::PlainKeyPolicyChanged)
                    .map_err(|_| unread())
            }
            "v1.RoleGranted" => {
                ::serde_json::from_value(args)
                    .map(Event::RoleGranted)
                    .map_err(|_| unread())
            }
            "v1.RoleRemoved" => {
                ::serde_json::from_value(args)
                    .map(Event::RoleRemoved)
                    .map_err(|_| unread())
            }
            "v1.TeamMade" => {
                ::serde_json::from_value(args).map(Event::TeamMade).map_err(|_| unread())
            }
            "v1.TeamMemberAdded" => {
                ::serde_json::from_value(args)
                    .map(Event::TeamMemberAdded)
                    .map_err(|_| unread())
            }
            "v1.TeamMemberRemoved" => {
                ::serde_json::from_value(args)
                    .map(Event::TeamMemberRemoved)
                    .map_err(|_| unread())
            }
            "v1.TeamRemoved" => {
                ::serde_json::from_value(args)
                    .map(Event::TeamRemoved)
                    .map_err(|_| unread())
            }
            "v1.TeamRenamed" => {
                ::serde_json::from_value(args)
                    .map(Event::TeamRenamed)
                    .map_err(|_| unread())
            }
            _ => {
                Err(::weir_instance::Refused::Unknown {
                    name: name.to_string(),
                })
            }
        }
    }
    /// LiveStore's input of the event, only once it passes its check.
    /// It builds a checker for this one event: for many events, call
    /// `input_by`.
    pub fn input(
        &self,
    ) -> ::std::result::Result<
        ::livestore_schema::EventInput,
        ::weir_instance::Refused,
    > {
        self.check()?;
        Ok(self.unchecked())
    }
    /// `input`, by the checker of the event's name that `checkers`
    /// hold.
    pub fn input_by(
        &self,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<
        ::livestore_schema::EventInput,
        ::weir_instance::Refused,
    > {
        self.check_by(checkers)?;
        Ok(self.unchecked())
    }
    /// LiveStore's input of the event, which passed its check.
    fn unchecked(&self) -> ::livestore_schema::EventInput {
        match self {
            Event::DriveAccessGranted(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::DriveAccessRemoved(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::DriveRetired(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::DriveRetirementAsked(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::DriveStarted(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::FirstKeyRegistered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::HeadWritten(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::HostKeyRegistered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::HostKeyRevoked(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::LocalDomainJoined(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::LocalDomainMade(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::LocalOwnerKeyRegistered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::LocalOwnerKeyRevoked(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::MachineKeyRegistered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::MachineKeyRevoked(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::MemberKeyRegistered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::MemberKeyRevoked(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::PlainKeyPolicyChanged(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::RoleGranted(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::RoleRemoved(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::TeamMade(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::TeamMemberAdded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::TeamMemberRemoved(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::TeamRemoved(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::TeamRenamed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
        }
    }
}
impl ::std::cmp::PartialEq for Event {
    fn eq(&self, other: &Self) -> bool {
        self.name() == other.name() && self.args() == other.args()
    }
}
impl ::std::cmp::Eq for Event {}
impl ::serde::Serialize for Event {
    fn serialize<S: ::serde::Serializer>(
        &self,
        serializer: S,
    ) -> ::std::result::Result<S::Ok, S::Error> {
        use ::serde::ser::SerializeStruct;
        let mut form = serializer.serialize_struct("Event", 2)?;
        form.serialize_field("name", self.name())?;
        form.serialize_field("args", &self.args())?;
        form.end()
    }
}
impl<'de> ::serde::Deserialize<'de> for Event {
    fn deserialize<D: ::serde::Deserializer<'de>>(
        deserializer: D,
    ) -> ::std::result::Result<Self, D::Error> {
        #[derive(::serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Form {
            name: ::std::string::String,
            args: ::serde_json::Value,
        }
        let form = Form::deserialize(deserializer)?;
        Event::read(&form.name, form.args).map_err(::serde::de::Error::custom)
    }
}
