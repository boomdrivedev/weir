// Written by `weir schema gen` from versions 1, 2, 3 and 4 of the store's schema. Do not edit it by hand.
#![allow(dead_code, missing_docs, clippy::all, clippy::pedantic, clippy::nursery)]
pub mod v1;
pub mod v2;
pub mod v3;
pub mod v4;
/// The number of each version of the schema, in order.
pub const VERSIONS: &[u32] = &[1, 2, 3, 4];
/// The name `v<N>.<Name>` of each event or body, by version and
/// then by name.
pub const NAMES: &[&str] = &[
    "v1.DriveStarted",
    "v1.FirstKeyRegistered",
    "v1.FirstRoleRegistered",
    "v1.HeadWritten",
    "v1.HostKeyRegistered",
    "v1.HostKeyRevoked",
    "v1.HourlyHeadWritten",
    "v1.MemberKeyRegistered",
    "v1.MemberKeyRevoked",
    "v1.RoleGranted",
    "v1.RoleRemoved",
    "v2.LocalDomainMade",
    "v2.LocalOwnerKeyRegistered",
    "v2.LocalOwnerKeyRevoked",
    "v2.MachineKeyRegistered",
    "v2.MachineKeyRevoked",
    "v3.DriveAccessGranted",
    "v3.DriveAccessRemoved",
    "v3.DriveRetired",
    "v3.DriveRetirementAsked",
    "v3.HostKeyRegistered",
    "v3.LocalDomainJoined",
    "v3.TeamMade",
    "v3.TeamMemberAdded",
    "v3.TeamMemberRemoved",
    "v3.TeamRemoved",
    "v3.TeamRenamed",
    "v4.FirstKeySigned",
    "v4.LocalDomainMade",
    "v4.LocalOwnerKeyRegistered",
    "v4.LocalOwnerKeyRevoked",
    "v4.MemberKeyRegistered",
    "v4.MemberKeyRevoked",
    "v4.PlainKeyPolicyChanged",
    "v4.RoleGranted",
];
/// The text of each version's files.
const SCHEMA: &[::weir_instance::Version<'static>] = &[
    v1::SCHEMA,
    v2::SCHEMA,
    v3::SCHEMA,
    v4::SCHEMA,
];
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
    DriveStarted(v1::DriveStarted),
    FirstKeyRegistered(v1::FirstKeyRegistered),
    FirstRoleRegistered(v1::FirstRoleRegistered),
    HeadWritten(v1::HeadWritten),
    HostKeyRegistered(v1::HostKeyRegistered),
    HostKeyRevoked(v1::HostKeyRevoked),
    HourlyHeadWritten(v1::HourlyHeadWritten),
    MemberKeyRegistered(v1::MemberKeyRegistered),
    MemberKeyRevoked(v1::MemberKeyRevoked),
    RoleGranted(v1::RoleGranted),
    RoleRemoved(v1::RoleRemoved),
    LocalDomainMade(v2::LocalDomainMade),
    LocalOwnerKeyRegistered(v2::LocalOwnerKeyRegistered),
    LocalOwnerKeyRevoked(v2::LocalOwnerKeyRevoked),
    MachineKeyRegistered(v2::MachineKeyRegistered),
    MachineKeyRevoked(v2::MachineKeyRevoked),
    DriveAccessGranted(v3::DriveAccessGranted),
    DriveAccessRemoved(v3::DriveAccessRemoved),
    DriveRetired(v3::DriveRetired),
    DriveRetirementAsked(v3::DriveRetirementAsked),
    V3HostKeyRegistered(v3::HostKeyRegistered),
    LocalDomainJoined(v3::LocalDomainJoined),
    TeamMade(v3::TeamMade),
    TeamMemberAdded(v3::TeamMemberAdded),
    TeamMemberRemoved(v3::TeamMemberRemoved),
    TeamRemoved(v3::TeamRemoved),
    TeamRenamed(v3::TeamRenamed),
    FirstKeySigned(v4::FirstKeySigned),
    V4LocalDomainMade(v4::LocalDomainMade),
    V4LocalOwnerKeyRegistered(v4::LocalOwnerKeyRegistered),
    V4LocalOwnerKeyRevoked(v4::LocalOwnerKeyRevoked),
    V4MemberKeyRegistered(v4::MemberKeyRegistered),
    V4MemberKeyRevoked(v4::MemberKeyRevoked),
    PlainKeyPolicyChanged(v4::PlainKeyPolicyChanged),
    V4RoleGranted(v4::RoleGranted),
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
impl ::std::convert::From<v1::FirstRoleRegistered> for Event {
    fn from(event: v1::FirstRoleRegistered) -> Self {
        Event::FirstRoleRegistered(event)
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
impl ::std::convert::From<v1::HourlyHeadWritten> for Event {
    fn from(event: v1::HourlyHeadWritten) -> Self {
        Event::HourlyHeadWritten(event)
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
impl ::std::convert::From<v2::LocalDomainMade> for Event {
    fn from(event: v2::LocalDomainMade) -> Self {
        Event::LocalDomainMade(event)
    }
}
impl ::std::convert::From<v2::LocalOwnerKeyRegistered> for Event {
    fn from(event: v2::LocalOwnerKeyRegistered) -> Self {
        Event::LocalOwnerKeyRegistered(event)
    }
}
impl ::std::convert::From<v2::LocalOwnerKeyRevoked> for Event {
    fn from(event: v2::LocalOwnerKeyRevoked) -> Self {
        Event::LocalOwnerKeyRevoked(event)
    }
}
impl ::std::convert::From<v2::MachineKeyRegistered> for Event {
    fn from(event: v2::MachineKeyRegistered) -> Self {
        Event::MachineKeyRegistered(event)
    }
}
impl ::std::convert::From<v2::MachineKeyRevoked> for Event {
    fn from(event: v2::MachineKeyRevoked) -> Self {
        Event::MachineKeyRevoked(event)
    }
}
impl ::std::convert::From<v3::DriveAccessGranted> for Event {
    fn from(event: v3::DriveAccessGranted) -> Self {
        Event::DriveAccessGranted(event)
    }
}
impl ::std::convert::From<v3::DriveAccessRemoved> for Event {
    fn from(event: v3::DriveAccessRemoved) -> Self {
        Event::DriveAccessRemoved(event)
    }
}
impl ::std::convert::From<v3::DriveRetired> for Event {
    fn from(event: v3::DriveRetired) -> Self {
        Event::DriveRetired(event)
    }
}
impl ::std::convert::From<v3::DriveRetirementAsked> for Event {
    fn from(event: v3::DriveRetirementAsked) -> Self {
        Event::DriveRetirementAsked(event)
    }
}
impl ::std::convert::From<v3::HostKeyRegistered> for Event {
    fn from(event: v3::HostKeyRegistered) -> Self {
        Event::V3HostKeyRegistered(event)
    }
}
impl ::std::convert::From<v3::LocalDomainJoined> for Event {
    fn from(event: v3::LocalDomainJoined) -> Self {
        Event::LocalDomainJoined(event)
    }
}
impl ::std::convert::From<v3::TeamMade> for Event {
    fn from(event: v3::TeamMade) -> Self {
        Event::TeamMade(event)
    }
}
impl ::std::convert::From<v3::TeamMemberAdded> for Event {
    fn from(event: v3::TeamMemberAdded) -> Self {
        Event::TeamMemberAdded(event)
    }
}
impl ::std::convert::From<v3::TeamMemberRemoved> for Event {
    fn from(event: v3::TeamMemberRemoved) -> Self {
        Event::TeamMemberRemoved(event)
    }
}
impl ::std::convert::From<v3::TeamRemoved> for Event {
    fn from(event: v3::TeamRemoved) -> Self {
        Event::TeamRemoved(event)
    }
}
impl ::std::convert::From<v3::TeamRenamed> for Event {
    fn from(event: v3::TeamRenamed) -> Self {
        Event::TeamRenamed(event)
    }
}
impl ::std::convert::From<v4::FirstKeySigned> for Event {
    fn from(event: v4::FirstKeySigned) -> Self {
        Event::FirstKeySigned(event)
    }
}
impl ::std::convert::From<v4::LocalDomainMade> for Event {
    fn from(event: v4::LocalDomainMade) -> Self {
        Event::V4LocalDomainMade(event)
    }
}
impl ::std::convert::From<v4::LocalOwnerKeyRegistered> for Event {
    fn from(event: v4::LocalOwnerKeyRegistered) -> Self {
        Event::V4LocalOwnerKeyRegistered(event)
    }
}
impl ::std::convert::From<v4::LocalOwnerKeyRevoked> for Event {
    fn from(event: v4::LocalOwnerKeyRevoked) -> Self {
        Event::V4LocalOwnerKeyRevoked(event)
    }
}
impl ::std::convert::From<v4::MemberKeyRegistered> for Event {
    fn from(event: v4::MemberKeyRegistered) -> Self {
        Event::V4MemberKeyRegistered(event)
    }
}
impl ::std::convert::From<v4::MemberKeyRevoked> for Event {
    fn from(event: v4::MemberKeyRevoked) -> Self {
        Event::V4MemberKeyRevoked(event)
    }
}
impl ::std::convert::From<v4::PlainKeyPolicyChanged> for Event {
    fn from(event: v4::PlainKeyPolicyChanged) -> Self {
        Event::PlainKeyPolicyChanged(event)
    }
}
impl ::std::convert::From<v4::RoleGranted> for Event {
    fn from(event: v4::RoleGranted) -> Self {
        Event::V4RoleGranted(event)
    }
}
impl Event {
    /// The name `v<N>.<Name>` of each event, by version and then by
    /// name.
    pub const NAMES: &'static [&'static str] = self::NAMES;
    /// The event's name, `v<N>.<Name>`.
    pub fn name(&self) -> &'static str {
        match self {
            Event::DriveStarted(_) => "v1.DriveStarted",
            Event::FirstKeyRegistered(_) => "v1.FirstKeyRegistered",
            Event::FirstRoleRegistered(_) => "v1.FirstRoleRegistered",
            Event::HeadWritten(_) => "v1.HeadWritten",
            Event::HostKeyRegistered(_) => "v1.HostKeyRegistered",
            Event::HostKeyRevoked(_) => "v1.HostKeyRevoked",
            Event::HourlyHeadWritten(_) => "v1.HourlyHeadWritten",
            Event::MemberKeyRegistered(_) => "v1.MemberKeyRegistered",
            Event::MemberKeyRevoked(_) => "v1.MemberKeyRevoked",
            Event::RoleGranted(_) => "v1.RoleGranted",
            Event::RoleRemoved(_) => "v1.RoleRemoved",
            Event::LocalDomainMade(_) => "v2.LocalDomainMade",
            Event::LocalOwnerKeyRegistered(_) => "v2.LocalOwnerKeyRegistered",
            Event::LocalOwnerKeyRevoked(_) => "v2.LocalOwnerKeyRevoked",
            Event::MachineKeyRegistered(_) => "v2.MachineKeyRegistered",
            Event::MachineKeyRevoked(_) => "v2.MachineKeyRevoked",
            Event::DriveAccessGranted(_) => "v3.DriveAccessGranted",
            Event::DriveAccessRemoved(_) => "v3.DriveAccessRemoved",
            Event::DriveRetired(_) => "v3.DriveRetired",
            Event::DriveRetirementAsked(_) => "v3.DriveRetirementAsked",
            Event::V3HostKeyRegistered(_) => "v3.HostKeyRegistered",
            Event::LocalDomainJoined(_) => "v3.LocalDomainJoined",
            Event::TeamMade(_) => "v3.TeamMade",
            Event::TeamMemberAdded(_) => "v3.TeamMemberAdded",
            Event::TeamMemberRemoved(_) => "v3.TeamMemberRemoved",
            Event::TeamRemoved(_) => "v3.TeamRemoved",
            Event::TeamRenamed(_) => "v3.TeamRenamed",
            Event::FirstKeySigned(_) => "v4.FirstKeySigned",
            Event::V4LocalDomainMade(_) => "v4.LocalDomainMade",
            Event::V4LocalOwnerKeyRegistered(_) => "v4.LocalOwnerKeyRegistered",
            Event::V4LocalOwnerKeyRevoked(_) => "v4.LocalOwnerKeyRevoked",
            Event::V4MemberKeyRegistered(_) => "v4.MemberKeyRegistered",
            Event::V4MemberKeyRevoked(_) => "v4.MemberKeyRevoked",
            Event::PlainKeyPolicyChanged(_) => "v4.PlainKeyPolicyChanged",
            Event::V4RoleGranted(_) => "v4.RoleGranted",
        }
    }
    /// The number of the event's version.
    pub fn version(&self) -> u32 {
        match self {
            Event::DriveStarted(_) => 1,
            Event::FirstKeyRegistered(_) => 1,
            Event::FirstRoleRegistered(_) => 1,
            Event::HeadWritten(_) => 1,
            Event::HostKeyRegistered(_) => 1,
            Event::HostKeyRevoked(_) => 1,
            Event::HourlyHeadWritten(_) => 1,
            Event::MemberKeyRegistered(_) => 1,
            Event::MemberKeyRevoked(_) => 1,
            Event::RoleGranted(_) => 1,
            Event::RoleRemoved(_) => 1,
            Event::LocalDomainMade(_) => 2,
            Event::LocalOwnerKeyRegistered(_) => 2,
            Event::LocalOwnerKeyRevoked(_) => 2,
            Event::MachineKeyRegistered(_) => 2,
            Event::MachineKeyRevoked(_) => 2,
            Event::DriveAccessGranted(_) => 3,
            Event::DriveAccessRemoved(_) => 3,
            Event::DriveRetired(_) => 3,
            Event::DriveRetirementAsked(_) => 3,
            Event::V3HostKeyRegistered(_) => 3,
            Event::LocalDomainJoined(_) => 3,
            Event::TeamMade(_) => 3,
            Event::TeamMemberAdded(_) => 3,
            Event::TeamMemberRemoved(_) => 3,
            Event::TeamRemoved(_) => 3,
            Event::TeamRenamed(_) => 3,
            Event::FirstKeySigned(_) => 4,
            Event::V4LocalDomainMade(_) => 4,
            Event::V4LocalOwnerKeyRegistered(_) => 4,
            Event::V4LocalOwnerKeyRevoked(_) => 4,
            Event::V4MemberKeyRegistered(_) => 4,
            Event::V4MemberKeyRevoked(_) => 4,
            Event::PlainKeyPolicyChanged(_) => 4,
            Event::V4RoleGranted(_) => 4,
        }
    }
    /// The event's arguments, the JSON its type writes: null where
    /// its type could not write it, which its check refuses.
    pub fn args(&self) -> ::serde_json::Value {
        let written = match self {
            Event::DriveStarted(event) => ::serde_json::to_value(event),
            Event::FirstKeyRegistered(event) => ::serde_json::to_value(event),
            Event::FirstRoleRegistered(event) => ::serde_json::to_value(event),
            Event::HeadWritten(event) => ::serde_json::to_value(event),
            Event::HostKeyRegistered(event) => ::serde_json::to_value(event),
            Event::HostKeyRevoked(event) => ::serde_json::to_value(event),
            Event::HourlyHeadWritten(event) => ::serde_json::to_value(event),
            Event::MemberKeyRegistered(event) => ::serde_json::to_value(event),
            Event::MemberKeyRevoked(event) => ::serde_json::to_value(event),
            Event::RoleGranted(event) => ::serde_json::to_value(event),
            Event::RoleRemoved(event) => ::serde_json::to_value(event),
            Event::LocalDomainMade(event) => ::serde_json::to_value(event),
            Event::LocalOwnerKeyRegistered(event) => ::serde_json::to_value(event),
            Event::LocalOwnerKeyRevoked(event) => ::serde_json::to_value(event),
            Event::MachineKeyRegistered(event) => ::serde_json::to_value(event),
            Event::MachineKeyRevoked(event) => ::serde_json::to_value(event),
            Event::DriveAccessGranted(event) => ::serde_json::to_value(event),
            Event::DriveAccessRemoved(event) => ::serde_json::to_value(event),
            Event::DriveRetired(event) => ::serde_json::to_value(event),
            Event::DriveRetirementAsked(event) => ::serde_json::to_value(event),
            Event::V3HostKeyRegistered(event) => ::serde_json::to_value(event),
            Event::LocalDomainJoined(event) => ::serde_json::to_value(event),
            Event::TeamMade(event) => ::serde_json::to_value(event),
            Event::TeamMemberAdded(event) => ::serde_json::to_value(event),
            Event::TeamMemberRemoved(event) => ::serde_json::to_value(event),
            Event::TeamRemoved(event) => ::serde_json::to_value(event),
            Event::TeamRenamed(event) => ::serde_json::to_value(event),
            Event::FirstKeySigned(event) => ::serde_json::to_value(event),
            Event::V4LocalDomainMade(event) => ::serde_json::to_value(event),
            Event::V4LocalOwnerKeyRegistered(event) => ::serde_json::to_value(event),
            Event::V4LocalOwnerKeyRevoked(event) => ::serde_json::to_value(event),
            Event::V4MemberKeyRegistered(event) => ::serde_json::to_value(event),
            Event::V4MemberKeyRevoked(event) => ::serde_json::to_value(event),
            Event::PlainKeyPolicyChanged(event) => ::serde_json::to_value(event),
            Event::V4RoleGranted(event) => ::serde_json::to_value(event),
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
            "v1.FirstRoleRegistered" => {
                ::serde_json::from_value(args)
                    .map(Event::FirstRoleRegistered)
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
            "v1.HourlyHeadWritten" => {
                ::serde_json::from_value(args)
                    .map(Event::HourlyHeadWritten)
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
            "v2.LocalDomainMade" => {
                ::serde_json::from_value(args)
                    .map(Event::LocalDomainMade)
                    .map_err(|_| unread())
            }
            "v2.LocalOwnerKeyRegistered" => {
                ::serde_json::from_value(args)
                    .map(Event::LocalOwnerKeyRegistered)
                    .map_err(|_| unread())
            }
            "v2.LocalOwnerKeyRevoked" => {
                ::serde_json::from_value(args)
                    .map(Event::LocalOwnerKeyRevoked)
                    .map_err(|_| unread())
            }
            "v2.MachineKeyRegistered" => {
                ::serde_json::from_value(args)
                    .map(Event::MachineKeyRegistered)
                    .map_err(|_| unread())
            }
            "v2.MachineKeyRevoked" => {
                ::serde_json::from_value(args)
                    .map(Event::MachineKeyRevoked)
                    .map_err(|_| unread())
            }
            "v3.DriveAccessGranted" => {
                ::serde_json::from_value(args)
                    .map(Event::DriveAccessGranted)
                    .map_err(|_| unread())
            }
            "v3.DriveAccessRemoved" => {
                ::serde_json::from_value(args)
                    .map(Event::DriveAccessRemoved)
                    .map_err(|_| unread())
            }
            "v3.DriveRetired" => {
                ::serde_json::from_value(args)
                    .map(Event::DriveRetired)
                    .map_err(|_| unread())
            }
            "v3.DriveRetirementAsked" => {
                ::serde_json::from_value(args)
                    .map(Event::DriveRetirementAsked)
                    .map_err(|_| unread())
            }
            "v3.HostKeyRegistered" => {
                ::serde_json::from_value(args)
                    .map(Event::V3HostKeyRegistered)
                    .map_err(|_| unread())
            }
            "v3.LocalDomainJoined" => {
                ::serde_json::from_value(args)
                    .map(Event::LocalDomainJoined)
                    .map_err(|_| unread())
            }
            "v3.TeamMade" => {
                ::serde_json::from_value(args).map(Event::TeamMade).map_err(|_| unread())
            }
            "v3.TeamMemberAdded" => {
                ::serde_json::from_value(args)
                    .map(Event::TeamMemberAdded)
                    .map_err(|_| unread())
            }
            "v3.TeamMemberRemoved" => {
                ::serde_json::from_value(args)
                    .map(Event::TeamMemberRemoved)
                    .map_err(|_| unread())
            }
            "v3.TeamRemoved" => {
                ::serde_json::from_value(args)
                    .map(Event::TeamRemoved)
                    .map_err(|_| unread())
            }
            "v3.TeamRenamed" => {
                ::serde_json::from_value(args)
                    .map(Event::TeamRenamed)
                    .map_err(|_| unread())
            }
            "v4.FirstKeySigned" => {
                ::serde_json::from_value(args)
                    .map(Event::FirstKeySigned)
                    .map_err(|_| unread())
            }
            "v4.LocalDomainMade" => {
                ::serde_json::from_value(args)
                    .map(Event::V4LocalDomainMade)
                    .map_err(|_| unread())
            }
            "v4.LocalOwnerKeyRegistered" => {
                ::serde_json::from_value(args)
                    .map(Event::V4LocalOwnerKeyRegistered)
                    .map_err(|_| unread())
            }
            "v4.LocalOwnerKeyRevoked" => {
                ::serde_json::from_value(args)
                    .map(Event::V4LocalOwnerKeyRevoked)
                    .map_err(|_| unread())
            }
            "v4.MemberKeyRegistered" => {
                ::serde_json::from_value(args)
                    .map(Event::V4MemberKeyRegistered)
                    .map_err(|_| unread())
            }
            "v4.MemberKeyRevoked" => {
                ::serde_json::from_value(args)
                    .map(Event::V4MemberKeyRevoked)
                    .map_err(|_| unread())
            }
            "v4.PlainKeyPolicyChanged" => {
                ::serde_json::from_value(args)
                    .map(Event::PlainKeyPolicyChanged)
                    .map_err(|_| unread())
            }
            "v4.RoleGranted" => {
                ::serde_json::from_value(args)
                    .map(Event::V4RoleGranted)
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
            Event::DriveStarted(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::FirstKeyRegistered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::FirstRoleRegistered(event) => {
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
            Event::HourlyHeadWritten(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::MemberKeyRegistered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::MemberKeyRevoked(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::RoleGranted(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::RoleRemoved(event) => {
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
            Event::V3HostKeyRegistered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::LocalDomainJoined(event) => {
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
            Event::FirstKeySigned(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V4LocalDomainMade(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V4LocalOwnerKeyRegistered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V4LocalOwnerKeyRevoked(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V4MemberKeyRegistered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V4MemberKeyRevoked(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::PlainKeyPolicyChanged(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::V4RoleGranted(event) => {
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
