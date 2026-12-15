// Written by `weir schema gen` from version 3 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///An event's digest: `sha256:` and the lowercase hex of its entry's leaf in the ledger's tree, which every copy of the ledger computes alike: a team event's.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Digest(pub ::std::string::String);
impl ::std::ops::Deref for Digest {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Digest> for ::std::string::String {
    fn from(value: Digest) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Digest {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A member, by the id the cloud minted for them: mbr- and a UUID in lower case.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Member(pub ::std::string::String);
impl ::std::ops::Deref for Member {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Member> for ::std::string::String {
    fn from(value: Member) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Member {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A person's signature: an armored `sshsig`, as `ssh-keygen -Y sign` writes it, each line of base64 at most 76 characters, at most 4,096 characters in all.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Sshsig(pub ::std::string::String);
impl ::std::ops::Deref for Sshsig {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Sshsig> for ::std::string::String {
    fn from(value: Sshsig) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Sshsig {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A team, by the id its make's signer minted for it: team- and a UUID in lower case.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Team(pub ::std::string::String);
impl ::std::ops::Deref for Team {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Team> for ::std::string::String {
    fn from(value: Team) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Team {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///What a team does, in one line: up to 200 characters with no character below U+0020 and no U+007F, or empty.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct TeamDescription(pub ::std::string::String);
impl ::std::ops::Deref for TeamDescription {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<TeamDescription> for ::std::string::String {
    fn from(value: TeamDescription) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for TeamDescription {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A team made in the account's ledger, which the ledger's object writes at the asking of a member whose role in the ledger changes teams, after it checks the entry, and no client pushes: the team, by an id its signer minted, its name and its description, the member who signed it, the signer's signature, and when it was written. It opens the team's chain of events. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v3.TeamMade")]
#[serde(deny_unknown_fields)]
pub struct TeamMade {
    ///When the make was written.
    pub at: ::std::string::String,
    ///The member who signed it: a member whose role in the ledger changes teams.
    pub by: Member,
    ///What the team does, or empty.
    pub description: TeamDescription,
    ///The team's name, which a file writes after `@`.
    pub name: TeamName,
    ///The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `team-made`, the domain's digest, the team, the name, the description and `by`.
    pub signature: Sshsig,
    ///The team, by the id its signer minted for it.
    pub team: Team,
}
///A member added to a team in the account's ledger, which the ledger's object writes at the asking of a member whose role in the ledger changes teams, after it checks the entry, and no client pushes: the team, the member it adds, who holds a role in the ledger, the member who signed it, the digest of the team's previous event, the signer's signature, and when it was written. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v3.TeamMemberAdded")]
#[serde(deny_unknown_fields)]
pub struct TeamMemberAdded {
    ///When the addition was written.
    pub at: ::std::string::String,
    ///The member who signed it: a member whose role in the ledger changes teams.
    pub by: Member,
    ///The member it adds to the team, who holds a role in the ledger.
    pub member: Member,
    ///The digest of the team's previous event, the leaf of its entry: the place in the team's chain of events the entry was signed for.
    pub previous: Digest,
    ///The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `team-member-added`, the domain's digest, the team, the member, `previous` and `by`.
    pub signature: Sshsig,
    ///The team, by the id its make names.
    pub team: Team,
}
///A member taken off a team in the account's ledger, which the ledger's object writes at the asking of a member whose role in the ledger changes teams, after it checks the entry, and no client pushes: the team, the member it takes off, the member who signed it, the digest of the team's previous event, the signer's signature, and when it was written. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v3.TeamMemberRemoved")]
#[serde(deny_unknown_fields)]
pub struct TeamMemberRemoved {
    ///When the removal was written.
    pub at: ::std::string::String,
    ///The member who signed it: a member whose role in the ledger changes teams.
    pub by: Member,
    ///The member it takes off the team.
    pub member: Member,
    ///The digest of the team's previous event, the leaf of its entry: the place in the team's chain of events the entry was signed for.
    pub previous: Digest,
    ///The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `team-member-removed`, the domain's digest, the team, the member, `previous` and `by`.
    pub signature: Sshsig,
    ///The team, by the id its make names.
    pub team: Team,
}
///A team's name, one word unique among the Account's standing teams, which a file writes after `@`: a lowercase letter and then up to 47 lowercase letters, digits or hyphens.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct TeamName(pub ::std::string::String);
impl ::std::ops::Deref for TeamName {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<TeamName> for ::std::string::String {
    fn from(value: TeamName) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for TeamName {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A team removed from the account's ledger, which the ledger's object writes at the asking of a member whose role in the ledger changes teams, after it checks the entry, and no client pushes: the team, the member who signed it, the digest of the team's previous event, the signer's signature, and when it was written. A removed team stands no more and holds no member, and its name is free for another team. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v3.TeamRemoved")]
#[serde(deny_unknown_fields)]
pub struct TeamRemoved {
    ///When the removal was written.
    pub at: ::std::string::String,
    ///The member who signed it: a member whose role in the ledger changes teams.
    pub by: Member,
    ///The digest of the team's previous event, the leaf of its entry: the place in the team's chain of events the entry was signed for.
    pub previous: Digest,
    ///The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `team-removed`, the domain's digest, the team, `previous` and `by`.
    pub signature: Sshsig,
    ///The team, by the id its make names.
    pub team: Team,
}
///A team's name and description changed in the account's ledger, which the ledger's object writes at the asking of a member whose role in the ledger changes teams, after it checks the entry, and no client pushes: the team, its new name and its new description, the member who signed it, the digest of the team's previous event, the signer's signature, and when it was written. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v3.TeamRenamed")]
#[serde(deny_unknown_fields)]
pub struct TeamRenamed {
    ///When the rename was written.
    pub at: ::std::string::String,
    ///The member who signed it: a member whose role in the ledger changes teams.
    pub by: Member,
    ///The team's new description, or empty.
    pub description: TeamDescription,
    ///The team's new name, which a file writes after `@`.
    pub name: TeamName,
    ///The digest of the team's previous event, the leaf of its entry: the place in the team's chain of events the entry was signed for.
    pub previous: Digest,
    ///The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `team-renamed`, the domain's digest, the team, the name, the description, `previous` and `by`.
    pub signature: Sshsig,
    ///The team, by the id its make names.
    pub team: Team,
}
impl ::livestore_schema::SchemaType for Digest {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Member {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Sshsig {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Team {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for TeamDescription {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for TeamName {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 3,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 3's events share: a team event's digest, an armored `sshsig` and a member, as version 1 defines the two, and a team, a team's name and a team's description, `team`, `team_name` and `team_description`, of a team's events. The examples are of the account's domain, `sha256:b79633cacba3e9fba12465963784d2b9013a8d95c14ab79dc3334b3b556ba6ef`, version 1's examples' domain, whose member `mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b` signs each of a team's events: a make, a rename, an addition of a member, a removal of that member and a removal of the team, in that order of one team's chain. Each signature is over its message in the namespace `timber-grant`, built from the event's fields and the domain's digest, by a key made in software and signed as a security key signs, whose private half was not kept.\",\n  \"$defs\": {\n    \"digest\": {\n      \"description\": \"An event's digest: `sha256:` and the lowercase hex of its entry's leaf in the ledger's tree, which every copy of the ledger computes alike: a team event's.\",\n      \"type\": \"string\",\n      \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n    },\n    \"sshsig\": {\n      \"description\": \"A person's signature: an armored `sshsig`, as `ssh-keygen -Y sign` writes it, each line of base64 at most 76 characters, at most 4,096 characters in all.\",\n      \"type\": \"string\",\n      \"maxLength\": 4096,\n      \"pattern\": \"^-----BEGIN SSH SIGNATURE-----\\n(?:[A-Za-z0-9+/=]{1,76}\\n)+-----END SSH SIGNATURE-----\\n?$\"\n    },\n    \"member\": {\n      \"description\": \"A member, by the id the cloud minted for them: mbr- and a UUID in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^mbr-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$\"\n    },\n    \"team\": {\n      \"description\": \"A team, by the id its make's signer minted for it: team- and a UUID in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^team-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$\"\n    },\n    \"team_name\": {\n      \"description\": \"A team's name, one word unique among the Account's standing teams, which a file writes after `@`: a lowercase letter and then up to 47 lowercase letters, digits or hyphens.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[a-z][a-z0-9-]{0,47}$\"\n    },\n    \"team_description\": {\n      \"description\": \"What a team does, in one line: up to 200 characters with no character below U+0020 and no U+007F, or empty.\",\n      \"type\": \"string\",\n      \"maxLength\": 200,\n      \"pattern\": \"^[^\\\\x00-\\\\x1f\\\\x7f]*$\"\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "TeamMade",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A team made\",\n  \"description\": \"A team made in the account's ledger, which the ledger's object writes at the asking of a member whose role in the ledger changes teams, after it checks the entry, and no client pushes: the team, by an id its signer minted, its name and its description, the member who signed it, the signer's signature, and when it was written. It opens the team's chain of events. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"boomdrive.teams.change\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"team\",\n    \"name\",\n    \"description\",\n    \"by\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"team\": {\n      \"description\": \"The team, by the id its signer minted for it.\",\n      \"$ref\": \"shared.schema.json#/$defs/team\"\n    },\n    \"name\": {\n      \"description\": \"The team's name, which a file writes after `@`.\",\n      \"$ref\": \"shared.schema.json#/$defs/team_name\"\n    },\n    \"description\": {\n      \"description\": \"What the team does, or empty.\",\n      \"$ref\": \"shared.schema.json#/$defs/team_description\"\n    },\n    \"by\": {\n      \"description\": \"The member who signed it: a member whose role in the ledger changes teams.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `team-made`, the domain's digest, the team, the name, the description and `by`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the make was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"team\": \"team-4c2a9e71-0b3d-4f58-9a6e-2d17c8b5f304\",\n      \"name\": \"release\",\n      \"description\": \"Ships each release\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgemlooD\\nkS8DlzhCrFmjEMMeFq2dgiSuoqZz9wQcy/XnYAAAAEc3NoOgAAAAx0aW1iZXItZ3JhbnQA\\nAAAAAAAABnNoYTUxMgAAAGcAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAABAlz\\n+7igNRIJU8QMFMQLpNF9L4YALw/aHmthuuXVtnXw0XUC6kru7Tyi+FheV1wATHPtzpwZef\\nGBKDWwZsCA20BgEAAAAB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T09:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "TeamMemberAdded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A team's member added\",\n  \"description\": \"A member added to a team in the account's ledger, which the ledger's object writes at the asking of a member whose role in the ledger changes teams, after it checks the entry, and no client pushes: the team, the member it adds, who holds a role in the ledger, the member who signed it, the digest of the team's previous event, the signer's signature, and when it was written. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"boomdrive.teams.change\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"team\",\n    \"member\",\n    \"previous\",\n    \"by\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"team\": {\n      \"description\": \"The team, by the id its make names.\",\n      \"$ref\": \"shared.schema.json#/$defs/team\"\n    },\n    \"member\": {\n      \"description\": \"The member it adds to the team, who holds a role in the ledger.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the team's previous event, the leaf of its entry: the place in the team's chain of events the entry was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"by\": {\n      \"description\": \"The member who signed it: a member whose role in the ledger changes teams.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `team-member-added`, the domain's digest, the team, the member, `previous` and `by`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the addition was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"team\": \"team-4c2a9e71-0b3d-4f58-9a6e-2d17c8b5f304\",\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"previous\": \"sha256:84480e7b4dfc3c37c40f8e8f6db4daff6f0793af58938bd5cb9ee6289c346e2c\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgemlooD\\nkS8DlzhCrFmjEMMeFq2dgiSuoqZz9wQcy/XnYAAAAEc3NoOgAAAAx0aW1iZXItZ3JhbnQA\\nAAAAAAAABnNoYTUxMgAAAGcAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAABA14\\n+L71SVnKIHcMQgDgO6oGaVk+yZTiGaAmqJvJU7bS28LRQQnR6ODsZuTrxbzHdND1ltQ9Vr\\nvRuAYbktfaPiAwEAAAAB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T11:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "TeamMemberRemoved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A team's member removed\",\n  \"description\": \"A member taken off a team in the account's ledger, which the ledger's object writes at the asking of a member whose role in the ledger changes teams, after it checks the entry, and no client pushes: the team, the member it takes off, the member who signed it, the digest of the team's previous event, the signer's signature, and when it was written. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"boomdrive.teams.change\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"team\",\n    \"member\",\n    \"previous\",\n    \"by\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"team\": {\n      \"description\": \"The team, by the id its make names.\",\n      \"$ref\": \"shared.schema.json#/$defs/team\"\n    },\n    \"member\": {\n      \"description\": \"The member it takes off the team.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the team's previous event, the leaf of its entry: the place in the team's chain of events the entry was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"by\": {\n      \"description\": \"The member who signed it: a member whose role in the ledger changes teams.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `team-member-removed`, the domain's digest, the team, the member, `previous` and `by`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the removal was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"team\": \"team-4c2a9e71-0b3d-4f58-9a6e-2d17c8b5f304\",\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"previous\": \"sha256:6d3dda2a10b853b2c0df938e15781936e7a9d858b7935f79a1dd258386929360\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgemlooD\\nkS8DlzhCrFmjEMMeFq2dgiSuoqZz9wQcy/XnYAAAAEc3NoOgAAAAx0aW1iZXItZ3JhbnQA\\nAAAAAAAABnNoYTUxMgAAAGcAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAABAcC\\nHb4R3FfTltp46ZNAM7O1vjsC6JJyiylolGaABnNARIFd/4efBVDuEtuVZHr0c7tnqhcMGZ\\nuyO8Gq3mptMCDQEAAAAB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T12:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "TeamRemoved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A team removed\",\n  \"description\": \"A team removed from the account's ledger, which the ledger's object writes at the asking of a member whose role in the ledger changes teams, after it checks the entry, and no client pushes: the team, the member who signed it, the digest of the team's previous event, the signer's signature, and when it was written. A removed team stands no more and holds no member, and its name is free for another team. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"boomdrive.teams.change\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"team\",\n    \"previous\",\n    \"by\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"team\": {\n      \"description\": \"The team, by the id its make names.\",\n      \"$ref\": \"shared.schema.json#/$defs/team\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the team's previous event, the leaf of its entry: the place in the team's chain of events the entry was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"by\": {\n      \"description\": \"The member who signed it: a member whose role in the ledger changes teams.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `team-removed`, the domain's digest, the team, `previous` and `by`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the removal was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"team\": \"team-4c2a9e71-0b3d-4f58-9a6e-2d17c8b5f304\",\n      \"previous\": \"sha256:38883b98aff9e0d47ab623ead2c4fe6ad30d34fc29571ec973636bcfa8aba56e\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgemlooD\\nkS8DlzhCrFmjEMMeFq2dgiSuoqZz9wQcy/XnYAAAAEc3NoOgAAAAx0aW1iZXItZ3JhbnQA\\nAAAAAAAABnNoYTUxMgAAAGcAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAABAtX\\niPjjcAucIg1DuTywBwtVTRGk4f2BDOyz2aFt9FkYG5Lrv5xfaLdEI8HIfGaiAlrSAjzygK\\njFoAnB+DCjyyCgEAAAAB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T13:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "TeamRenamed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A team renamed\",\n  \"description\": \"A team's name and description changed in the account's ledger, which the ledger's object writes at the asking of a member whose role in the ledger changes teams, after it checks the entry, and no client pushes: the team, its new name and its new description, the member who signed it, the digest of the team's previous event, the signer's signature, and when it was written. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"boomdrive.teams.change\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"team\",\n    \"name\",\n    \"description\",\n    \"previous\",\n    \"by\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"team\": {\n      \"description\": \"The team, by the id its make names.\",\n      \"$ref\": \"shared.schema.json#/$defs/team\"\n    },\n    \"name\": {\n      \"description\": \"The team's new name, which a file writes after `@`.\",\n      \"$ref\": \"shared.schema.json#/$defs/team_name\"\n    },\n    \"description\": {\n      \"description\": \"The team's new description, or empty.\",\n      \"$ref\": \"shared.schema.json#/$defs/team_description\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the team's previous event, the leaf of its entry: the place in the team's chain of events the entry was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"by\": {\n      \"description\": \"The member who signed it: a member whose role in the ledger changes teams.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `team-renamed`, the domain's digest, the team, the name, the description, `previous` and `by`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the rename was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"team\": \"team-4c2a9e71-0b3d-4f58-9a6e-2d17c8b5f304\",\n      \"name\": \"shipping\",\n      \"description\": \"Ships each release and its notes\",\n      \"previous\": \"sha256:18e9afbd6f4b0ffcda43a083e0ae16aa03332fea41d025fe3b129087f4e1a5eb\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgemlooD\\nkS8DlzhCrFmjEMMeFq2dgiSuoqZz9wQcy/XnYAAAAEc3NoOgAAAAx0aW1iZXItZ3JhbnQA\\nAAAAAAAABnNoYTUxMgAAAGcAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAABAlX\\nPLVMV7eDgXbD6DdiWHHC9TRMUvgmC4e4YT1FWrOPow4Mg2MapNHo8jwC3U/ygwKxJN2qWI\\n/1vOrhFETudcBwEAAAAB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T10:00:00Z\"\n    }\n  ]\n}\n",
        ),
    ],
};
