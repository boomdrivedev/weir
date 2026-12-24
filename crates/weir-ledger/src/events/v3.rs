// Written by `weir schema gen` from version 3 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///An attach code, by its id: a UUID in lower case.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Code(pub ::std::string::String);
impl ::std::ops::Deref for Code {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Code> for ::std::string::String {
    fn from(value: Code) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Code {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///An event's digest: `sha256:` and the lowercase hex of its entry's leaf in the ledger's tree, which every copy of the ledger computes alike: a team event's, a drive access event's, a drive retirement's ask's, or a local domain's first entry's or last entry's in the domain's own ledger.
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
///A drive, by its id as `v1.DriveStarted` names it: a UUID in lower case.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Drive(pub ::std::string::String);
impl ::std::ops::Deref for Drive {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Drive> for ::std::string::String {
    fn from(value: Drive) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Drive {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A role on one drive given to a member or a team in the account's ledger, or the role of their standing grant on it changed, which the ledger's object writes at the asking of a member whose role in the ledger grants a drive's access, after it checks the entry, and no client pushes: the drive, the member or the team it grants, the role, the member who signed it, the digest of the drive's last access event, absent from the drive's first, the signer's signature, and when it was written. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v3.DriveAccessGranted")]
pub struct DriveAccessGranted {
    ///When the grant was written.
    pub at: ::std::string::String,
    ///The member who signed it: a member whose role in the ledger grants a drive's access.
    pub by: Member,
    ///The drive, by its id as its start names it, which the ledger holds the start of.
    pub drive: Drive,
    ///The digest of the drive's last access event, the leaf of its entry: the place in the drive's chain of access events the entry was signed for. The drive's first access event names none.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub previous: ::std::option::Option<Digest>,
    ///The role it gives on the drive, by its slug: a role the definition holds, and not the one the standing grant to the same member or team holds.
    pub role: Role,
    ///The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `drive-access-granted`, the domain's digest, the drive, `to`, the role, `previous` or an empty line for the drive's first, and `by`.
    pub signature: Sshsig,
    ///The member or the team it grants: a member who holds a role in the ledger, or a standing team.
    pub to: Grantee,
}
///A member's or a team's standing grant on one drive ended in the account's ledger, which the ledger's object writes at the asking of a member whose role in the ledger grants a drive's access, after it checks the entry, and no client pushes: the drive, the member or the team whose grant it ends, the member who signed it, the digest of the drive's last access event, the signer's signature, and when it was written. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v3.DriveAccessRemoved")]
pub struct DriveAccessRemoved {
    ///When the removal was written.
    pub at: ::std::string::String,
    ///The member who signed it: a member whose role in the ledger grants a drive's access.
    pub by: Member,
    ///The drive, by its id as its start names it, which the ledger holds the start of.
    pub drive: Drive,
    ///The digest of the drive's last access event, the leaf of its entry: the place in the drive's chain of access events the entry was signed for.
    pub previous: Digest,
    ///The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `drive-access-removed`, the domain's digest, the drive, `to`, `previous` and `by`.
    pub signature: Sshsig,
    ///The member or the team whose standing grant on the drive it ends.
    pub to: Grantee,
}
///A drive retired in the account's ledger by a member's signed answer to the question of its retirement, which the ledger's object writes at the asking of a member whose role in the ledger retires a drive, after it checks the entry, and no client pushes: the drive, the question it answers, the digest of the leaf of that question's ask, the member who signed it, the signer's signature, and when it was written. The signature is in `timber-claim`, over the DSSE encoding of an in-toto statement built from the event's fields and the domain's digest, so every copy checks it again. The ledger's object deletes the drive's key in the transaction that writes it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v3.DriveRetired")]
pub struct DriveRetired {
    ///The digest of the question's ask, the leaf of its entry: the ask the answer was signed for.
    pub asked: Digest,
    ///When the retirement was written.
    pub at: ::std::string::String,
    ///The member who signed it: a member whose role in the ledger retires a drive.
    pub by: Member,
    ///The drive, by its id as its start names it, which the ledger holds the start of.
    pub drive: Drive,
    ///The question it answers, by its id: the drive's question that stands, which its ask named.
    pub question: Question,
    ///The answer, signed by a key that stands for its signer: an `sshsig` in `timber-claim` over `DSSEv1 28 application/vnd.in-toto+json <length> <statement>`, the statement the canonical JSON of an in-toto statement whose subject is the question, by its id and `asked`, whose predicate type is `https://boomdrive.dev/claim/drive-retired/v1`, and whose predicate names `by`, the domain's digest, the drive and the question.
    pub signature: Sshsig,
}
///A question raised in the account's ledger, of whether a drive is retired, which the ledger's object writes at the asking of a member whose role in the ledger retires a drive, after it checks the ask, and no client pushes: the question's id, the drive, the member who asked, and when it was written. It carries no signature: it decides nothing, and only an owner's signed answer to the question, `v3.DriveRetired`, retires the drive.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v3.DriveRetirementAsked")]
pub struct DriveRetirementAsked {
    ///When the ask was written.
    pub at: ::std::string::String,
    ///The member who asked: a member whose role in the ledger retires a drive.
    pub by: Member,
    ///The drive, by its id as its start names it, which the ledger holds the start of and has not retired.
    pub drive: Drive,
    ///The question, by the id its asker minted for it, a UUID of version 7, which sorts by the time it was asked.
    pub question: Question,
}
///Whom a drive's access names: a member, by the id the cloud minted for them, mbr- and a UUID in lower case, or a team, by the id its make's signer minted for it, team- and a UUID in lower case. The prefix says which.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Grantee(pub ::std::string::String);
impl ::std::ops::Deref for Grantee {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Grantee> for ::std::string::String {
    fn from(value: Grantee) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Grantee {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A host, by its id as the cloud names it: hst- and 32 hexadecimal digits in lower case.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Host(pub ::std::string::String);
impl ::std::ops::Deref for Host {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Host> for ::std::string::String {
    fn from(value: Host) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Host {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A host's Ed25519 key as OpenSSH writes it: `ssh-ed25519`, a space, and the base64 of the key type and the key's 32 bytes.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct HostKey(pub ::std::string::String);
impl ::std::ops::Deref for HostKey {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<HostKey> for ::std::string::String {
    fn from(value: HostKey) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for HostKey {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A host's key in the account's ledger, which the ledger's object writes for its Account at the host's attach, or at the host's next connection or sync where the ledger holds no signed registration of it, and no client pushes: the host, its key in OpenSSH's form, the attach code that vouches for it, the member who took that code where the Account recorded one, the digest of the host's previous key event, but for its first, the host's own signature of one call by that key, and when it was written. No machine's name is in it. Every copy checks the signature again from the entry alone, over its call's context rebuilt from `signed` and the key.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v3.HostKeyRegistered")]
pub struct HostKeyRegistered {
    ///When the registration was written.
    pub at: ::std::string::String,
    ///The member who took the attach code, as the Account recorded it; absent where the Account recorded no member of the code.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub by: ::std::option::Option<Member>,
    ///The attach code the host took, by its id, as the host's row names it.
    pub code: Code,
    ///The host whose key it is, the id its key gives it.
    pub host: Host,
    ///The host's Ed25519 key in OpenSSH's form, which `signed` verifies under.
    pub key: HostKey,
    ///The digest of the host's previous key event, the leaf of its entry, whichever version wrote it; absent from the host's first registration.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub previous: ::std::option::Option<Digest>,
    ///The host's signature, by this key, of one call: its attach, or the connection or sync that carried it into the ledger, with the fields that call's context binds.
    pub signed: Signed,
}
///A local trust domain's join to the account, which the ledger's object writes for the host that carried the domain's ledger whole, after it checks the entry, and no client pushes: the local domain, by its digest, the last head of the domain's ledger, the member the domain's owner maps to, a signature by a key that stands for the domain's owner at that head, a countersignature by a key that stands for the member in the account's ledger, and when it was written. The cloud keeps the domain's ledger frozen at that head, so that an act signed before the join is checked against it. Each signature is in `timber-key`, over a message of the event's fields and a kind of its own, so every copy checks it again and neither counts for the other.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v3.LocalDomainJoined")]
pub struct LocalDomainJoined {
    ///When the join was written.
    pub at: ::std::string::String,
    ///The join, countersigned by a key that stands for the member in the account's ledger: an `sshsig` in `timber-key` over the lines `timber-key/1`, `member-joined`, the account's domain's digest, the local domain, `size`, `head` and `member`.
    pub countersignature: Sshsig,
    ///The local domain, by its digest: the leaf of its ledger's first entry, a `v2.LocalDomainMade`, which is its owner's id.
    pub domain: Digest,
    ///The digest of that entry, the leaf of the entry `size` numbers, at which the domain's ledger is frozen.
    pub head: Digest,
    ///The member the domain's owner maps to: a member whose role in the ledger attaches hosts, and who countersigned the join.
    pub member: Member,
    ///The join, signed by a key that stands for the domain's owner at its head: an `sshsig` in `timber-key` over the lines `timber-key/1`, `domain-joined`, the account's domain's digest, the local domain, `size`, `head` and `member`.
    pub signature: Sshsig,
    ///The number of the last entry of the domain's ledger: the head the join was signed at.
    pub size: Size,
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
///A statement's nonce: its 16 bytes in base64url with no padding, as the statement's header carried it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Nonce(pub ::std::string::String);
impl ::std::ops::Deref for Nonce {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Nonce> for ::std::string::String {
    fn from(value: Nonce) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Nonce {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The cloud's origin that a host's signature binds: a URL's scheme, `://` and host, with its port only where it is not the scheme's, in lower case and with no path.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Origin(pub ::std::string::String);
impl ::std::ops::Deref for Origin {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Origin> for ::std::string::String {
    fn from(value: Origin) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Origin {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A question of a drive's retirement, by the id its asker minted for it: a UUID of version 7 in lower case, as flume names a question, which sorts by the time it was asked.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Question(pub ::std::string::String);
impl ::std::ops::Deref for Question {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Question> for ::std::string::String {
    fn from(value: Question) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Question {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A role, by its slug as the roles' definition names it and `v1.RoleGranted` names it: a lowercase letter and then up to 47 lowercase letters, digits or hyphens. The ledger's object takes only a role that the definition holds.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Role(pub ::std::string::String);
impl ::std::ops::Deref for Role {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Role> for ::std::string::String {
    fn from(value: Role) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Role {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A host's Ed25519 signature: its 64 bytes in base64url with no padding, as the protocol writes it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Signature(pub ::std::string::String);
impl ::std::ops::Deref for Signature {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Signature> for ::std::string::String {
    fn from(value: Signature) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Signature {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A host's signature of one call by its key, and what that call's context binds beside the key, from which every copy rebuilds the bytes it signed: `boomdrive.v1` and the call's name, then each field after a NUL byte.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "call")]
pub enum Signed {
    ///The host's attach: its context is `boomdrive.v1 attach`, the origin, the code's digest and the key's 32 bytes.
    #[serde(rename = "attach")]
    Attach {
        ///The attach code's digest: `sha256:` and the lowercase hex of the SHA-256 of the code's bytes as its bearer carried them.
        digest: ::std::string::String,
        origin: Origin,
        signature: Signature,
    },
    ///The host's connection of `flume host`: its context is `boomdrive.v1 connect`, the origin, the key's 32 bytes, the time's digits and the nonce's 16 bytes.
    #[serde(rename = "connect")]
    Connect { nonce: Nonce, origin: Origin, signature: Signature, time: Time },
    ///The host's ask of a sync token: its context is `boomdrive.v1 sync`, the origin, the key's 32 bytes, the time's digits, the nonce's 16 bytes and the store's id.
    #[serde(rename = "sync")]
    Sync {
        nonce: Nonce,
        origin: Origin,
        signature: Signature,
        store: Store,
        time: Time,
    },
}
///The size of the ledger that a signer read: the number of its last entry, at least 1.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Size(pub i64);
impl ::std::ops::Deref for Size {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<Size> for i64 {
    fn from(value: Size) -> Self {
        value.0
    }
}
impl ::std::convert::From<i64> for Size {
    fn from(value: i64) -> Self {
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
///The store that a sync's statement opens, by its id: a store's name, an underscore and a drive's or an account's id.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Store(pub ::std::string::String);
impl ::std::ops::Deref for Store {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Store> for ::std::string::String {
    fn from(value: Store) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Store {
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
///The statement's time, in seconds since the epoch, as the digits its header carried.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Time(pub ::std::string::String);
impl ::std::ops::Deref for Time {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Time> for ::std::string::String {
    fn from(value: Time) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Time {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::livestore_schema::SchemaType for Code {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Digest {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Drive {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Grantee {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Host {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for HostKey {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Member {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Nonce {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Origin {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Question {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Role {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Signature {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Signed {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("call", ::livestore_schema::value_schema::literal("attach")),
                (
                    "digest",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
                ("origin", <Origin as ::livestore_schema::SchemaType>::schema()),
                ("signature", <Signature as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("call", ::livestore_schema::value_schema::literal("connect")),
                ("nonce", <Nonce as ::livestore_schema::SchemaType>::schema()),
                ("origin", <Origin as ::livestore_schema::SchemaType>::schema()),
                ("signature", <Signature as ::livestore_schema::SchemaType>::schema()),
                ("time", <Time as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("call", ::livestore_schema::value_schema::literal("sync")),
                ("nonce", <Nonce as ::livestore_schema::SchemaType>::schema()),
                ("origin", <Origin as ::livestore_schema::SchemaType>::schema()),
                ("signature", <Signature as ::livestore_schema::SchemaType>::schema()),
                ("store", <Store as ::livestore_schema::SchemaType>::schema()),
                ("time", <Time as ::livestore_schema::SchemaType>::schema()),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for Size {
    fn schema() -> ::livestore_schema::ValueSchema {
        <i64 as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Sshsig {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Store {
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
impl ::livestore_schema::SchemaType for Time {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 3,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 3's events share: an event's digest, an armored `sshsig` and a member, as version 1 defines them, of a team's events, a drive's access events, a drive's retirement events and a local domain's join; a team, a team's name and a team's description, `team`, `team_name` and `team_description`, of a team's events; a drive, a role and a grantee, `drive`, `role` and `grantee`, of a drive's access events; a question, `question`, of a drive's retirement events; and the size of a ledger, as version 2 defines it, of a local domain's join. The examples are of the account's domain, `sha256:b79633cacba3e9fba12465963784d2b9013a8d95c14ab79dc3334b3b556ba6ef`, version 1's examples' domain, whose member `mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b` signs each of a team's events: a make, a rename, an addition of a member, a removal of that member and a removal of the team, in that order of one team's chain; and each of a drive's access events, the drive access examples: a first grant of `member` to that team on the drive of `v1.DriveStarted`'s first example, a grant of `operator` to the member of the role events' examples after it, a change of that member's role to `reviewer`, and a removal of the team's grant, in that order of one drive's chain. Each signature is over its message in the namespace `timber-grant`, built from the event's fields and the domain's digest, by a key made in software and signed as a security key signs, whose private half was not kept: the team events' by one key, and the drive access events' by another, which a script outside the tree made and did not keep. The retirement examples are an ask of the drive of `v1.DriveStarted`'s first example by that member, and its answer, which that member signs: the answer's signature is over the DSSE encoding of its in-toto statement, built from its fields and the domain's digest, in the namespace `timber-claim`, by a third key in software, signed as a security key signs, which a script outside the tree made and whose private half it did not keep. The join's example maps the local domain `sha256:10814bfd875ee988a849931b6e4195e32f6731533141d1a309b899546e720959`, the leaf of its first entry and its owner's id, at its ledger's head of size 1, to that member of the account's domain: its owner's security key signs it and the member's security key countersigns it, each over its message in the namespace `timber-key`, built from the event's fields and the account's domain's digest, by keys made in software and signed as a security key signs, whose private halves were not kept. A host's signed key registration's host, host's key and attach code are as version 1 defines them, and its `signed` is one of three calls, an attach, a connection or a sync, each with the fields its context binds. Its examples are signed by RFC 8032's first test key, whose private half the RFC publishes and whose public half version 1's examples of a host's key name: an attach at `https://app.boomdrive.dev`, over the digest of a code whose secret was not kept, naming no previous key event and naming the member; a connection, naming as its previous key event the leaf that version 1's examples give the host's first registration, and no member; and a sync of `ledger_0f8fad5b-d9cb-469f-a165-70867728950e`, naming the member. The bytes of each example's context are committed beside the test that rebuilds them.\",\n  \"$defs\": {\n    \"digest\": {\n      \"description\": \"An event's digest: `sha256:` and the lowercase hex of its entry's leaf in the ledger's tree, which every copy of the ledger computes alike: a team event's, a drive access event's, a drive retirement's ask's, or a local domain's first entry's or last entry's in the domain's own ledger.\",\n      \"type\": \"string\",\n      \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n    },\n    \"sshsig\": {\n      \"description\": \"A person's signature: an armored `sshsig`, as `ssh-keygen -Y sign` writes it, each line of base64 at most 76 characters, at most 4,096 characters in all.\",\n      \"type\": \"string\",\n      \"maxLength\": 4096,\n      \"pattern\": \"^-----BEGIN SSH SIGNATURE-----\\n(?:[A-Za-z0-9+/=]{1,76}\\n)+-----END SSH SIGNATURE-----\\n?$\"\n    },\n    \"member\": {\n      \"description\": \"A member, by the id the cloud minted for them: mbr- and a UUID in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^mbr-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$\"\n    },\n    \"size\": {\n      \"description\": \"The size of the ledger that a signer read: the number of its last entry, at least 1.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"team\": {\n      \"description\": \"A team, by the id its make's signer minted for it: team- and a UUID in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^team-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$\"\n    },\n    \"team_name\": {\n      \"description\": \"A team's name, one word unique among the Account's standing teams, which a file writes after `@`: a lowercase letter and then up to 47 lowercase letters, digits or hyphens.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[a-z][a-z0-9-]{0,47}$\"\n    },\n    \"team_description\": {\n      \"description\": \"What a team does, in one line: up to 200 characters with no character below U+0020 and no U+007F, or empty.\",\n      \"type\": \"string\",\n      \"maxLength\": 200,\n      \"pattern\": \"^[^\\\\x00-\\\\x1f\\\\x7f]*$\"\n    },\n    \"drive\": {\n      \"description\": \"A drive, by its id as `v1.DriveStarted` names it: a UUID in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$\"\n    },\n    \"role\": {\n      \"description\": \"A role, by its slug as the roles' definition names it and `v1.RoleGranted` names it: a lowercase letter and then up to 47 lowercase letters, digits or hyphens. The ledger's object takes only a role that the definition holds.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[a-z][a-z0-9-]{0,47}$\"\n    },\n    \"grantee\": {\n      \"description\": \"Whom a drive's access names: a member, by the id the cloud minted for them, mbr- and a UUID in lower case, or a team, by the id its make's signer minted for it, team- and a UUID in lower case. The prefix says which.\",\n      \"type\": \"string\",\n      \"pattern\": \"^(?:mbr|team)-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$\"\n    },\n    \"question\": {\n      \"description\": \"A question of a drive's retirement, by the id its asker minted for it: a UUID of version 7 in lower case, as flume names a question, which sorts by the time it was asked.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"host\": {\n      \"description\": \"A host, by its id as the cloud names it: hst- and 32 hexadecimal digits in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^hst-[0-9a-f]{32}$\"\n    },\n    \"host_key\": {\n      \"description\": \"A host's Ed25519 key as OpenSSH writes it: `ssh-ed25519`, a space, and the base64 of the key type and the key's 32 bytes.\",\n      \"type\": \"string\",\n      \"pattern\": \"^ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI[A-Za-z0-9+/]{43}$\"\n    },\n    \"code\": {\n      \"description\": \"An attach code, by its id: a UUID in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$\"\n    },\n    \"origin\": {\n      \"description\": \"The cloud's origin that a host's signature binds: a URL's scheme, `://` and host, with its port only where it is not the scheme's, in lower case and with no path.\",\n      \"type\": \"string\",\n      \"maxLength\": 255,\n      \"pattern\": \"^https?://(?:[a-z0-9.-]+|\\\\[[0-9a-f:]+\\\\])(?::[0-9]{1,5})?$\"\n    },\n    \"time\": {\n      \"description\": \"The statement's time, in seconds since the epoch, as the digits its header carried.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9]{1,12}$\"\n    },\n    \"nonce\": {\n      \"description\": \"A statement's nonce: its 16 bytes in base64url with no padding, as the statement's header carried it.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[A-Za-z0-9_-]{21}[AQgw]$\"\n    },\n    \"signature\": {\n      \"description\": \"A host's Ed25519 signature: its 64 bytes in base64url with no padding, as the protocol writes it.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[A-Za-z0-9_-]{85}[AEIMQUYcgkosw048]$\"\n    },\n    \"store\": {\n      \"description\": \"The store that a sync's statement opens, by its id: a store's name, an underscore and a drive's or an account's id.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[a-z][a-z0-9]{0,31}_[A-Za-z0-9_-]{1,128}$\"\n    },\n    \"signed\": {\n      \"description\": \"A host's signature of one call by its key, and what that call's context binds beside the key, from which every copy rebuilds the bytes it signed: `boomdrive.v1` and the call's name, then each field after a NUL byte.\",\n      \"oneOf\": [\n        {\n          \"description\": \"The host's attach: its context is `boomdrive.v1 attach`, the origin, the code's digest and the key's 32 bytes.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\n            \"call\",\n            \"origin\",\n            \"digest\",\n            \"signature\"\n          ],\n          \"properties\": {\n            \"call\": {\n              \"const\": \"attach\"\n            },\n            \"origin\": {\n              \"$ref\": \"#/$defs/origin\"\n            },\n            \"digest\": {\n              \"description\": \"The attach code's digest: `sha256:` and the lowercase hex of the SHA-256 of the code's bytes as its bearer carried them.\",\n              \"type\": \"string\",\n              \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n            },\n            \"signature\": {\n              \"$ref\": \"#/$defs/signature\"\n            }\n          }\n        },\n        {\n          \"description\": \"The host's connection of `flume host`: its context is `boomdrive.v1 connect`, the origin, the key's 32 bytes, the time's digits and the nonce's 16 bytes.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\n            \"call\",\n            \"origin\",\n            \"time\",\n            \"nonce\",\n            \"signature\"\n          ],\n          \"properties\": {\n            \"call\": {\n              \"const\": \"connect\"\n            },\n            \"origin\": {\n              \"$ref\": \"#/$defs/origin\"\n            },\n            \"time\": {\n              \"$ref\": \"#/$defs/time\"\n            },\n            \"nonce\": {\n              \"$ref\": \"#/$defs/nonce\"\n            },\n            \"signature\": {\n              \"$ref\": \"#/$defs/signature\"\n            }\n          }\n        },\n        {\n          \"description\": \"The host's ask of a sync token: its context is `boomdrive.v1 sync`, the origin, the key's 32 bytes, the time's digits, the nonce's 16 bytes and the store's id.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\n            \"call\",\n            \"origin\",\n            \"time\",\n            \"nonce\",\n            \"store\",\n            \"signature\"\n          ],\n          \"properties\": {\n            \"call\": {\n              \"const\": \"sync\"\n            },\n            \"origin\": {\n              \"$ref\": \"#/$defs/origin\"\n            },\n            \"time\": {\n              \"$ref\": \"#/$defs/time\"\n            },\n            \"nonce\": {\n              \"$ref\": \"#/$defs/nonce\"\n            },\n            \"store\": {\n              \"$ref\": \"#/$defs/store\"\n            },\n            \"signature\": {\n              \"$ref\": \"#/$defs/signature\"\n            }\n          }\n        }\n      ]\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "DriveAccessGranted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A drive's access granted\",\n  \"description\": \"A role on one drive given to a member or a team in the account's ledger, or the role of their standing grant on it changed, which the ledger's object writes at the asking of a member whose role in the ledger grants a drive's access, after it checks the entry, and no client pushes: the drive, the member or the team it grants, the role, the member who signed it, the digest of the drive's last access event, absent from the drive's first, the signer's signature, and when it was written. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"boomdrive.access.grant\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"drive\",\n    \"to\",\n    \"role\",\n    \"by\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"drive\": {\n      \"description\": \"The drive, by its id as its start names it, which the ledger holds the start of.\",\n      \"$ref\": \"shared.schema.json#/$defs/drive\"\n    },\n    \"to\": {\n      \"description\": \"The member or the team it grants: a member who holds a role in the ledger, or a standing team.\",\n      \"$ref\": \"shared.schema.json#/$defs/grantee\"\n    },\n    \"role\": {\n      \"description\": \"The role it gives on the drive, by its slug: a role the definition holds, and not the one the standing grant to the same member or team holds.\",\n      \"$ref\": \"shared.schema.json#/$defs/role\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the drive's last access event, the leaf of its entry: the place in the drive's chain of access events the entry was signed for. The drive's first access event names none.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"by\": {\n      \"description\": \"The member who signed it: a member whose role in the ledger grants a drive's access.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `drive-access-granted`, the domain's digest, the drive, `to`, the role, `previous` or an empty line for the drive's first, and `by`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the grant was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"drive\": \"0bc8f58a-dcdf-80a9-974d-71196d4a35ed\",\n      \"to\": \"team-4c2a9e71-0b3d-4f58-9a6e-2d17c8b5f304\",\n      \"role\": \"member\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgXSI5/9\\nrFykLoSJxKAANyafpI9kfjvmwQXol3jL7yZ+sAAAAEc3NoOgAAAAx0aW1iZXItZ3JhbnQA\\nAAAAAAAABnNoYTUxMgAAAGcAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAABAan\\naNJ9XRQL6eTi/cvHu9rYuAjYpNnRwPOnIcVoQFaUZ/8hDEs65azGytM42NVuLd+jdjZNBK\\neULrLG+fi/tCBwEAAAAB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T15:00:00Z\"\n    },\n    {\n      \"drive\": \"0bc8f58a-dcdf-80a9-974d-71196d4a35ed\",\n      \"to\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"role\": \"operator\",\n      \"previous\": \"sha256:17dfebbb0589191e2592d37b80004679cd0aed4f710d35fadc3a697537abc21f\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgXSI5/9\\nrFykLoSJxKAANyafpI9kfjvmwQXol3jL7yZ+sAAAAEc3NoOgAAAAx0aW1iZXItZ3JhbnQA\\nAAAAAAAABnNoYTUxMgAAAGcAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAABAWA\\nBDWQw3mae6P3ytF+aXvhdmgTIxF84eYNJpGP5FaC+Nfo8DgMoNc0d1qAOrMOLXNv+QqsDP\\naZV5OH4vKNbfBAEAAAAB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T15:10:00Z\"\n    },\n    {\n      \"drive\": \"0bc8f58a-dcdf-80a9-974d-71196d4a35ed\",\n      \"to\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"role\": \"reviewer\",\n      \"previous\": \"sha256:9e75d6f970c8536cd76ac3a57b45eb1ad08614183dcb7ffd18a0b1aa374c4b0f\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgXSI5/9\\nrFykLoSJxKAANyafpI9kfjvmwQXol3jL7yZ+sAAAAEc3NoOgAAAAx0aW1iZXItZ3JhbnQA\\nAAAAAAAABnNoYTUxMgAAAGcAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAABAd0\\n3ZHLuOWdYPblRuSJ0n40vAsD6OfoJ6S/yo3RM8b8OHqua38mOQELoUqrFMvx9ISG3HNpm3\\n1UU798ML07iFDQEAAAAB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T15:20:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "DriveAccessRemoved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A drive's access removed\",\n  \"description\": \"A member's or a team's standing grant on one drive ended in the account's ledger, which the ledger's object writes at the asking of a member whose role in the ledger grants a drive's access, after it checks the entry, and no client pushes: the drive, the member or the team whose grant it ends, the member who signed it, the digest of the drive's last access event, the signer's signature, and when it was written. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"boomdrive.access.grant\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"drive\",\n    \"to\",\n    \"previous\",\n    \"by\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"drive\": {\n      \"description\": \"The drive, by its id as its start names it, which the ledger holds the start of.\",\n      \"$ref\": \"shared.schema.json#/$defs/drive\"\n    },\n    \"to\": {\n      \"description\": \"The member or the team whose standing grant on the drive it ends.\",\n      \"$ref\": \"shared.schema.json#/$defs/grantee\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the drive's last access event, the leaf of its entry: the place in the drive's chain of access events the entry was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"by\": {\n      \"description\": \"The member who signed it: a member whose role in the ledger grants a drive's access.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `drive-access-removed`, the domain's digest, the drive, `to`, `previous` and `by`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the removal was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"drive\": \"0bc8f58a-dcdf-80a9-974d-71196d4a35ed\",\n      \"to\": \"team-4c2a9e71-0b3d-4f58-9a6e-2d17c8b5f304\",\n      \"previous\": \"sha256:a5609fe3d965b6a26242e345e0f6cc5142c15251878d92dd07df40b4901eaba7\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgXSI5/9\\nrFykLoSJxKAANyafpI9kfjvmwQXol3jL7yZ+sAAAAEc3NoOgAAAAx0aW1iZXItZ3JhbnQA\\nAAAAAAAABnNoYTUxMgAAAGcAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAABA9z\\n3cCPiGzyCAd/GACyfStYbt2J3rGePgUvnDletHkwPsGgPjVe+IREK2OtRMACFiXEG+qHEl\\nabUJP/zKlNmPDAEAAAAB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T15:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "DriveRetired",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A drive retired\",\n  \"description\": \"A drive retired in the account's ledger by a member's signed answer to the question of its retirement, which the ledger's object writes at the asking of a member whose role in the ledger retires a drive, after it checks the entry, and no client pushes: the drive, the question it answers, the digest of the leaf of that question's ask, the member who signed it, the signer's signature, and when it was written. The signature is in `timber-claim`, over the DSSE encoding of an in-toto statement built from the event's fields and the domain's digest, so every copy checks it again. The ledger's object deletes the drive's key in the transaction that writes it.\",\n  \"x-permission\": \"boomdrive.drive.retire\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"drive\",\n    \"question\",\n    \"asked\",\n    \"by\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"drive\": {\n      \"description\": \"The drive, by its id as its start names it, which the ledger holds the start of.\",\n      \"$ref\": \"shared.schema.json#/$defs/drive\"\n    },\n    \"question\": {\n      \"description\": \"The question it answers, by its id: the drive's question that stands, which its ask named.\",\n      \"$ref\": \"shared.schema.json#/$defs/question\"\n    },\n    \"asked\": {\n      \"description\": \"The digest of the question's ask, the leaf of its entry: the ask the answer was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"by\": {\n      \"description\": \"The member who signed it: a member whose role in the ledger retires a drive.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"signature\": {\n      \"description\": \"The answer, signed by a key that stands for its signer: an `sshsig` in `timber-claim` over `DSSEv1 28 application/vnd.in-toto+json <length> <statement>`, the statement the canonical JSON of an in-toto statement whose subject is the question, by its id and `asked`, whose predicate type is `https://boomdrive.dev/claim/drive-retired/v1`, and whose predicate names `by`, the domain's digest, the drive and the question.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the retirement was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"drive\": \"0bc8f58a-dcdf-80a9-974d-71196d4a35ed\",\n      \"question\": \"01a27548-4400-7e01-a784-5d698e9bd338\",\n      \"asked\": \"sha256:ce64b1b0465d8a1cb191601264afa8f5998c135cf898e8927dfc7040eb83ba06\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAg3wo6FP\\nyP83iQkWRyUurxU5D6cTL5lj89x4n6Qx/28x4AAAAEc3NoOgAAAAx0aW1iZXItY2xhaW0A\\nAAAAAAAABnNoYTUxMgAAAGcAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAABA6P\\n2c0ZtUha+DzagKSi193BA85yme1cQE/pyftpXJvDaPmHWbARSPuiOIZx88NKBn6vvr2YZ2\\nMv4e+onGxRBfCgEAAAAB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T16:10:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "DriveRetirementAsked",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A drive's retirement asked\",\n  \"description\": \"A question raised in the account's ledger, of whether a drive is retired, which the ledger's object writes at the asking of a member whose role in the ledger retires a drive, after it checks the ask, and no client pushes: the question's id, the drive, the member who asked, and when it was written. It carries no signature: it decides nothing, and only an owner's signed answer to the question, `v3.DriveRetired`, retires the drive.\",\n  \"x-permission\": \"boomdrive.drive.retire\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"question\",\n    \"drive\",\n    \"by\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"question\": {\n      \"description\": \"The question, by the id its asker minted for it, a UUID of version 7, which sorts by the time it was asked.\",\n      \"$ref\": \"shared.schema.json#/$defs/question\"\n    },\n    \"drive\": {\n      \"description\": \"The drive, by its id as its start names it, which the ledger holds the start of and has not retired.\",\n      \"$ref\": \"shared.schema.json#/$defs/drive\"\n    },\n    \"by\": {\n      \"description\": \"The member who asked: a member whose role in the ledger retires a drive.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"at\": {\n      \"description\": \"When the ask was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"question\": \"01a27548-4400-7e01-a784-5d698e9bd338\",\n      \"drive\": \"0bc8f58a-dcdf-80a9-974d-71196d4a35ed\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"at\": \"2026-12-14T16:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "HostKeyRegistered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A host's key registered, signed by the host\",\n  \"description\": \"A host's key in the account's ledger, which the ledger's object writes for its Account at the host's attach, or at the host's next connection or sync where the ledger holds no signed registration of it, and no client pushes: the host, its key in OpenSSH's form, the attach code that vouches for it, the member who took that code where the Account recorded one, the digest of the host's previous key event, but for its first, the host's own signature of one call by that key, and when it was written. No machine's name is in it. Every copy checks the signature again from the entry alone, over its call's context rebuilt from `signed` and the key.\",\n  \"x-permission\": \"timber.key\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"host\",\n    \"key\",\n    \"code\",\n    \"signed\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"host\": {\n      \"description\": \"The host whose key it is, the id its key gives it.\",\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"key\": {\n      \"description\": \"The host's Ed25519 key in OpenSSH's form, which `signed` verifies under.\",\n      \"$ref\": \"shared.schema.json#/$defs/host_key\"\n    },\n    \"code\": {\n      \"description\": \"The attach code the host took, by its id, as the host's row names it.\",\n      \"$ref\": \"shared.schema.json#/$defs/code\"\n    },\n    \"by\": {\n      \"description\": \"The member who took the attach code, as the Account recorded it; absent where the Account recorded no member of the code.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the host's previous key event, the leaf of its entry, whichever version wrote it; absent from the host's first registration.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"signed\": {\n      \"description\": \"The host's signature, by this key, of one call: its attach, or the connection or sync that carried it into the ledger, with the fields that call's context binds.\",\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"at\": {\n      \"description\": \"When the registration was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"host\": \"hst-21fe31dfa154a261626bf854046fd227\",\n      \"key\": \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINdamAGCsQq31Uv+08lkBzoO4XLz2qYjJa8CGmj3B1Ea\",\n      \"code\": \"2a9d4f6c-3e1b-4a7d-8c5e-9f0b1d2e3c4a\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signed\": {\n        \"call\": \"attach\",\n        \"origin\": \"https://app.boomdrive.dev\",\n        \"digest\": \"sha256:85bd7254a391e33fcc25fb2d7a9a3db401ad257d0f107b2f77a73afb41abd7f9\",\n        \"signature\": \"ocZQ3vZ3XROOvxlnrXSSxhNTjpnJp_HBOaPs2954WlfTjuclNzmDnkfGVKPnRvhj3hRvMrcnJX_gTwmkh6__Cg\"\n      },\n      \"at\": \"2026-12-15T08:00:00Z\"\n    },\n    {\n      \"host\": \"hst-21fe31dfa154a261626bf854046fd227\",\n      \"key\": \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINdamAGCsQq31Uv+08lkBzoO4XLz2qYjJa8CGmj3B1Ea\",\n      \"code\": \"0b7c4e8a-2f1d-4c6b-9a3e-5d8f7c6b4a21\",\n      \"previous\": \"sha256:9d2e7a4c1b8f3e6d0a5c9b2f7e4d1a8c3b6f0e9d2a7c4b1f8e3d6a0c5b9f2e7a\",\n      \"signed\": {\n        \"call\": \"connect\",\n        \"origin\": \"https://app.boomdrive.dev\",\n        \"time\": \"1797323400\",\n        \"nonce\": \"Y-ppE_d5ioAbmHbG3WLVyQ\",\n        \"signature\": \"wWlLjOrTTNSslL0TLEOv6tLc6O5fXNgmq3LAdTRiKx0uaD3Mh10z2p1Lc_jnw4MxEhIt7GO7cgMck8ogBy_QAA\"\n      },\n      \"at\": \"2026-12-15T08:30:00Z\"\n    },\n    {\n      \"host\": \"hst-21fe31dfa154a261626bf854046fd227\",\n      \"key\": \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINdamAGCsQq31Uv+08lkBzoO4XLz2qYjJa8CGmj3B1Ea\",\n      \"code\": \"6e2d9f1a-8b4c-4e7d-a1f3-0c5b9e8d7a64\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signed\": {\n        \"call\": \"sync\",\n        \"origin\": \"https://app.boomdrive.dev\",\n        \"time\": \"1797325920\",\n        \"nonce\": \"H9zpEtm6OcFYu2dCRm3KEQ\",\n        \"store\": \"ledger_0f8fad5b-d9cb-469f-a165-70867728950e\",\n        \"signature\": \"FXFII0iIqupHBLozUfrJUb3wYMhnzgzDfKcQJxIAlGebAihIigTkrEPoA6MgLrxEF5YPnufjGDPG_SuWdt9tDQ\"\n      },\n      \"at\": \"2026-12-15T09:12:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "LocalDomainJoined",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A local domain joined\",\n  \"description\": \"A local trust domain's join to the account, which the ledger's object writes for the host that carried the domain's ledger whole, after it checks the entry, and no client pushes: the local domain, by its digest, the last head of the domain's ledger, the member the domain's owner maps to, a signature by a key that stands for the domain's owner at that head, a countersignature by a key that stands for the member in the account's ledger, and when it was written. The cloud keeps the domain's ledger frozen at that head, so that an act signed before the join is checked against it. Each signature is in `timber-key`, over a message of the event's fields and a kind of its own, so every copy checks it again and neither counts for the other.\",\n  \"x-permission\": \"boomdrive.hosts.manage\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"domain\",\n    \"size\",\n    \"head\",\n    \"member\",\n    \"signature\",\n    \"countersignature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"domain\": {\n      \"description\": \"The local domain, by its digest: the leaf of its ledger's first entry, a `v2.LocalDomainMade`, which is its owner's id.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"size\": {\n      \"description\": \"The number of the last entry of the domain's ledger: the head the join was signed at.\",\n      \"$ref\": \"shared.schema.json#/$defs/size\"\n    },\n    \"head\": {\n      \"description\": \"The digest of that entry, the leaf of the entry `size` numbers, at which the domain's ledger is frozen.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"member\": {\n      \"description\": \"The member the domain's owner maps to: a member whose role in the ledger attaches hosts, and who countersigned the join.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"signature\": {\n      \"description\": \"The join, signed by a key that stands for the domain's owner at its head: an `sshsig` in `timber-key` over the lines `timber-key/1`, `domain-joined`, the account's domain's digest, the local domain, `size`, `head` and `member`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"countersignature\": {\n      \"description\": \"The join, countersigned by a key that stands for the member in the account's ledger: an `sshsig` in `timber-key` over the lines `timber-key/1`, `member-joined`, the account's domain's digest, the local domain, `size`, `head` and `member`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the join was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"domain\": \"sha256:10814bfd875ee988a849931b6e4195e32f6731533141d1a309b899546e720959\",\n      \"size\": 1,\n      \"head\": \"sha256:10814bfd875ee988a849931b6e4195e32f6731533141d1a309b899546e720959\",\n      \"member\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgwK5P5D\\nlTcvqnaH3stugh1L8PqqIXuWM4nbNbFAbz0H8AAAAEc3NoOgAAAAp0aW1iZXIta2V5AAAA\\nAAAAAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQPltYL\\nefZypZyydFDEXCT+tzUQJ8tMCwz+XpatfM3VocVcYOi4s9Yn9uY2Q8gZRTjZ6Sf6w2nsM4\\nlNuEFKY0SwoBAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"countersignature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAH8AAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEE6Pl2MPIyA8XLPG/Mzn7CXlCrsDUHx2yxezyF3iaVIqB32Y1Z\\na7vCNRYJ57nGZRmZLt5NB9wjjvwogWOOLCU8TAAAAARzc2g6AAAACnRpbWJlci1rZXkAAA\\nAAAAAABnNoYTUxMgAAAHkAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNv\\nbQAAAEoAAAAhAL3FgSguClwb/SK21Ay5VuZWFM/yfW1A2cg/BIgUXI/iAAAAIQCgcEZNf5\\njFhGNNADwJ5o8l2d005xRx3W5HP0cq4na1bgEAAAAB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T15:05:00Z\"\n    }\n  ]\n}\n",
        ),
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
