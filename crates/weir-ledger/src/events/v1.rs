// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.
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
///A passkey's credential id in base64url with no padding: 1 to 1364 characters, the most that WebAuthn's 1,023 bytes give.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Credential(pub ::std::string::String);
impl ::std::ops::Deref for Credential {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Credential> for ::std::string::String {
    fn from(value: Credential) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Credential {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///An event's digest: `sha256:` and the lowercase hex of its entry's leaf in the ledger's tree, which every copy of the ledger computes alike.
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
///A role on one drive given to a member, a guest or a team in the account's ledger, or the role of their standing grant on it changed, which the ledger's object writes at the asking of a member whose role in the ledger grants a drive's access, after it checks the entry, and no client pushes: the drive, whom it grants, a member, a guest or a team, the role, the member who signed it, the digest of the drive's last access event, absent from the drive's first, the signer's signature, and when it was written. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.DriveAccessGranted")]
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
    ///The role it gives on the drive, by its slug: a role the definition holds, and not the one the standing grant to the same person or team holds.
    pub role: Role,
    ///The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `drive-access-granted`, the domain's digest, the drive, `is` of `to`, the member or the team that `to` names, the role, `previous` or an empty line for the drive's first, and `by`.
    pub signature: Sshsig,
    ///Whom it grants, named in `is`: a member who holds a role in the ledger, a guest, who holds none, or a standing team.
    pub to: Grantee,
}
///A member's, a guest's or a team's standing grant on one drive ended in the account's ledger, which the ledger's object writes at the asking of a member whose role in the ledger grants a drive's access, after it checks the entry, and no client pushes: the drive, the member, the guest or the team whose grant it ends, the member who signed it, the digest of the drive's last access event, the signer's signature, and when it was written. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.DriveAccessRemoved")]
pub struct DriveAccessRemoved {
    ///When the removal was written.
    pub at: ::std::string::String,
    ///The member who signed it: a member whose role in the ledger grants a drive's access.
    pub by: Member,
    ///The drive, by its id as its start names it, which the ledger holds the start of.
    pub drive: Drive,
    ///The digest of the drive's last access event, the leaf of its entry: the place in the drive's chain of access events the entry was signed for.
    pub previous: Digest,
    ///The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `drive-access-removed`, the domain's digest, the drive, `is` of `to`, the member or the team that `to` names, `previous` and `by`.
    pub signature: Sshsig,
    ///Whose standing grant on the drive it ends, named in `is` as that grant names them, whatever role they hold in the ledger by then: a member, a guest or a team. A removal that names no standing grant ends nothing.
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
#[event(name = "v1.DriveRetired")]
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
///A question raised in the account's ledger, of whether a drive is retired, which the ledger's object writes at the asking of a member whose role in the ledger retires a drive, after it checks the ask, and no client pushes: the question's id, the drive, the member who asked, and when it was written. It carries no signature: it decides nothing, and only an owner's signed answer to the question, `v1.DriveRetired`, retires the drive.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.DriveRetirementAsked")]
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
///A drive's start in the account's ledger, which the ledger's object writes at the member's own asking, after it checks the entry, and no client pushes: the drive, the member who started it, their signature, and when it was written. The signature is an `sshsig` in `timber-grant`, by a key that stands for the member, over the lines `timber-grant/1`, `drive-started`, the domain's digest, the drive and the member, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.DriveStarted")]
pub struct DriveStarted {
    ///When the start was written.
    pub at: ::std::string::String,
    ///The drive started, by the id it was made with: a UUID in lower case, which the cloud derives from the Account, the member and the start for a drive it makes, or which a host gave a drive it made and the cloud took at the drive's join.
    pub drive: ::std::string::String,
    ///The member who started the drive, who asked for it.
    pub member: Member,
    ///The start, signed by a key that stands for the member: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `drive-started`, the domain's digest, the drive and the member.
    pub signature: Sshsig,
}
///A member's first key in the account's ledger, which the ledger's object writes and no client pushes: the member, the passkey's credential, its key in OpenSSH's form, what vouches for it, and when it was written. It opens the member's chain of key events. `vouchedBy` says what stands for the key. Where it is `sign_in`, the member's sign-in vouches for the key, and the ledger's object writes it only within ten minutes of that sign-in. Where it is `passkey`, the passkey stands for the member in another of their ledgers and signed this one at their first visit to the account, whatever the age of the sign-in: the signature is in `timber-key`, over a message of the domain's digest and the member, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.FirstKeyRegistered")]
pub struct FirstKeyRegistered {
    ///When the first key was written.
    pub at: ::std::string::String,
    ///The passkey's credential id.
    pub credential: Credential,
    ///The passkey's public key in OpenSSH's form, its application the relying party that made it.
    pub key: PasskeyKey,
    ///The member whose first key it is, who asked for it.
    pub member: Member,
    ///What vouches for the key: the member's sign-in, or the passkey's own signature.
    #[serde(rename = "vouchedBy")]
    pub vouched_by: Voucher,
}
///Who gives a member a role, named in `is`: the member's own membership, or a member who signed the grant.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "is")]
pub enum Giver {
    ///The role of the member's membership, which the ledger's object wrote at their own entry into the Account, whatever the age of the sign-in. Nobody signed it. It is the member's first role event, and a reader refuses one that follows any role event of the member.
    #[serde(rename = "membership")]
    Membership {
        ///When the sign-in of the member's entry was made.
        #[serde(rename = "signedIn")]
        signed_in: ::std::string::String,
    },
    ///A member whose role in the ledger grants roles, who asked for the grant and signed it. A reader checks the signature, and refuses the event where it does not verify.
    #[serde(rename = "member")]
    Member {
        ///The member who granted it, who signed it.
        member: Member,
        ///The digest of the previous role event of the member whose role it gives, the leaf of its entry: the place in their chain of role events the entry was signed for. It is null where the grant is their first role event.
        #[serde(deserialize_with = "::std::option::Option::deserialize")]
        previous: ::std::option::Option<::std::string::String>,
        ///The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `role-granted`, the domain's digest, the member whose role it gives, the role, `previous` or an empty line where it is null, and the signer.
        signature: Sshsig,
    },
}
///Whom a drive's access names, named in `is`: a member of the account, a guest or a team. The signer signs which, so that an entry signed for a member never counts as one for a guest.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "is")]
pub enum Grantee {
    ///A member. A grant names one who holds a role in the ledger: a reader refuses a `v1.DriveAccessGranted` where the ledger holds no role of them at its place, as after their role is removed. A `v1.DriveAccessRemoved` names them so where the standing grant does, whatever role they hold by then.
    #[serde(rename = "member")]
    Member {
        ///The member.
        member: Member,
    },
    ///A guest. A grant names one who holds no role in the ledger: a reader refuses a `v1.DriveAccessGranted` where the ledger holds a role of them at its place. A `v1.DriveAccessRemoved` names them so where the standing grant does, whatever role they hold by then.
    #[serde(rename = "guest")]
    Guest {
        ///The guest, by the id the cloud minted for them, as it mints a member's.
        member: Member,
    },
    ///A team of the account.
    #[serde(rename = "team")]
    Team {
        ///The team.
        team: Team,
    },
}
///Who wrote a store's head, named in `is`: the store's object in the cloud, or a host.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "is", content = "host")]
pub enum HeadWriter {
    ///The store's object in the cloud wrote it, in an hour that the head moved. No client pushes it, its drive is one the cloud keeps, never `local`, and a local domain's own ledger takes none.
    #[serde(rename = "cloud")]
    Cloud,
    ///The tool that keeps the store on a host wrote it after a signed act, and that host alone pushes it.
    #[serde(rename = "host")]
    Host(Host),
}
impl ::std::convert::From<Host> for HeadWriter {
    fn from(value: Host) -> Self {
        Self::Host(value)
    }
}
///A store's signed head in its account's ledger: the store and its drive, who wrote it, the store's tree's size and root, and the head as its writer signed it. `writtenBy` says who wrote it. Where it is `host`, the tool that keeps the store on that host wrote it after a signed act, and that host alone pushes it. Where it is `cloud`, the store's object in the cloud wrote it in an hour that the head moved: no client pushes it, its drive is one the cloud keeps, never `local`, and a local domain's own ledger takes none.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.HeadWritten")]
pub struct HeadWritten {
    ///When the head was written.
    pub at: ::std::string::String,
    ///The head as its writer signed it, a signed note, as text; where the store's object wrote it, its origin is `boomdrive.dev/<class>/<store id>`. The ledger keeps it as written and verifies none of it.
    pub checkpoint: ::std::string::String,
    ///The store's drive, by its id, or `local` for the host's own, which only a head that a host wrote names.
    pub drive: StoreDrive,
    ///The store's tree's root at that size.
    pub root: Root,
    ///The size of the store's tree at the head: the number of its log's events.
    pub size: i64,
    ///The store whose head it is.
    pub store: Store,
    ///Who wrote the head: the store's object in the cloud, or the host that pushes it.
    #[serde(rename = "writtenBy")]
    pub written_by: HeadWriter,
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
#[event(name = "v1.HostKeyRegistered")]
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
    ///The digest of the host's previous key event, the leaf of its entry; absent from the host's first registration.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub previous: ::std::option::Option<Digest>,
    ///The host's signature, by this key, of one call: its attach, or the connection or sync that carried it into the ledger, with the fields that call's context binds.
    pub signed: Signed,
}
///A host's key revoked in the account's ledger, which the ledger's object writes for its Account at the host's removal and no client pushes: the host, its key and the attach code of the registration it revokes, who removed the host, the digest of the host's previous key event, and when it was written. `removedBy` says who stands for the removal: a member, who signed it, and every copy checks the signature again. No machine's name is in it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.HostKeyRevoked")]
pub struct HostKeyRevoked {
    ///When the revocation was written.
    pub at: ::std::string::String,
    ///The attach code of the registration it revokes, by its id.
    pub code: Code,
    ///The host whose key it revokes.
    pub host: Host,
    ///The revoked key in OpenSSH's form, as its registration names it.
    pub key: HostKey,
    ///The digest of the host's previous key event, the leaf of its entry.
    pub previous: Digest,
    ///Who removed the host: the member who signed the removal.
    #[serde(rename = "removedBy")]
    pub removed_by: Remover,
}
///A key in AWS KMS, by its ARN: `arn:aws:kms:`, its region, its account's 12 digits, and `key/` and the key's id, a UUID or a multi-Region key's `mrk-` id, in lower case. An alias is refused.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct KmsKey(pub ::std::string::String);
impl ::std::ops::Deref for KmsKey {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<KmsKey> for ::std::string::String {
    fn from(value: KmsKey) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for KmsKey {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A local trust domain's join to the account, which the ledger's object writes for the host that carried the domain's ledger whole, after it checks the entry, and no client pushes: the local domain, by its digest, the last head of the domain's ledger, the member the domain's owner maps to, a signature by a key that stands for the domain's owner at that head, a countersignature by a key that stands for the member in the account's ledger, and when it was written. The cloud keeps the domain's ledger frozen at that head, so that an act signed before the join is checked against it. Each signature is in `timber-key`, over a message of the event's fields and a kind of its own, so every copy checks it again and neither counts for the other.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.LocalDomainJoined")]
pub struct LocalDomainJoined {
    ///When the join was written.
    pub at: ::std::string::String,
    ///The join, countersigned by a key that stands for the member in the account's ledger: an `sshsig` in `timber-key` over the lines `timber-key/1`, `member-joined`, the account's domain's digest, the local domain, `size`, `head` and `member`.
    pub countersignature: Sshsig,
    ///The local domain, by its digest: the leaf of its ledger's first entry, a `v1.LocalDomainMade`, which is its owner's id.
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
///A local trust domain's first entry, which `timber init` writes in the domain's own ledger and no account's ledger takes: the owner's key, a security key or a plain SSH key, that key's own signature, and when it was written. Its leaf is the domain's digest, which a policy pins, and its owner's id, since a local domain holds one person. The signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.LocalDomainMade")]
pub struct LocalDomainMade {
    ///When the first entry was written.
    pub at: ::std::string::String,
    ///The owner's key in OpenSSH's form, a security key's or a plain SSH key's.
    pub key: PersonKey,
    ///The entry, signed by the key it names: an `sshsig` in `timber-key` over the lines `timber-key/1`, `domain-made`, the key and `at` as the entry writes it.
    pub signature: Sshsig,
}
///A further key of a local trust domain's owner, which signs as the owner, in the domain's own ledger, and no account's ledger takes: the key in OpenSSH's form, a security key or a plain SSH key, the digest of the owner's previous key event, the head the signer read, a signature by a key that stands for the owner and the new key's own, and when it was written. Each signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.LocalOwnerKeyRegistered")]
pub struct LocalOwnerKeyRegistered {
    ///When the registration was written.
    pub at: ::std::string::String,
    ///The digest of that entry, the leaf of the entry `size` numbers, so that an entry signed over a cut or another log shows.
    pub head: Digest,
    ///The new key in OpenSSH's form, a security key's or a plain SSH key's.
    pub key: PersonKey,
    ///The new key's own signature, that the owner holds it: an `sshsig` in `timber-key` over the lines `timber-key/1`, `holds`, the domain's digest, which is the owner's id, and the key.
    pub possession: Sshsig,
    ///The digest of the owner's previous key event, the leaf of its entry, the first entry's or a later one's: the place in the owner's chain the entry was signed for.
    pub previous: Digest,
    ///The entry, signed by a key that stands for the owner: an `sshsig` in `timber-key` over the lines `timber-key/1`, `owner-registered`, the domain's digest, the key, `previous`, `size` and `head`.
    pub signature: Sshsig,
    ///The number of the last entry of the ledger that the signer read: the head the entry was signed at.
    pub size: Size,
}
///A key of a local trust domain's owner revoked in the domain's own ledger, which no account's ledger takes: the key, a security key or a plain SSH key, the digest of the owner's previous key event, the head the signer read, a signature by a key that stands for the owner, and when it was written. Any owner key may be revoked, the last among them and the key that signs. The signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.LocalOwnerKeyRevoked")]
pub struct LocalOwnerKeyRevoked {
    ///When the revocation was written.
    pub at: ::std::string::String,
    ///The digest of that entry, the leaf of the entry `size` numbers, so that an entry signed over a cut or another log shows.
    pub head: Digest,
    ///The revoked key in OpenSSH's form, a security key's or a plain SSH key's, as its registration or the first entry names it.
    pub key: PersonKey,
    ///The digest of the owner's previous key event, the leaf of its entry: the place in the owner's chain the entry was signed for.
    pub previous: Digest,
    ///The entry, signed by a key that stands for the owner: an `sshsig` in `timber-key` over the lines `timber-key/1`, `owner-revoked`, the domain's digest, the key, `previous`, `size` and `head`.
    pub signature: Sshsig,
    ///The number of the last entry of the ledger that the signer read: the head the entry was signed at.
    pub size: Size,
}
///A machine, by its name in its domain, as `timber keys add --machine` takes it: a lowercase letter, then up to 62 lowercase letters, digits and hyphens.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Machine(pub ::std::string::String);
impl ::std::ops::Deref for Machine {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Machine> for ::std::string::String {
    fn from(value: Machine) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Machine {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A machine's key as OpenSSH writes it: `ssh-ed25519`, a space, and the base64 of the key type and the key's 32 bytes; or `ecdsa-sha2-nistp256`, a space, and the base64 of the key type, the curve and the key's uncompressed point.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct MachineKey(pub ::std::string::String);
impl ::std::ops::Deref for MachineKey {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<MachineKey> for ::std::string::String {
    fn from(value: MachineKey) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for MachineKey {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A machine's signing key in a ledger, signed by an owner: in an account's ledger, which the ledger's object writes after it checks the entry that a host of its Account carries, and no client pushes, or in a local domain's. It holds the machine by its name, its key in OpenSSH's form, the ARN of the key in AWS KMS for a KMS key, the digest of the machine's previous key event but for its first, the head the signer read, the signer, their signature, and when it was written. The signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.MachineKeyRegistered")]
pub struct MachineKeyRegistered {
    ///When the registration was written.
    pub at: ::std::string::String,
    ///The owner who signed it, its maker.
    pub by: Signer,
    ///The digest of that entry, the leaf of the entry `size` numbers, so that an entry signed over a cut or another log shows.
    pub head: Digest,
    ///The machine's key in OpenSSH's form: an `ssh-ed25519` key, or an `ecdsa-sha2-nistp256` key in AWS KMS.
    pub key: MachineKey,
    ///The ARN of the key in AWS KMS, given for an `ecdsa-sha2-nistp256` key alone.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub kms: ::std::option::Option<KmsKey>,
    ///The machine whose key it is, by its name in its domain.
    pub machine: Machine,
    ///The digest of the machine's previous key event, the leaf of its entry; absent from the machine's first registration, whose leaf is the machine's id.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub previous: ::std::option::Option<Digest>,
    ///The entry, signed by a key that stands for the signer: an `sshsig` in `timber-key` over the lines `timber-key/1`, `machine-registered`, the domain's digest, the machine, the key, `kms` or an empty line, `previous` or an empty line, `size`, `head` and `by`.
    pub signature: Sshsig,
    ///The number of the last entry of the ledger that the signer read: the head the entry was signed at.
    pub size: Size,
}
///A machine's signing key revoked in a ledger, signed by an owner: in an account's ledger, which the ledger's object writes after it checks the entry that a host of its Account carries, and no client pushes, or in a local domain's. It holds the machine by its name, the key, the digest of the machine's previous key event, the head the signer read, the signer, their signature, and when it was written. The signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.MachineKeyRevoked")]
pub struct MachineKeyRevoked {
    ///When the revocation was written.
    pub at: ::std::string::String,
    ///The owner who signed it, its maker.
    pub by: Signer,
    ///The digest of that entry, the leaf of the entry `size` numbers, so that an entry signed over a cut or another log shows.
    pub head: Digest,
    ///The revoked key in OpenSSH's form, as its registration names it.
    pub key: MachineKey,
    ///The machine whose key it revokes, by its name in its domain.
    pub machine: Machine,
    ///The digest of the machine's previous key event, the leaf of its entry: the place in the machine's chain the entry was signed for.
    pub previous: Digest,
    ///The entry, signed by a key that stands for the signer: an `sshsig` in `timber-key` over the lines `timber-key/1`, `machine-revoked`, the domain's digest, the machine, the key, `previous`, `size`, `head` and `by`.
    pub signature: Sshsig,
    ///The number of the last entry of the ledger that the signer read: the head the entry was signed at.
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
///A member's later key in the account's ledger, which the ledger's object writes at the member's own asking, after it checks the entry, and no client pushes: the member, the key in OpenSSH's form, which may be a plain SSH key where the account allows them, the passkey's credential where the key is a passkey, the digest of the member's previous key event, a signature by a key that stands for the member and the new key's own, and when it was written. Each signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.MemberKeyRegistered")]
pub struct MemberKeyRegistered {
    ///When the registration was written.
    pub at: ::std::string::String,
    ///The passkey's credential id, where the key is a passkey.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub credential: ::std::option::Option<Credential>,
    ///The new key in OpenSSH's form, a security key's, a passkey's or a plain SSH key's.
    pub key: PersonKey,
    ///The member whose key it is, who asked for it.
    pub member: Member,
    ///The new key's own signature, that its member holds it: an `sshsig` in `timber-key` over the lines `timber-key/1`, `holds`, the member and the key.
    pub possession: Sshsig,
    ///The digest of the member's previous key event, the leaf of its entry: the place in the member's chain the entry was signed for.
    pub previous: Digest,
    ///The entry, signed by a key that stands for the member: an `sshsig` in `timber-key` over the lines `timber-key/1`, `registered`, the domain's digest, the member, the key, the credential or an empty line, and `previous`.
    pub signature: Sshsig,
}
///A member's key revoked in the account's ledger, which the ledger's object writes at the asking of the member or of a member who may revoke any member's key, after it checks the entry, and no client pushes: the member and the key, which may be a plain SSH key, the member who revoked it, the digest of the member's previous key event, the revoker's signature, and when it was written. The signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.MemberKeyRevoked")]
pub struct MemberKeyRevoked {
    ///When the revocation was written.
    pub at: ::std::string::String,
    ///The member who revoked it, who asked for it: the member themselves, or a member who may revoke any member's key.
    pub by: Member,
    ///The revoked key in OpenSSH's form, as its registration names it.
    pub key: PersonKey,
    ///The member whose key it revokes.
    pub member: Member,
    ///The digest of the member's previous key event, the leaf of its entry: the place in the member's chain the entry was signed for.
    pub previous: Digest,
    ///The entry, signed by a key that stands for the revoker: an `sshsig` in `timber-key` over the lines `timber-key/1`, `revoked`, the domain's digest, the member, the key, `previous` and `by`.
    pub signature: Sshsig,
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
///A passkey's key as OpenSSH writes it: `sk-ecdsa-sha2-nistp256@openssh.com` or `sk-ssh-ed25519@openssh.com`, a space, and the base64 of its blob, with no comment.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct PasskeyKey(pub ::std::string::String);
impl ::std::ops::Deref for PasskeyKey {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<PasskeyKey> for ::std::string::String {
    fn from(value: PasskeyKey) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for PasskeyKey {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A person's key, a member's or a local domain's owner's, as OpenSSH writes it, with no comment: a security key's or a passkey's, `sk-ecdsa-sha2-nistp256@openssh.com` or `sk-ssh-ed25519@openssh.com`, a space and the base64 of its blob; or a plain SSH key's, `ssh-ed25519`, a space, and the base64 of the key type and the key's 32 bytes.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct PersonKey(pub ::std::string::String);
impl ::std::ops::Deref for PersonKey {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<PersonKey> for ::std::string::String {
    fn from(value: PersonKey) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for PersonKey {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///Whether the account takes a person's plain SSH key, set in the account's ledger, which the ledger's object writes at the asking of an owner, after it checks the entry, and no client pushes: the setting, the owner who signed it, the digest of the ledger's previous such entry but for the first, the owner's signature, by a key that a touch signs, and when it was written. The signature is in `timber-key`, over a message of the event's fields, so every copy checks it again. A reader applies this rule. A ledger that holds no such entry forbids persons' plain SSH keys. The setting is read at the entry where the head of the act's store entered the ledger, or at the ledger's head that the reader holds where none has, an entry of the ledger itself at its own place, and never by a time. Where it is `forbidden` there, no person's act that a plain SSH key signed counts for the account, so none that one signed after an entry that forbids them counts until an entry allows them. An act whose store's head entered the ledger before that entry still counts. A computer's keys, a host's and a machine's, are untouched. A local domain that joins an account that forbids them keeps its acts from before the join, which are checked against its own ledger, frozen at the head that its join names, and its owner's plain key counts for no act after the join.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.PlainKeyPolicyChanged")]
pub struct PlainKeyPolicyChanged {
    ///When the setting was written.
    pub at: ::std::string::String,
    ///The owner who signed it, who asked for it.
    pub by: Member,
    ///The digest of the ledger's previous such entry, the leaf of its entry, that the entry was signed after; absent in the ledger's first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub previous: ::std::option::Option<Digest>,
    ///Whether a person's plain SSH key signs for the account from this entry on: `forbidden` or `allowed`.
    pub setting: PlainKeyPolicyChangedSetting,
    ///The entry, signed by a security key or a passkey that stands for its signer: an `sshsig` in `timber-key` over the lines `timber-key/1`, `plain-keys`, the domain's digest, the setting, `previous` or an empty line, and `by`.
    pub signature: Sshsig,
}
///Whether a person's plain SSH key signs for the account from this entry on: `forbidden` or `allowed`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum PlainKeyPolicyChangedSetting {
    #[serde(rename = "forbidden")]
    Forbidden,
    #[serde(rename = "allowed")]
    Allowed,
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
///Who removed a host, named in `is`: a member, who signed the removal. A reader checks the signature, and refuses the event where it does not verify.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Remover {
    pub is: RemoverIs,
    ///The member who removed the host, who signed it.
    pub member: Member,
    ///The removal, signed by a key that stands for the member: an `sshsig` in `timber-key` over the lines `timber-key/1`, `host-revoked`, the domain's digest, the host, the key, `previous` and the member.
    pub signature: Sshsig,
}
///`RemoverIs`
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum RemoverIs {
    #[serde(rename = "member")]
    Member,
}
///A role, by its slug as the roles' definition names it: a lowercase letter and then up to 47 lowercase letters, digits or hyphens. The ledger's object takes only a role that the definition holds.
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
///A member's role in the account's ledger, their first or in place of the one they hold, which the ledger's object writes after it checks the entry, and no client pushes: the member, the role, who gives it, and when it was written. `givenBy` says who stands for the role. Where it is `member`, a member whose role in the ledger grants roles asked for it and signed it, after the member's previous role event: the signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again, and the write needs `boomdrive.roles.grant`. Where it is `membership`, nobody signed it: the ledger's object wrote it at the member's own entry into the Account, from the role of their membership, as their first role event, and the write needs `boomdrive.read`, which every role carries.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.RoleGranted")]
pub struct RoleGranted {
    ///When the role was written.
    pub at: ::std::string::String,
    ///Who gives the role: the member's own membership, or the member who signed the grant.
    #[serde(rename = "givenBy")]
    pub given_by: Giver,
    ///The member whose role it gives.
    pub member: Member,
    ///The role it gives the member, by its slug.
    pub role: Role,
}
///A member's role ended in the account's ledger, which the ledger's object writes at the asking of a member whose role in the ledger grants roles, after it checks the entry, and no client pushes: the member, the role it ends, the member who signed it, the digest of the member's previous role event, the signer's signature, and when it was written. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again. It ends each team membership and each drive grant of the member that stands before it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.RoleRemoved")]
pub struct RoleRemoved {
    ///When the removal was written.
    pub at: ::std::string::String,
    ///The member who removed it, who signed it: a member whose role in the ledger grants roles, the member themselves among them.
    pub by: Member,
    ///The member whose role it ends.
    pub member: Member,
    ///The digest of the member's previous role event, the leaf of its entry: the place in the member's chain of role events the entry was signed for.
    pub previous: Digest,
    ///The role it ends, the one the member holds, by its slug.
    pub role: Role,
    ///The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `role-removed`, the domain's digest, the member, the role, `previous` and `by`.
    pub signature: Sshsig,
}
///A tree's root, the 32 bytes of its SHA-256 hash in base64 with its padding, as a checkpoint writes it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Root(pub ::std::string::String);
impl ::std::ops::Deref for Root {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Root> for ::std::string::String {
    fn from(value: Root) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Root {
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
        store: StoreId,
        time: Time,
    },
}
///Who signed a machine's key event: in an account's ledger, a member, by the id the cloud minted for them, mbr- and a UUID in lower case; in a local domain's, its owner, by their id, the domain's digest, `sha256:` and 64 hexadecimal digits in lower case.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Signer(pub ::std::string::String);
impl ::std::ops::Deref for Signer {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Signer> for ::std::string::String {
    fn from(value: Signer) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Signer {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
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
///A store, by its name as a store's id writes it: 1 to 32 lowercase letters and digits, starting with a letter.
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
///The store's drive, by its id as a store's id writes it, or `local` for a store of the host's own drive.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct StoreDrive(pub ::std::string::String);
impl ::std::ops::Deref for StoreDrive {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<StoreDrive> for ::std::string::String {
    fn from(value: StoreDrive) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for StoreDrive {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The store that a sync's statement opens, by its id: a store's name, an underscore and a drive's or an account's id.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct StoreId(pub ::std::string::String);
impl ::std::ops::Deref for StoreId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<StoreId> for ::std::string::String {
    fn from(value: StoreId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for StoreId {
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
#[event(name = "v1.TeamMade")]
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
#[event(name = "v1.TeamMemberAdded")]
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
#[event(name = "v1.TeamMemberRemoved")]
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
#[event(name = "v1.TeamRemoved")]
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
#[event(name = "v1.TeamRenamed")]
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
///What vouches for a member's first key, named in `is`: the member's sign-in alone, or the passkey's own signature.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "is")]
pub enum Voucher {
    ///The member's sign-in vouches for the key, and nobody signed. The ledger's object writes it only within ten minutes of that sign-in.
    #[serde(rename = "sign_in")]
    SignIn {
        ///When the member's sign-in was made: the key's one proof.
        #[serde(rename = "signedIn")]
        signed_in: ::std::string::String,
    },
    ///The passkey signed this ledger at the member's first visit to the account, whatever the age of the sign-in. A reader checks the signature, and refuses the event where it does not verify.
    #[serde(rename = "passkey")]
    Passkey {
        ///The passkey's signature at the visit: an `sshsig` in `timber-key` by the event's key over the lines `timber-key/1`, `first-key`, the domain's digest and the member, which is the key's proof.
        signature: Sshsig,
        ///When the visit's sign-in was made. It proves nothing here.
        #[serde(rename = "signedIn")]
        signed_in: ::std::string::String,
    },
}
impl ::livestore_schema::SchemaType for Code {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Credential {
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
impl ::livestore_schema::SchemaType for Giver {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("is", ::livestore_schema::value_schema::literal("membership")),
                (
                    "signedIn",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("is", ::livestore_schema::value_schema::literal("member")),
                ("member", <Member as ::livestore_schema::SchemaType>::schema()),
                (
                    "previous",
                    <::std::option::Option<
                        ::std::string::String,
                    > as ::livestore_schema::SchemaType>::schema(),
                ),
                ("signature", <Sshsig as ::livestore_schema::SchemaType>::schema()),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for Grantee {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("is", ::livestore_schema::value_schema::literal("member")),
                ("member", <Member as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("is", ::livestore_schema::value_schema::literal("guest")),
                ("member", <Member as ::livestore_schema::SchemaType>::schema()),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("is", ::livestore_schema::value_schema::literal("team")),
                ("team", <Team as ::livestore_schema::SchemaType>::schema()),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for HeadWriter {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("is", ::livestore_schema::value_schema::literal("cloud")),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("is", ::livestore_schema::value_schema::literal("host")),
                ("host", <Host as ::livestore_schema::SchemaType>::schema()),
            ]),
        ])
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
impl ::livestore_schema::SchemaType for KmsKey {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Machine {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for MachineKey {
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
impl ::livestore_schema::SchemaType for PasskeyKey {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for PersonKey {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for PlainKeyPolicyChangedSetting {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["forbidden", "allowed"])
    }
}
impl ::livestore_schema::SchemaType for Question {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Remover {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("is", <RemoverIs as ::livestore_schema::SchemaType>::schema()),
            ("member", <Member as ::livestore_schema::SchemaType>::schema()),
            ("signature", <Sshsig as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for RemoverIs {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["member"])
    }
}
impl ::livestore_schema::SchemaType for Role {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Root {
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
                ("store", <StoreId as ::livestore_schema::SchemaType>::schema()),
                ("time", <Time as ::livestore_schema::SchemaType>::schema()),
            ]),
        ])
    }
}
impl ::livestore_schema::SchemaType for Signer {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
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
impl ::livestore_schema::SchemaType for StoreDrive {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for StoreId {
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
impl ::livestore_schema::SchemaType for Voucher {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::union([
            ::livestore_schema::value_schema::struct_([
                ("is", ::livestore_schema::value_schema::literal("sign_in")),
                (
                    "signedIn",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
            ::livestore_schema::value_schema::struct_([
                ("is", ::livestore_schema::value_schema::literal("passkey")),
                ("signature", <Sshsig as ::livestore_schema::SchemaType>::schema()),
                (
                    "signedIn",
                    <::std::string::String as ::livestore_schema::SchemaType>::schema(),
                ),
            ]),
        ])
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 1,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What the ledger's events share. Where who stands for an event decides whether it needs a proof, the event has one required field that says so, an object whose `is` names its kind: a first key's `vouchedBy`, a role's `givenBy`, a head's `writtenBy` and a host's key's revocation's `removedBy`. Whom a drive's access names is such a field too, `to`. An event that lacks the field, mixes the fields of two kinds or names a kind that is none does not decode. A person's key, a member's or a local domain's owner's, is `person_key`, which may be a plain `ssh-ed25519` key; a first key is a passkey's alone, `passkey_key`. A head's store is a store's name, `store`, and its drive a drive's id or `local`, `store_drive`; every other event's drive is `drive`, and a sync's statement names a store by its id, `store_id`. No example was signed with a person's own key. Each signature of an example is over its message, built from the event's fields and its domain's digest, by a key made in software whose private half was not kept, but a host's, which RFC 8032's first test key signs, whose private half the RFC publishes. `ssh-keygen -Y check-novalidate` accepted each `sshsig` over its message, in its namespace, when it was committed. The namespace is `timber-key` for a key's event, a host's removal and a local domain's join, `timber-grant` for a role's, a team's and a drive's access event and a drive's start, and `timber-claim` for a drive's retirement.\\n\\nThe account's domain in the examples is `sha256:b79633cacba3e9fba12465963784d2b9013a8d95c14ab79dc3334b3b556ba6ef`, and `mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b` is its owner. Its ledger is not given whole, so that digest, and each `previous` and `head` of an event of that domain, is text that the signatures cover and the leaf of no entry given here. A sign-in vouches for a first key's first two examples. Its last two are of two members new to the account, each signed by the first key itself, a passkey of `app.boomdrive.dev`, as a browser's WebAuthn assertion signs, at `https://app.boomdrive.dev` with the person present and verified. A role's examples that a membership gives are ones that the ledger's object wrote, and nobody signed them; the owner's passkey signs the others, one of which has null in `previous` and an empty line in its place in the message. The team's examples are one team's chain, in this order: a make, a rename, an addition of a member, a removal of that member and a removal of the team. The drive access examples are one drive's chain, on the drive of `v1.DriveStarted`'s first example: a first grant of `member` to that team, a grant of `operator` to the member of the role events' examples, a change of that member's role to `reviewer`, a grant of `viewer` to a guest, and a removal of the team's grant. The retirement's examples are an ask of that drive and its answer, whose signature is over the DSSE encoding of its in-toto statement. The owner signs each of these, the team's, the drive access's and the retirement's by three security keys. The owner also signs the machine `deploy`'s first key and its revocation.\\n\\nA host's key's examples are an attach at `https://app.boomdrive.dev`, over the digest of a code whose secret was not kept, naming the member; a connection, naming a previous key event and no member; and a sync of `ledger_0f8fad5b-d9cb-469f-a165-70867728950e`, naming the member. The bytes of each one's context are committed beside the test that rebuilds them.\\n\\nThree local domains stand in the examples, each named by the leaf of its first entry, which is its owner's id. Each entry's leaf hashes the client `timber-ledger-local` and the session `60d83547-2b8f-4c40-80ca-3241b8eae193`, but the third's, `timber-init` and `local`.\\n\\nThe first, `sha256:2d98440b243e1819eec631638d963551139563411df0c84ceef7e032865f988a`, is of an owner with two security keys. Its ledger has seven entries: 1 the domain made; 2 the owner's second key, signed by the first; 3 the machine `deploy`'s first key; 4 a store's head; 5 `deploy`'s later key in AWS KMS, signed by the second key; 6 the second key revoked by the first; 7 the first key revoked by itself. Entry 4 is `v1.HeadWritten`'s second example. Entry 3 is no example, so the `previous` of entry 5 names a leaf whose entry is not given here. The ARN names AWS's documented example account.\\n\\nThe second, `sha256:f2207c914758dbc0a23ebe6b43df0d6b0ea3caed9b5fa437df9b34c73cec6eb3`, is of an owner with two plain keys: entry 1 is the domain made by the first key, entry 2 the second key, signed by the first, and entry 3 the first key revoked by the second.\\n\\nThe third, `sha256:4c4d98cce4bbc3b45a79d602622129bdf42a9ee8307d6788c3925c31ca658e99`, has one entry, which the host's calls give as the example of a ledger carried to the cloud. `v1.LocalDomainJoined`'s example joins it to the account's domain at its head of size 1, for that owner: the local owner's security key signs it and the member's security key countersigns it.\\n\\nNo event of an account's setting of plain keys holds an example: a touch makes its signature in any entry that the cloud writes, and a key in software that marks its signature as a touch's would sign one with no person present. The text of its message is committed beside its builder's tests.\",\n  \"$defs\": {\n    \"store\": {\n      \"description\": \"A store, by its name as a store's id writes it: 1 to 32 lowercase letters and digits, starting with a letter.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[a-z][a-z0-9]{0,31}$\"\n    },\n    \"store_drive\": {\n      \"description\": \"The store's drive, by its id as a store's id writes it, or `local` for a store of the host's own drive.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    },\n    \"host\": {\n      \"description\": \"A host, by its id as the cloud names it: hst- and 32 hexadecimal digits in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^hst-[0-9a-f]{32}$\"\n    },\n    \"root\": {\n      \"description\": \"A tree's root, the 32 bytes of its SHA-256 hash in base64 with its padding, as a checkpoint writes it.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[A-Za-z0-9+/]{42}[AEIMQUYcgkosw048]=$\"\n    },\n    \"member\": {\n      \"description\": \"A member, by the id the cloud minted for them: mbr- and a UUID in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^mbr-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$\"\n    },\n    \"remover\": {\n      \"description\": \"Who removed a host, named in `is`: a member, who signed the removal. A reader checks the signature, and refuses the event where it does not verify.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"is\",\n        \"member\",\n        \"signature\"\n      ],\n      \"properties\": {\n        \"is\": {\n          \"const\": \"member\"\n        },\n        \"member\": {\n          \"description\": \"The member who removed the host, who signed it.\",\n          \"$ref\": \"#/$defs/member\"\n        },\n        \"signature\": {\n          \"description\": \"The removal, signed by a key that stands for the member: an `sshsig` in `timber-key` over the lines `timber-key/1`, `host-revoked`, the domain's digest, the host, the key, `previous` and the member.\",\n          \"$ref\": \"#/$defs/sshsig\"\n        }\n      }\n    },\n    \"credential\": {\n      \"description\": \"A passkey's credential id in base64url with no padding: 1 to 1364 characters, the most that WebAuthn's 1,023 bytes give.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 1364,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    },\n    \"passkey_key\": {\n      \"description\": \"A passkey's key as OpenSSH writes it: `sk-ecdsa-sha2-nistp256@openssh.com` or `sk-ssh-ed25519@openssh.com`, a space, and the base64 of its blob, with no comment.\",\n      \"type\": \"string\",\n      \"pattern\": \"^(sk-ecdsa-sha2-nistp256|sk-ssh-ed25519)@openssh\\\\.com [A-Za-z0-9+/]+={0,2}$\"\n    },\n    \"person_key\": {\n      \"description\": \"A person's key, a member's or a local domain's owner's, as OpenSSH writes it, with no comment: a security key's or a passkey's, `sk-ecdsa-sha2-nistp256@openssh.com` or `sk-ssh-ed25519@openssh.com`, a space and the base64 of its blob; or a plain SSH key's, `ssh-ed25519`, a space, and the base64 of the key type and the key's 32 bytes.\",\n      \"type\": \"string\",\n      \"pattern\": \"^((sk-ecdsa-sha2-nistp256|sk-ssh-ed25519)@openssh\\\\.com [A-Za-z0-9+/]+={0,2}|ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI[A-Za-z0-9+/]{43})$\"\n    },\n    \"host_key\": {\n      \"description\": \"A host's Ed25519 key as OpenSSH writes it: `ssh-ed25519`, a space, and the base64 of the key type and the key's 32 bytes.\",\n      \"type\": \"string\",\n      \"pattern\": \"^ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI[A-Za-z0-9+/]{43}$\"\n    },\n    \"code\": {\n      \"description\": \"An attach code, by its id: a UUID in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$\"\n    },\n    \"digest\": {\n      \"description\": \"An event's digest: `sha256:` and the lowercase hex of its entry's leaf in the ledger's tree, which every copy of the ledger computes alike.\",\n      \"type\": \"string\",\n      \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n    },\n    \"size\": {\n      \"description\": \"The size of the ledger that a signer read: the number of its last entry, at least 1.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"sshsig\": {\n      \"description\": \"A person's signature: an armored `sshsig`, as `ssh-keygen -Y sign` writes it, each line of base64 at most 76 characters, at most 4,096 characters in all.\",\n      \"type\": \"string\",\n      \"maxLength\": 4096,\n      \"pattern\": \"^-----BEGIN SSH SIGNATURE-----\\n(?:[A-Za-z0-9+/=]{1,76}\\n)+-----END SSH SIGNATURE-----\\n?$\"\n    },\n    \"role\": {\n      \"description\": \"A role, by its slug as the roles' definition names it: a lowercase letter and then up to 47 lowercase letters, digits or hyphens. The ledger's object takes only a role that the definition holds.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[a-z][a-z0-9-]{0,47}$\"\n    },\n    \"machine\": {\n      \"description\": \"A machine, by its name in its domain, as `timber keys add --machine` takes it: a lowercase letter, then up to 62 lowercase letters, digits and hyphens.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[a-z][a-z0-9-]{0,62}$\"\n    },\n    \"machine_key\": {\n      \"description\": \"A machine's key as OpenSSH writes it: `ssh-ed25519`, a space, and the base64 of the key type and the key's 32 bytes; or `ecdsa-sha2-nistp256`, a space, and the base64 of the key type, the curve and the key's uncompressed point.\",\n      \"type\": \"string\",\n      \"pattern\": \"^(ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI[A-Za-z0-9+/]{43}|ecdsa-sha2-nistp256 AAAAE2VjZHNhLXNoYTItbmlzdHAyNTYAAAAIbmlzdHAyNTYAAABBB[A-Za-z0-9+/]{85}[AEIMQUYcgkosw048]=)$\"\n    },\n    \"kms_key\": {\n      \"description\": \"A key in AWS KMS, by its ARN: `arn:aws:kms:`, its region, its account's 12 digits, and `key/` and the key's id, a UUID or a multi-Region key's `mrk-` id, in lower case. An alias is refused.\",\n      \"type\": \"string\",\n      \"pattern\": \"^arn:aws:kms:[a-z]{2}(-[a-z]+)+-[0-9]+:[0-9]{12}:key/([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}|mrk-[0-9a-f]{32})$\"\n    },\n    \"signer\": {\n      \"description\": \"Who signed a machine's key event: in an account's ledger, a member, by the id the cloud minted for them, mbr- and a UUID in lower case; in a local domain's, its owner, by their id, the domain's digest, `sha256:` and 64 hexadecimal digits in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^(mbr-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}|sha256:[0-9a-f]{64})$\"\n    },\n    \"team\": {\n      \"description\": \"A team, by the id its make's signer minted for it: team- and a UUID in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^team-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$\"\n    },\n    \"team_name\": {\n      \"description\": \"A team's name, one word unique among the Account's standing teams, which a file writes after `@`: a lowercase letter and then up to 47 lowercase letters, digits or hyphens.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[a-z][a-z0-9-]{0,47}$\"\n    },\n    \"team_description\": {\n      \"description\": \"What a team does, in one line: up to 200 characters with no character below U+0020 and no U+007F, or empty.\",\n      \"type\": \"string\",\n      \"maxLength\": 200,\n      \"pattern\": \"^[^\\\\x00-\\\\x1f\\\\x7f]*$\"\n    },\n    \"drive\": {\n      \"description\": \"A drive, by its id as `v1.DriveStarted` names it: a UUID in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$\"\n    },\n    \"grantee\": {\n      \"description\": \"Whom a drive's access names, named in `is`: a member of the account, a guest or a team. The signer signs which, so that an entry signed for a member never counts as one for a guest.\",\n      \"oneOf\": [\n        {\n          \"description\": \"A member. A grant names one who holds a role in the ledger: a reader refuses a `v1.DriveAccessGranted` where the ledger holds no role of them at its place, as after their role is removed. A `v1.DriveAccessRemoved` names them so where the standing grant does, whatever role they hold by then.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\n            \"is\",\n            \"member\"\n          ],\n          \"properties\": {\n            \"is\": {\n              \"const\": \"member\"\n            },\n            \"member\": {\n              \"description\": \"The member.\",\n              \"$ref\": \"#/$defs/member\"\n            }\n          }\n        },\n        {\n          \"description\": \"A guest. A grant names one who holds no role in the ledger: a reader refuses a `v1.DriveAccessGranted` where the ledger holds a role of them at its place. A `v1.DriveAccessRemoved` names them so where the standing grant does, whatever role they hold by then.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\n            \"is\",\n            \"member\"\n          ],\n          \"properties\": {\n            \"is\": {\n              \"const\": \"guest\"\n            },\n            \"member\": {\n              \"description\": \"The guest, by the id the cloud minted for them, as it mints a member's.\",\n              \"$ref\": \"#/$defs/member\"\n            }\n          }\n        },\n        {\n          \"description\": \"A team of the account.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\n            \"is\",\n            \"team\"\n          ],\n          \"properties\": {\n            \"is\": {\n              \"const\": \"team\"\n            },\n            \"team\": {\n              \"description\": \"The team.\",\n              \"$ref\": \"#/$defs/team\"\n            }\n          }\n        }\n      ]\n    },\n    \"question\": {\n      \"description\": \"A question of a drive's retirement, by the id its asker minted for it: a UUID of version 7 in lower case, as flume names a question, which sorts by the time it was asked.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"origin\": {\n      \"description\": \"The cloud's origin that a host's signature binds: a URL's scheme, `://` and host, with its port only where it is not the scheme's, in lower case and with no path.\",\n      \"type\": \"string\",\n      \"maxLength\": 255,\n      \"pattern\": \"^https?://(?:[a-z0-9.-]+|\\\\[[0-9a-f:]+\\\\])(?::[0-9]{1,5})?$\"\n    },\n    \"time\": {\n      \"description\": \"The statement's time, in seconds since the epoch, as the digits its header carried.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9]{1,12}$\"\n    },\n    \"nonce\": {\n      \"description\": \"A statement's nonce: its 16 bytes in base64url with no padding, as the statement's header carried it.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[A-Za-z0-9_-]{21}[AQgw]$\"\n    },\n    \"signature\": {\n      \"description\": \"A host's Ed25519 signature: its 64 bytes in base64url with no padding, as the protocol writes it.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[A-Za-z0-9_-]{85}[AEIMQUYcgkosw048]$\"\n    },\n    \"store_id\": {\n      \"description\": \"The store that a sync's statement opens, by its id: a store's name, an underscore and a drive's or an account's id.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[a-z][a-z0-9]{0,31}_[A-Za-z0-9_-]{1,128}$\"\n    },\n    \"signed\": {\n      \"description\": \"A host's signature of one call by its key, and what that call's context binds beside the key, from which every copy rebuilds the bytes it signed: `boomdrive.v1` and the call's name, then each field after a NUL byte.\",\n      \"oneOf\": [\n        {\n          \"description\": \"The host's attach: its context is `boomdrive.v1 attach`, the origin, the code's digest and the key's 32 bytes.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\n            \"call\",\n            \"origin\",\n            \"digest\",\n            \"signature\"\n          ],\n          \"properties\": {\n            \"call\": {\n              \"const\": \"attach\"\n            },\n            \"origin\": {\n              \"$ref\": \"#/$defs/origin\"\n            },\n            \"digest\": {\n              \"description\": \"The attach code's digest: `sha256:` and the lowercase hex of the SHA-256 of the code's bytes as its bearer carried them.\",\n              \"type\": \"string\",\n              \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n            },\n            \"signature\": {\n              \"$ref\": \"#/$defs/signature\"\n            }\n          }\n        },\n        {\n          \"description\": \"The host's connection of `flume host`: its context is `boomdrive.v1 connect`, the origin, the key's 32 bytes, the time's digits and the nonce's 16 bytes.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\n            \"call\",\n            \"origin\",\n            \"time\",\n            \"nonce\",\n            \"signature\"\n          ],\n          \"properties\": {\n            \"call\": {\n              \"const\": \"connect\"\n            },\n            \"origin\": {\n              \"$ref\": \"#/$defs/origin\"\n            },\n            \"time\": {\n              \"$ref\": \"#/$defs/time\"\n            },\n            \"nonce\": {\n              \"$ref\": \"#/$defs/nonce\"\n            },\n            \"signature\": {\n              \"$ref\": \"#/$defs/signature\"\n            }\n          }\n        },\n        {\n          \"description\": \"The host's ask of a sync token: its context is `boomdrive.v1 sync`, the origin, the key's 32 bytes, the time's digits, the nonce's 16 bytes and the store's id.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\n            \"call\",\n            \"origin\",\n            \"time\",\n            \"nonce\",\n            \"store\",\n            \"signature\"\n          ],\n          \"properties\": {\n            \"call\": {\n              \"const\": \"sync\"\n            },\n            \"origin\": {\n              \"$ref\": \"#/$defs/origin\"\n            },\n            \"time\": {\n              \"$ref\": \"#/$defs/time\"\n            },\n            \"nonce\": {\n              \"$ref\": \"#/$defs/nonce\"\n            },\n            \"store\": {\n              \"$ref\": \"#/$defs/store_id\"\n            },\n            \"signature\": {\n              \"$ref\": \"#/$defs/signature\"\n            }\n          }\n        }\n      ]\n    },\n    \"voucher\": {\n      \"description\": \"What vouches for a member's first key, named in `is`: the member's sign-in alone, or the passkey's own signature.\",\n      \"oneOf\": [\n        {\n          \"description\": \"The member's sign-in vouches for the key, and nobody signed. The ledger's object writes it only within ten minutes of that sign-in.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\n            \"is\",\n            \"signedIn\"\n          ],\n          \"properties\": {\n            \"is\": {\n              \"const\": \"sign_in\"\n            },\n            \"signedIn\": {\n              \"description\": \"When the member's sign-in was made: the key's one proof.\",\n              \"type\": \"string\",\n              \"format\": \"date-time\"\n            }\n          }\n        },\n        {\n          \"description\": \"The passkey signed this ledger at the member's first visit to the account, whatever the age of the sign-in. A reader checks the signature, and refuses the event where it does not verify.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\n            \"is\",\n            \"signedIn\",\n            \"signature\"\n          ],\n          \"properties\": {\n            \"is\": {\n              \"const\": \"passkey\"\n            },\n            \"signedIn\": {\n              \"description\": \"When the visit's sign-in was made. It proves nothing here.\",\n              \"type\": \"string\",\n              \"format\": \"date-time\"\n            },\n            \"signature\": {\n              \"description\": \"The passkey's signature at the visit: an `sshsig` in `timber-key` by the event's key over the lines `timber-key/1`, `first-key`, the domain's digest and the member, which is the key's proof.\",\n              \"$ref\": \"#/$defs/sshsig\"\n            }\n          }\n        }\n      ]\n    },\n    \"giver\": {\n      \"description\": \"Who gives a member a role, named in `is`: the member's own membership, or a member who signed the grant.\",\n      \"oneOf\": [\n        {\n          \"description\": \"The role of the member's membership, which the ledger's object wrote at their own entry into the Account, whatever the age of the sign-in. Nobody signed it. It is the member's first role event, and a reader refuses one that follows any role event of the member.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\n            \"is\",\n            \"signedIn\"\n          ],\n          \"properties\": {\n            \"is\": {\n              \"const\": \"membership\"\n            },\n            \"signedIn\": {\n              \"description\": \"When the sign-in of the member's entry was made.\",\n              \"type\": \"string\",\n              \"format\": \"date-time\"\n            }\n          }\n        },\n        {\n          \"description\": \"A member whose role in the ledger grants roles, who asked for the grant and signed it. A reader checks the signature, and refuses the event where it does not verify.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\n            \"is\",\n            \"member\",\n            \"previous\",\n            \"signature\"\n          ],\n          \"properties\": {\n            \"is\": {\n              \"const\": \"member\"\n            },\n            \"member\": {\n              \"description\": \"The member who granted it, who signed it.\",\n              \"$ref\": \"#/$defs/member\"\n            },\n            \"previous\": {\n              \"description\": \"The digest of the previous role event of the member whose role it gives, the leaf of its entry: the place in their chain of role events the entry was signed for. It is null where the grant is their first role event.\",\n              \"type\": [\n                \"string\",\n                \"null\"\n              ],\n              \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n            },\n            \"signature\": {\n              \"description\": \"The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `role-granted`, the domain's digest, the member whose role it gives, the role, `previous` or an empty line where it is null, and the signer.\",\n              \"$ref\": \"#/$defs/sshsig\"\n            }\n          }\n        }\n      ]\n    },\n    \"head_writer\": {\n      \"description\": \"Who wrote a store's head, named in `is`: the store's object in the cloud, or a host.\",\n      \"oneOf\": [\n        {\n          \"description\": \"The store's object in the cloud wrote it, in an hour that the head moved. No client pushes it, its drive is one the cloud keeps, never `local`, and a local domain's own ledger takes none.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\n            \"is\"\n          ],\n          \"properties\": {\n            \"is\": {\n              \"const\": \"cloud\"\n            }\n          }\n        },\n        {\n          \"description\": \"The tool that keeps the store on a host wrote it after a signed act, and that host alone pushes it.\",\n          \"type\": \"object\",\n          \"additionalProperties\": false,\n          \"required\": [\n            \"is\",\n            \"host\"\n          ],\n          \"properties\": {\n            \"is\": {\n              \"const\": \"host\"\n            },\n            \"host\": {\n              \"description\": \"The host that wrote the head, which pushes it.\",\n              \"$ref\": \"#/$defs/host\"\n            }\n          }\n        }\n      ]\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "DriveAccessGranted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A drive's access granted\",\n  \"description\": \"A role on one drive given to a member, a guest or a team in the account's ledger, or the role of their standing grant on it changed, which the ledger's object writes at the asking of a member whose role in the ledger grants a drive's access, after it checks the entry, and no client pushes: the drive, whom it grants, a member, a guest or a team, the role, the member who signed it, the digest of the drive's last access event, absent from the drive's first, the signer's signature, and when it was written. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"boomdrive.access.grant\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"drive\",\n    \"to\",\n    \"role\",\n    \"by\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"drive\": {\n      \"description\": \"The drive, by its id as its start names it, which the ledger holds the start of.\",\n      \"$ref\": \"shared.schema.json#/$defs/drive\"\n    },\n    \"to\": {\n      \"description\": \"Whom it grants, named in `is`: a member who holds a role in the ledger, a guest, who holds none, or a standing team.\",\n      \"$ref\": \"shared.schema.json#/$defs/grantee\"\n    },\n    \"role\": {\n      \"description\": \"The role it gives on the drive, by its slug: a role the definition holds, and not the one the standing grant to the same person or team holds.\",\n      \"$ref\": \"shared.schema.json#/$defs/role\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the drive's last access event, the leaf of its entry: the place in the drive's chain of access events the entry was signed for. The drive's first access event names none.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"by\": {\n      \"description\": \"The member who signed it: a member whose role in the ledger grants a drive's access.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `drive-access-granted`, the domain's digest, the drive, `is` of `to`, the member or the team that `to` names, the role, `previous` or an empty line for the drive's first, and `by`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the grant was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"drive\": \"0bc8f58a-dcdf-80a9-974d-71196d4a35ed\",\n      \"to\": {\n        \"is\": \"team\",\n        \"team\": \"team-4c2a9e71-0b3d-4f58-9a6e-2d17c8b5f304\"\n      },\n      \"role\": \"member\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgOku1Nh\\nLcPYq+EceWM2S8KCxE+a1XqXKVYuv3Hl/1og0AAAAEc3NoOgAAAAx0aW1iZXItZ3JhbnQA\\nAAAAAAAABnNoYTUxMgAAAGcAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAABAx1\\nVJpblr0EGzYuGwOgaR+AfJULQtGD68ioYaH790Q8eIEAi1NXtXGfNty9jWmb1F1PRcNhMz\\nmnIQfhBvqkTGDwEAAAAB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T15:00:00Z\"\n    },\n    {\n      \"drive\": \"0bc8f58a-dcdf-80a9-974d-71196d4a35ed\",\n      \"to\": {\n        \"is\": \"member\",\n        \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\"\n      },\n      \"role\": \"operator\",\n      \"previous\": \"sha256:17dfebbb0589191e2592d37b80004679cd0aed4f710d35fadc3a697537abc21f\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgOku1Nh\\nLcPYq+EceWM2S8KCxE+a1XqXKVYuv3Hl/1og0AAAAEc3NoOgAAAAx0aW1iZXItZ3JhbnQA\\nAAAAAAAABnNoYTUxMgAAAGcAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAABAwn\\ns7DbcMe7E2bFiH7wccTa29wpu5eN+hCtAJGykjo+YUVKyJdkLRjzLu5wGHDUq3rXwO4Afd\\nNm0bnYvjspmKAAEAAAAB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T15:10:00Z\"\n    },\n    {\n      \"drive\": \"0bc8f58a-dcdf-80a9-974d-71196d4a35ed\",\n      \"to\": {\n        \"is\": \"member\",\n        \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\"\n      },\n      \"role\": \"reviewer\",\n      \"previous\": \"sha256:9e75d6f970c8536cd76ac3a57b45eb1ad08614183dcb7ffd18a0b1aa374c4b0f\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgOku1Nh\\nLcPYq+EceWM2S8KCxE+a1XqXKVYuv3Hl/1og0AAAAEc3NoOgAAAAx0aW1iZXItZ3JhbnQA\\nAAAAAAAABnNoYTUxMgAAAGcAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAABACX\\nNLfGfvBQbUJYtEiXPuz+mZpocfu6KhZqK0pooWa20T8b8TccjNUfy0pk5an2L8U0IOiTL8\\nIUE3NK8kdDr8CAEAAAAB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T15:20:00Z\"\n    },\n    {\n      \"drive\": \"0bc8f58a-dcdf-80a9-974d-71196d4a35ed\",\n      \"to\": {\n        \"is\": \"guest\",\n        \"member\": \"mbr-f83b23a4-eee4-4621-ba89-9819b47b7611\"\n      },\n      \"role\": \"viewer\",\n      \"previous\": \"sha256:7aa915bb0b7fd44647ec8579d62808c8935dcd043bf78307340e3abf1a15630a\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgOku1Nh\\nLcPYq+EceWM2S8KCxE+a1XqXKVYuv3Hl/1og0AAAAEc3NoOgAAAAx0aW1iZXItZ3JhbnQA\\nAAAAAAAABnNoYTUxMgAAAGcAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAABAZH\\nPZRV0od8r/A+8/Ro1Jwp6U0EsOCCOhfmYcesCFW3u8HKbJxDCoetzTgoNrapwzeM+x6LLI\\nYJc0vp+garA4BgEAAAAB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T15:25:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "DriveAccessRemoved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A drive's access removed\",\n  \"description\": \"A member's, a guest's or a team's standing grant on one drive ended in the account's ledger, which the ledger's object writes at the asking of a member whose role in the ledger grants a drive's access, after it checks the entry, and no client pushes: the drive, the member, the guest or the team whose grant it ends, the member who signed it, the digest of the drive's last access event, the signer's signature, and when it was written. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"boomdrive.access.grant\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"drive\",\n    \"to\",\n    \"previous\",\n    \"by\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"drive\": {\n      \"description\": \"The drive, by its id as its start names it, which the ledger holds the start of.\",\n      \"$ref\": \"shared.schema.json#/$defs/drive\"\n    },\n    \"to\": {\n      \"description\": \"Whose standing grant on the drive it ends, named in `is` as that grant names them, whatever role they hold in the ledger by then: a member, a guest or a team. A removal that names no standing grant ends nothing.\",\n      \"$ref\": \"shared.schema.json#/$defs/grantee\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the drive's last access event, the leaf of its entry: the place in the drive's chain of access events the entry was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"by\": {\n      \"description\": \"The member who signed it: a member whose role in the ledger grants a drive's access.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `drive-access-removed`, the domain's digest, the drive, `is` of `to`, the member or the team that `to` names, `previous` and `by`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the removal was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"drive\": \"0bc8f58a-dcdf-80a9-974d-71196d4a35ed\",\n      \"to\": {\n        \"is\": \"team\",\n        \"team\": \"team-4c2a9e71-0b3d-4f58-9a6e-2d17c8b5f304\"\n      },\n      \"previous\": \"sha256:a5609fe3d965b6a26242e345e0f6cc5142c15251878d92dd07df40b4901eaba7\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgOku1Nh\\nLcPYq+EceWM2S8KCxE+a1XqXKVYuv3Hl/1og0AAAAEc3NoOgAAAAx0aW1iZXItZ3JhbnQA\\nAAAAAAAABnNoYTUxMgAAAGcAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAABAPH\\nFZ/teLrNJhJoA37MO0T9AFVBAoL2uX3xkyqbiJgaS6RY00VNKHevNx8XErrWT6AF6OZMY5\\nAwUiZhYEgbjqAgEAAAAB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T15:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "DriveRetired",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A drive retired\",\n  \"description\": \"A drive retired in the account's ledger by a member's signed answer to the question of its retirement, which the ledger's object writes at the asking of a member whose role in the ledger retires a drive, after it checks the entry, and no client pushes: the drive, the question it answers, the digest of the leaf of that question's ask, the member who signed it, the signer's signature, and when it was written. The signature is in `timber-claim`, over the DSSE encoding of an in-toto statement built from the event's fields and the domain's digest, so every copy checks it again. The ledger's object deletes the drive's key in the transaction that writes it.\",\n  \"x-permission\": \"boomdrive.drive.retire\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"drive\",\n    \"question\",\n    \"asked\",\n    \"by\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"drive\": {\n      \"description\": \"The drive, by its id as its start names it, which the ledger holds the start of.\",\n      \"$ref\": \"shared.schema.json#/$defs/drive\"\n    },\n    \"question\": {\n      \"description\": \"The question it answers, by its id: the drive's question that stands, which its ask named.\",\n      \"$ref\": \"shared.schema.json#/$defs/question\"\n    },\n    \"asked\": {\n      \"description\": \"The digest of the question's ask, the leaf of its entry: the ask the answer was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"by\": {\n      \"description\": \"The member who signed it: a member whose role in the ledger retires a drive.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"signature\": {\n      \"description\": \"The answer, signed by a key that stands for its signer: an `sshsig` in `timber-claim` over `DSSEv1 28 application/vnd.in-toto+json <length> <statement>`, the statement the canonical JSON of an in-toto statement whose subject is the question, by its id and `asked`, whose predicate type is `https://boomdrive.dev/claim/drive-retired/v1`, and whose predicate names `by`, the domain's digest, the drive and the question.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the retirement was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"drive\": \"0bc8f58a-dcdf-80a9-974d-71196d4a35ed\",\n      \"question\": \"01a27548-4400-7e01-a784-5d698e9bd338\",\n      \"asked\": \"sha256:ce64b1b0465d8a1cb191601264afa8f5998c135cf898e8927dfc7040eb83ba06\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAg3wo6FP\\nyP83iQkWRyUurxU5D6cTL5lj89x4n6Qx/28x4AAAAEc3NoOgAAAAx0aW1iZXItY2xhaW0A\\nAAAAAAAABnNoYTUxMgAAAGcAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAABA6P\\n2c0ZtUha+DzagKSi193BA85yme1cQE/pyftpXJvDaPmHWbARSPuiOIZx88NKBn6vvr2YZ2\\nMv4e+onGxRBfCgEAAAAB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T16:10:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "DriveRetirementAsked",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A drive's retirement asked\",\n  \"description\": \"A question raised in the account's ledger, of whether a drive is retired, which the ledger's object writes at the asking of a member whose role in the ledger retires a drive, after it checks the ask, and no client pushes: the question's id, the drive, the member who asked, and when it was written. It carries no signature: it decides nothing, and only an owner's signed answer to the question, `v1.DriveRetired`, retires the drive.\",\n  \"x-permission\": \"boomdrive.drive.retire\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"question\",\n    \"drive\",\n    \"by\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"question\": {\n      \"description\": \"The question, by the id its asker minted for it, a UUID of version 7, which sorts by the time it was asked.\",\n      \"$ref\": \"shared.schema.json#/$defs/question\"\n    },\n    \"drive\": {\n      \"description\": \"The drive, by its id as its start names it, which the ledger holds the start of and has not retired.\",\n      \"$ref\": \"shared.schema.json#/$defs/drive\"\n    },\n    \"by\": {\n      \"description\": \"The member who asked: a member whose role in the ledger retires a drive.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"at\": {\n      \"description\": \"When the ask was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"question\": \"01a27548-4400-7e01-a784-5d698e9bd338\",\n      \"drive\": \"0bc8f58a-dcdf-80a9-974d-71196d4a35ed\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"at\": \"2026-12-14T16:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "DriveStarted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A drive started\",\n  \"description\": \"A drive's start in the account's ledger, which the ledger's object writes at the member's own asking, after it checks the entry, and no client pushes: the drive, the member who started it, their signature, and when it was written. The signature is an `sshsig` in `timber-grant`, by a key that stands for the member, over the lines `timber-grant/1`, `drive-started`, the domain's digest, the drive and the member, so every copy checks it again.\",\n  \"x-permission\": \"boomdrive.drive.create\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"drive\",\n    \"member\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"drive\": {\n      \"description\": \"The drive started, by the id it was made with: a UUID in lower case, which the cloud derives from the Account, the member and the start for a drive it makes, or which a host gave a drive it made and the cloud took at the drive's join.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$\"\n    },\n    \"member\": {\n      \"description\": \"The member who started the drive, who asked for it.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"signature\": {\n      \"description\": \"The start, signed by a key that stands for the member: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `drive-started`, the domain's digest, the drive and the member.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the start was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"drive\": \"0bc8f58a-dcdf-80a9-974d-71196d4a35ed\",\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgr0L9GX\\n3NrFArCiLGeNyUJT5b8/NJx6YxOkNWkVulWMoAAAAEc3NoOgAAAAx0aW1iZXItZ3JhbnQA\\nAAAAAAAABnNoYTUxMgAAAGcAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAABAil\\nuqI4RBv9VUQK/vnx/RyMiadOm03AWDugPJTSJbo75l9wLUh6+JioUB4a7hT+TmkHJFfhH9\\nKyOt2NaZZ5FHCgEAAAAB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T09:20:00Z\"\n    },\n    {\n      \"drive\": \"a3459958-b39d-8194-9de9-dbc3599bef7f\",\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgr0L9GX\\n3NrFArCiLGeNyUJT5b8/NJx6YxOkNWkVulWMoAAAAEc3NoOgAAAAx0aW1iZXItZ3JhbnQA\\nAAAAAAAABnNoYTUxMgAAAGcAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAABA9H\\n0DmZLv9mKGFjKf1QoCFPwNwS+rW75O5sSbFrm5ODX92BvpYIZ9ZarsL03rM3ub10JtTAPo\\npIl5I9zNLr/3DwEAAAAB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T11:05:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "FirstKeyRegistered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A member's first key registered\",\n  \"description\": \"A member's first key in the account's ledger, which the ledger's object writes and no client pushes: the member, the passkey's credential, its key in OpenSSH's form, what vouches for it, and when it was written. It opens the member's chain of key events. `vouchedBy` says what stands for the key. Where it is `sign_in`, the member's sign-in vouches for the key, and the ledger's object writes it only within ten minutes of that sign-in. Where it is `passkey`, the passkey stands for the member in another of their ledgers and signed this one at their first visit to the account, whatever the age of the sign-in: the signature is in `timber-key`, over a message of the domain's digest and the member, so every copy checks it again.\",\n  \"x-permission\": \"boomdrive.read\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"member\",\n    \"credential\",\n    \"key\",\n    \"vouchedBy\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"member\": {\n      \"description\": \"The member whose first key it is, who asked for it.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"credential\": {\n      \"description\": \"The passkey's credential id.\",\n      \"$ref\": \"shared.schema.json#/$defs/credential\"\n    },\n    \"key\": {\n      \"description\": \"The passkey's public key in OpenSSH's form, its application the relying party that made it.\",\n      \"$ref\": \"shared.schema.json#/$defs/passkey_key\"\n    },\n    \"vouchedBy\": {\n      \"description\": \"What vouches for the key: the member's sign-in, or the passkey's own signature.\",\n      \"$ref\": \"shared.schema.json#/$defs/voucher\"\n    },\n    \"at\": {\n      \"description\": \"When the first key was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"member\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"credential\": \"Xq9VWm1QfE3dJ2rT8uYbNg\",\n      \"key\": \"sk-ecdsa-sha2-nistp256@openssh.com AAAAInNrLWVjZHNhLXNoYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAAAIbmlzdHAyNTYAAABBBGsX0fLhLEJH+Lzm5WOkQPJ3A32BLeszoPShOUXYmMKWT+NC4v4af5uO5+tKfA+eFivOM1drMV7Oy7ZAaDe/UfUAAAARYXBwLmJvb21kcml2ZS5kZXY=\",\n      \"vouchedBy\": {\n        \"is\": \"sign_in\",\n        \"signedIn\": \"2026-12-12T09:28:00Z\"\n      },\n      \"at\": \"2026-12-12T09:30:00Z\"\n    },\n    {\n      \"member\": \"mbr-9a7e6d5c-4b3a-4f2e-8d1c-0b9a8f7e6d5c\",\n      \"credential\": \"pL4kR7sT2vW9xY1zA3bC5dE6fG8hJ0kM\",\n      \"key\": \"sk-ecdsa-sha2-nistp256@openssh.com AAAAInNrLWVjZHNhLXNoYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAAAIbmlzdHAyNTYAAABBBB76xlvwexoemgRqmosX4BT/68+Y6RHaYl8TgdyhRQz77HIS64YdpG4arlrwwyuwO7T9Z8RcjrxPjzeDss8SwlwAAAARYXBwLmJvb21kcml2ZS5kZXY=\",\n      \"vouchedBy\": {\n        \"is\": \"sign_in\",\n        \"signedIn\": \"2026-12-12T10:05:00Z\"\n      },\n      \"at\": \"2026-12-12T10:06:30Z\"\n    },\n    {\n      \"member\": \"mbr-2c4e6a8b-1d3f-4a5b-8c7d-9e0f1a2b3c4d\",\n      \"credential\": \"FOuyfqjh0Yx0Oce6jKRkrA\",\n      \"key\": \"sk-ecdsa-sha2-nistp256@openssh.com AAAAInNrLWVjZHNhLXNoYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAAAIbmlzdHAyNTYAAABBBEPylJdOgbUmzYZfjBG1YFo7m1W3qQV174rH2MvhXBem6APaIeojNSWG/G1ENLfuzefoxIqaFZ6ANPFX0kQgjlgAAAARYXBwLmJvb21kcml2ZS5kZXY=\",\n      \"vouchedBy\": {\n        \"is\": \"passkey\",\n        \"signedIn\": \"2026-12-12T11:02:00Z\",\n        \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEQ/KUl06BtSbNhl+MEbVgWjubVbepBXXvisfYy+FcF6boA9oh\\n6iM1JYb8bUQ0t+7N5+jEipoVnoA08VfSRCCOWAAAABFhcHAuYm9vbWRyaXZlLmRldgAAAA\\np0aW1iZXIta2V5AAAAAAAAAAZzaGE1MTIAAAGMAAAAK3dlYmF1dGhuLXNrLWVjZHNhLXNo\\nYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAABIAAAAIH67TgVWJtwfEF7wyBbYWk++3C+2GX\\nKWWkg42myVFHdNAAAAIG2qvYWclV3NYEs5In3IU84nwOhd6NUX9+G9bbej5sovBQAAAAAA\\nAAAZaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldgAAAOd7InR5cGUiOiJ3ZWJhdXRobi5nZX\\nQiLCJjaGFsbGVuZ2UiOiJVMU5JVTBsSEFBQUFDblJwYldKbGNpMXJaWGtBQUFBQUFBQUFC\\nbk5vWVRVeE1nQUFBRUFJN0FyWjJITUxTVHl1aDlqb3hCVWNRZGFQXzM0NTliNnZXUmY5bG\\nJ3TTNrTzVyQVNhR0ZkTVhoQ01KdUZrcXE0VTZFYXJPRkF3SlgzZHVkQlg3MExHIiwib3Jp\\nZ2luIjoiaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldiIsImNyb3NzT3JpZ2luIjpmYWxzZX\\n0AAAAA\\n-----END SSH SIGNATURE-----\\n\"\n      },\n      \"at\": \"2026-12-12T11:05:00Z\"\n    },\n    {\n      \"member\": \"mbr-7b5d3f1e-9c8a-4b6d-a2e4-6f8091a2b3c4\",\n      \"credential\": \"lAPm5pYjJl41feeiYagIqw\",\n      \"key\": \"sk-ecdsa-sha2-nistp256@openssh.com AAAAInNrLWVjZHNhLXNoYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAAAIbmlzdHAyNTYAAABBBAa3xl4Wm0icXRtqjEV9tPRvXH1A/lzMo1qCtwudgmsBR9oneg4znougSRrXfZYv4NHPulaPtuRrZqUjsk5Ebu0AAAARYXBwLmJvb21kcml2ZS5kZXY=\",\n      \"vouchedBy\": {\n        \"is\": \"passkey\",\n        \"signedIn\": \"2026-12-12T11:20:00Z\",\n        \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEBrfGXhabSJxdG2qMRX209G9cfUD+XMyjWoK3C52CawFH2id6\\nDjOei6BJGtd9li/g0c+6Vo+25GtmpSOyTkRu7QAAABFhcHAuYm9vbWRyaXZlLmRldgAAAA\\np0aW1iZXIta2V5AAAAAAAAAAZzaGE1MTIAAAGNAAAAK3dlYmF1dGhuLXNrLWVjZHNhLXNo\\nYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAABJAAAAICDHqE15WgRKFkSgkEJn0I3y3DTczx\\npJtKVtJypC/dpfAAAAIQDZ21yRhYnPS5SOAUjHmsAbfaI/fBYagXx2n+I7ZZSwOwUAAAAA\\nAAAAGWh0dHBzOi8vYXBwLmJvb21kcml2ZS5kZXYAAADneyJ0eXBlIjoid2ViYXV0aG4uZ2\\nV0IiwiY2hhbGxlbmdlIjoiVTFOSVUwbEhBQUFBQ25ScGJXSmxjaTFyWlhrQUFBQUFBQUFB\\nQm5Ob1lUVXhNZ0FBQUVDeFZGTGpIdlVTSEZLNHY0dVN3b2RBMUJnZEZsZWxpaXlxaHpTU3\\npBNnR2UExoOG5RcU9JdnVHQWRPWVFXMElkZ1FVbWJsRWV0RG5EcnR4WE81R0hteiIsIm9y\\naWdpbiI6Imh0dHBzOi8vYXBwLmJvb21kcml2ZS5kZXYiLCJjcm9zc09yaWdpbiI6ZmFsc2\\nV9AAAAAA==\\n-----END SSH SIGNATURE-----\\n\"\n      },\n      \"at\": \"2026-12-12T11:21:30Z\"\n    }\n  ]\n}\n",
        ),
        (
            "HeadWritten",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A head written\",\n  \"description\": \"A store's signed head in its account's ledger: the store and its drive, who wrote it, the store's tree's size and root, and the head as its writer signed it. `writtenBy` says who wrote it. Where it is `host`, the tool that keeps the store on that host wrote it after a signed act, and that host alone pushes it. Where it is `cloud`, the store's object in the cloud wrote it in an hour that the head moved: no client pushes it, its drive is one the cloud keeps, never `local`, and a local domain's own ledger takes none.\",\n  \"x-permission\": \"timber.head\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"store\",\n    \"drive\",\n    \"writtenBy\",\n    \"size\",\n    \"root\",\n    \"checkpoint\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"store\": {\n      \"description\": \"The store whose head it is.\",\n      \"$ref\": \"shared.schema.json#/$defs/store\"\n    },\n    \"drive\": {\n      \"description\": \"The store's drive, by its id, or `local` for the host's own, which only a head that a host wrote names.\",\n      \"$ref\": \"shared.schema.json#/$defs/store_drive\"\n    },\n    \"writtenBy\": {\n      \"description\": \"Who wrote the head: the store's object in the cloud, or the host that pushes it.\",\n      \"$ref\": \"shared.schema.json#/$defs/head_writer\"\n    },\n    \"size\": {\n      \"description\": \"The size of the store's tree at the head: the number of its log's events.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"root\": {\n      \"description\": \"The store's tree's root at that size.\",\n      \"$ref\": \"shared.schema.json#/$defs/root\"\n    },\n    \"checkpoint\": {\n      \"description\": \"The head as its writer signed it, a signed note, as text; where the store's object wrote it, its origin is `boomdrive.dev/<class>/<store id>`. The ledger keeps it as written and verifies none of it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"at\": {\n      \"description\": \"When the head was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"store\": \"boom\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"writtenBy\": {\n        \"is\": \"host\",\n        \"host\": \"hst-21fe31dfa154a261626bf854046fd227\"\n      },\n      \"size\": 12,\n      \"root\": \"bQwYhLVQM2np+Hnphq8LrWkFlWAEJFblSyfJk0GNEw8=\",\n      \"checkpoint\": \"boomdrive.dev/boom/7c9e6679-7425-40de-944b-e07fc1f90ae7\\n12\\nbQwYhLVQM2np+Hnphq8LrWkFlWAEJFblSyfJk0GNEw8=\\n\\n— boomdrive.dev/boom/7c9e6679-7425-40de-944b-e07fc1f90ae7 e1P7yWjsSf5FJsrDH6SYmyFird9EDqwZCP30Il3nDkj1h7GxNmXJ7kvcgG3mK8o1lxrGimvIu9m8xXBcvgyFF7n9bms=\\n\",\n      \"at\": \"2026-12-12T09:30:00Z\"\n    },\n    {\n      \"store\": \"sluice\",\n      \"drive\": \"local\",\n      \"writtenBy\": {\n        \"is\": \"host\",\n        \"host\": \"hst-21fe31dfa154a261626bf854046fd227\"\n      },\n      \"size\": 3,\n      \"root\": \"8KC60fL2sp05/U+C5fErQgdgMwvlNyE+O/SIP4pd1lY=\",\n      \"checkpoint\": \"boomdrive.dev/sluice/local/hst-21fe31dfa154a261626bf854046fd227\\n3\\n8KC60fL2sp05/U+C5fErQgdgMwvlNyE+O/SIP4pd1lY=\\n\\n— boomdrive.dev/sluice/local/hst-21fe31dfa154a261626bf854046fd227 W1/Q/kcZw59FIpJrpoik3X3sU+m40KRZWLnUvonK6mb4w71WLBiLcJK3C1K5oCTWpXtFZ14SF1TZokYCvfIkb/6mEyU=\\n\",\n      \"at\": \"2026-12-12T09:31:00Z\"\n    },\n    {\n      \"store\": \"flume\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"writtenBy\": {\n        \"is\": \"cloud\"\n      },\n      \"size\": 3,\n      \"root\": \"2Fo2W5CqQK8vfHMCyjcr/BvSSG8ZUUhLS+jyTiHNNd0=\",\n      \"checkpoint\": \"boomdrive.dev/FlumeStore/flume_7c9e6679-7425-40de-944b-e07fc1f90ae7\\n3\\n2Fo2W5CqQK8vfHMCyjcr/BvSSG8ZUUhLS+jyTiHNNd0=\\n\\n— boomdrive.dev/FlumeStore/flume_7c9e6679-7425-40de-944b-e07fc1f90ae7 eVlfrs55WN7LNn/TOrwNe1FMSyjMAoLKWZosn1YabLiA9ywXVj24RJ4ADFbxNHb25Y2PgeF4JCm9e4qivS/L3HQuxAI=\\n\",\n      \"at\": \"2026-12-12T10:00:00Z\"\n    },\n    {\n      \"store\": \"boom\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"writtenBy\": {\n        \"is\": \"cloud\"\n      },\n      \"size\": 12,\n      \"root\": \"3T/siCPoeocWVIUzAS+gvLdeXtFGE3SYJdk8j1SlwTM=\",\n      \"checkpoint\": \"boomdrive.dev/BoomStore/boom_7c9e6679-7425-40de-944b-e07fc1f90ae7\\n12\\n3T/siCPoeocWVIUzAS+gvLdeXtFGE3SYJdk8j1SlwTM=\\n\\n— boomdrive.dev/BoomStore/boom_7c9e6679-7425-40de-944b-e07fc1f90ae7 IJDBOEQDR+Sm5pT0wr1GMQHrNVUt8NS/duCvoljt0yjvxKHQ5SNdQKusYfZSongIGos/TR40owbql9YDmdDPTMFr4AQ=\\n\",\n      \"at\": \"2026-12-12T10:05:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "HostKeyRegistered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A host's key registered, signed by the host\",\n  \"description\": \"A host's key in the account's ledger, which the ledger's object writes for its Account at the host's attach, or at the host's next connection or sync where the ledger holds no signed registration of it, and no client pushes: the host, its key in OpenSSH's form, the attach code that vouches for it, the member who took that code where the Account recorded one, the digest of the host's previous key event, but for its first, the host's own signature of one call by that key, and when it was written. No machine's name is in it. Every copy checks the signature again from the entry alone, over its call's context rebuilt from `signed` and the key.\",\n  \"x-permission\": \"timber.key\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"host\",\n    \"key\",\n    \"code\",\n    \"signed\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"host\": {\n      \"description\": \"The host whose key it is, the id its key gives it.\",\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"key\": {\n      \"description\": \"The host's Ed25519 key in OpenSSH's form, which `signed` verifies under.\",\n      \"$ref\": \"shared.schema.json#/$defs/host_key\"\n    },\n    \"code\": {\n      \"description\": \"The attach code the host took, by its id, as the host's row names it.\",\n      \"$ref\": \"shared.schema.json#/$defs/code\"\n    },\n    \"by\": {\n      \"description\": \"The member who took the attach code, as the Account recorded it; absent where the Account recorded no member of the code.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the host's previous key event, the leaf of its entry; absent from the host's first registration.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"signed\": {\n      \"description\": \"The host's signature, by this key, of one call: its attach, or the connection or sync that carried it into the ledger, with the fields that call's context binds.\",\n      \"$ref\": \"shared.schema.json#/$defs/signed\"\n    },\n    \"at\": {\n      \"description\": \"When the registration was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"host\": \"hst-21fe31dfa154a261626bf854046fd227\",\n      \"key\": \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINdamAGCsQq31Uv+08lkBzoO4XLz2qYjJa8CGmj3B1Ea\",\n      \"code\": \"2a9d4f6c-3e1b-4a7d-8c5e-9f0b1d2e3c4a\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signed\": {\n        \"call\": \"attach\",\n        \"origin\": \"https://app.boomdrive.dev\",\n        \"digest\": \"sha256:85bd7254a391e33fcc25fb2d7a9a3db401ad257d0f107b2f77a73afb41abd7f9\",\n        \"signature\": \"ocZQ3vZ3XROOvxlnrXSSxhNTjpnJp_HBOaPs2954WlfTjuclNzmDnkfGVKPnRvhj3hRvMrcnJX_gTwmkh6__Cg\"\n      },\n      \"at\": \"2026-12-15T08:00:00Z\"\n    },\n    {\n      \"host\": \"hst-21fe31dfa154a261626bf854046fd227\",\n      \"key\": \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINdamAGCsQq31Uv+08lkBzoO4XLz2qYjJa8CGmj3B1Ea\",\n      \"code\": \"0b7c4e8a-2f1d-4c6b-9a3e-5d8f7c6b4a21\",\n      \"previous\": \"sha256:9d2e7a4c1b8f3e6d0a5c9b2f7e4d1a8c3b6f0e9d2a7c4b1f8e3d6a0c5b9f2e7a\",\n      \"signed\": {\n        \"call\": \"connect\",\n        \"origin\": \"https://app.boomdrive.dev\",\n        \"time\": \"1797323400\",\n        \"nonce\": \"Y-ppE_d5ioAbmHbG3WLVyQ\",\n        \"signature\": \"wWlLjOrTTNSslL0TLEOv6tLc6O5fXNgmq3LAdTRiKx0uaD3Mh10z2p1Lc_jnw4MxEhIt7GO7cgMck8ogBy_QAA\"\n      },\n      \"at\": \"2026-12-15T08:30:00Z\"\n    },\n    {\n      \"host\": \"hst-21fe31dfa154a261626bf854046fd227\",\n      \"key\": \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINdamAGCsQq31Uv+08lkBzoO4XLz2qYjJa8CGmj3B1Ea\",\n      \"code\": \"6e2d9f1a-8b4c-4e7d-a1f3-0c5b9e8d7a64\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signed\": {\n        \"call\": \"sync\",\n        \"origin\": \"https://app.boomdrive.dev\",\n        \"time\": \"1797325920\",\n        \"nonce\": \"H9zpEtm6OcFYu2dCRm3KEQ\",\n        \"store\": \"ledger_0f8fad5b-d9cb-469f-a165-70867728950e\",\n        \"signature\": \"FXFII0iIqupHBLozUfrJUb3wYMhnzgzDfKcQJxIAlGebAihIigTkrEPoA6MgLrxEF5YPnufjGDPG_SuWdt9tDQ\"\n      },\n      \"at\": \"2026-12-15T09:12:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "HostKeyRevoked",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A host's key revoked\",\n  \"description\": \"A host's key revoked in the account's ledger, which the ledger's object writes for its Account at the host's removal and no client pushes: the host, its key and the attach code of the registration it revokes, who removed the host, the digest of the host's previous key event, and when it was written. `removedBy` says who stands for the removal: a member, who signed it, and every copy checks the signature again. No machine's name is in it.\",\n  \"x-permission\": \"timber.key\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"host\",\n    \"key\",\n    \"code\",\n    \"removedBy\",\n    \"previous\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"host\": {\n      \"description\": \"The host whose key it revokes.\",\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"key\": {\n      \"description\": \"The revoked key in OpenSSH's form, as its registration names it.\",\n      \"$ref\": \"shared.schema.json#/$defs/host_key\"\n    },\n    \"code\": {\n      \"description\": \"The attach code of the registration it revokes, by its id.\",\n      \"$ref\": \"shared.schema.json#/$defs/code\"\n    },\n    \"removedBy\": {\n      \"description\": \"Who removed the host: the member who signed the removal.\",\n      \"$ref\": \"shared.schema.json#/$defs/remover\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the host's previous key event, the leaf of its entry.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"at\": {\n      \"description\": \"When the revocation was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"host\": \"hst-21fe31dfa154a261626bf854046fd227\",\n      \"key\": \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINdamAGCsQq31Uv+08lkBzoO4XLz2qYjJa8CGmj3B1Ea\",\n      \"code\": \"0b7c4e8a-2f1d-4c6b-9a3e-5d8f7c6b4a21\",\n      \"removedBy\": {\n        \"is\": \"member\",\n        \"member\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n        \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgVKPCAj\\n2QH2fV0YefSd4bvQZiRUqTY6lEMBv9Gw7rjeAAAAAEc3NoOgAAAAp0aW1iZXIta2V5AAAA\\nAAAAAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQM8TPp\\nzTjKAKV35/wD0tGZdQUAjCoO/s9w9wXv9X+AtiWqFu7wLQQonC7B3evtmocHhCvgGKCeVA\\n6xVO66auEw8BAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\"\n      },\n      \"previous\": \"sha256:9d2e7a4c1b8f3e6d0a5c9b2f7e4d1a8c3b6f0e9d2a7c4b1f8e3d6a0c5b9f2e7a\",\n      \"at\": \"2026-12-12T10:40:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "LocalDomainJoined",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A local domain joined\",\n  \"description\": \"A local trust domain's join to the account, which the ledger's object writes for the host that carried the domain's ledger whole, after it checks the entry, and no client pushes: the local domain, by its digest, the last head of the domain's ledger, the member the domain's owner maps to, a signature by a key that stands for the domain's owner at that head, a countersignature by a key that stands for the member in the account's ledger, and when it was written. The cloud keeps the domain's ledger frozen at that head, so that an act signed before the join is checked against it. Each signature is in `timber-key`, over a message of the event's fields and a kind of its own, so every copy checks it again and neither counts for the other.\",\n  \"x-permission\": \"boomdrive.hosts.manage\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"domain\",\n    \"size\",\n    \"head\",\n    \"member\",\n    \"signature\",\n    \"countersignature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"domain\": {\n      \"description\": \"The local domain, by its digest: the leaf of its ledger's first entry, a `v1.LocalDomainMade`, which is its owner's id.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"size\": {\n      \"description\": \"The number of the last entry of the domain's ledger: the head the join was signed at.\",\n      \"$ref\": \"shared.schema.json#/$defs/size\"\n    },\n    \"head\": {\n      \"description\": \"The digest of that entry, the leaf of the entry `size` numbers, at which the domain's ledger is frozen.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"member\": {\n      \"description\": \"The member the domain's owner maps to: a member whose role in the ledger attaches hosts, and who countersigned the join.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"signature\": {\n      \"description\": \"The join, signed by a key that stands for the domain's owner at its head: an `sshsig` in `timber-key` over the lines `timber-key/1`, `domain-joined`, the account's domain's digest, the local domain, `size`, `head` and `member`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"countersignature\": {\n      \"description\": \"The join, countersigned by a key that stands for the member in the account's ledger: an `sshsig` in `timber-key` over the lines `timber-key/1`, `member-joined`, the account's domain's digest, the local domain, `size`, `head` and `member`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the join was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"domain\": \"sha256:4c4d98cce4bbc3b45a79d602622129bdf42a9ee8307d6788c3925c31ca658e99\",\n      \"size\": 1,\n      \"head\": \"sha256:4c4d98cce4bbc3b45a79d602622129bdf42a9ee8307d6788c3925c31ca658e99\",\n      \"member\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgl09nNV\\nhV8zUhW0zP4PVlDnEUOfxr4xSQHQthyBuo34MAAAAEc3NoOgAAAAp0aW1iZXIta2V5AAAA\\nAAAAAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQLV+Lj\\nrsrJcjvMBXHYTmqcYSRoFPBC/yIbNQU2j1vlHdDsJ3pdVeSeGmkVXh5qXk+7x4nCGgg2/A\\nOvia4d+TTw0BAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"countersignature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAH8AAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEE3KiX2DmqD82JU8Yu/K4t0kNCTuKwMzQnK/H+aAYw/1ZQ8YPJ\\nvUkq0Qy2HGx/0zsvjyMCYrm2mU3WEub2ttGyqAAAAARzc2g6AAAACnRpbWJlci1rZXkAAA\\nAAAAAABnNoYTUxMgAAAHcAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNv\\nbQAAAEgAAAAgBIN1cZra3JD/SVahoLKeaTbwPDugN4XJAE8gfkEeq+gAAAAgOes7WqVZQB\\nEooC6CPQeoIrLdUz7iEVXSlz+F07uLtOkBAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T15:05:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "LocalDomainMade",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A local domain made\",\n  \"description\": \"A local trust domain's first entry, which `timber init` writes in the domain's own ledger and no account's ledger takes: the owner's key, a security key or a plain SSH key, that key's own signature, and when it was written. Its leaf is the domain's digest, which a policy pins, and its owner's id, since a local domain holds one person. The signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"timber.key\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"key\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"key\": {\n      \"description\": \"The owner's key in OpenSSH's form, a security key's or a plain SSH key's.\",\n      \"$ref\": \"shared.schema.json#/$defs/person_key\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by the key it names: an `sshsig` in `timber-key` over the lines `timber-key/1`, `domain-made`, the key and `at` as the entry writes it.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the first entry was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"key\": \"sk-ssh-ed25519@openssh.com AAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAIIQtG++jppS/DzzmNM353xaybS93JQ18PqhvX5eMxH2KAAAABHNzaDo=\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAghC0b76\\nOmlL8PPOY0zfnfFrJtL3clDXw+qG9fl4zEfYoAAAAEc3NoOgAAAAp0aW1iZXIta2V5AAAA\\nAAAAAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQISBFJ\\nSl7I9IzmYLaoaRdQTlpTeATpqgRO2CjKiWdv67GwyTDWFnNESW9nxlnhUEqdQvJFeNV1cX\\nrMHyYa0r7w0BAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-13T09:00:00Z\"\n    },\n    {\n      \"key\": \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINe7hsEAEtTc91cPaw6EnmlnbY1T0s9LZfChcyQ/q08K\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAg17uGwQAS1Nz3Vw9rDoSeaWdtjV\\nPSz0tl8KFzJD+rTwoAAAAKdGltYmVyLWtleQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gt\\nZWQyNTUxOQAAAECyDr3/QBLvgE8/napa96RdiArRYrVsYIRROCnz1eXQVufMazMQsn+z35\\nMrGYC67h71vxjwN6KBgLbgnhRRxCYL\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-22T09:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "LocalOwnerKeyRegistered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A local owner's key registered\",\n  \"description\": \"A further key of a local trust domain's owner, which signs as the owner, in the domain's own ledger, and no account's ledger takes: the key in OpenSSH's form, a security key or a plain SSH key, the digest of the owner's previous key event, the head the signer read, a signature by a key that stands for the owner and the new key's own, and when it was written. Each signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"timber.key\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"key\",\n    \"previous\",\n    \"size\",\n    \"head\",\n    \"signature\",\n    \"possession\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"key\": {\n      \"description\": \"The new key in OpenSSH's form, a security key's or a plain SSH key's.\",\n      \"$ref\": \"shared.schema.json#/$defs/person_key\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the owner's previous key event, the leaf of its entry, the first entry's or a later one's: the place in the owner's chain the entry was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"size\": {\n      \"description\": \"The number of the last entry of the ledger that the signer read: the head the entry was signed at.\",\n      \"$ref\": \"shared.schema.json#/$defs/size\"\n    },\n    \"head\": {\n      \"description\": \"The digest of that entry, the leaf of the entry `size` numbers, so that an entry signed over a cut or another log shows.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for the owner: an `sshsig` in `timber-key` over the lines `timber-key/1`, `owner-registered`, the domain's digest, the key, `previous`, `size` and `head`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"possession\": {\n      \"description\": \"The new key's own signature, that the owner holds it: an `sshsig` in `timber-key` over the lines `timber-key/1`, `holds`, the domain's digest, which is the owner's id, and the key.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the registration was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"key\": \"sk-ecdsa-sha2-nistp256@openssh.com AAAAInNrLWVjZHNhLXNoYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAAAIbmlzdHAyNTYAAABBBEhS1u2h+5arVvTNfjvdgMxR6s6pCG+3VIfSG/BXpynLS+bfr+v4Z1OXDoqcSq7mhlwpY2OVsmx9rtZBGhu74rAAAAAEc3NoOg==\",\n      \"previous\": \"sha256:2d98440b243e1819eec631638d963551139563411df0c84ceef7e032865f988a\",\n      \"size\": 1,\n      \"head\": \"sha256:2d98440b243e1819eec631638d963551139563411df0c84ceef7e032865f988a\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAghC0b76\\nOmlL8PPOY0zfnfFrJtL3clDXw+qG9fl4zEfYoAAAAEc3NoOgAAAAp0aW1iZXIta2V5AAAA\\nAAAAAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQId2Na\\nDVXQaimBaZuS51ICJ3jftjAHix1wctdDW4LqwGwxzWbNdXrJ0s2xZnBZ7/LjzUO9s7TwTw\\n7y2iUq0FHwYBAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"possession\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAH8AAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEESFLW7aH7lqtW9M1+O92AzFHqzqkIb7dUh9Ib8FenKctL5t+v\\n6/hnU5cOipxKruaGXCljY5WybH2u1kEaG7visAAAAARzc2g6AAAACnRpbWJlci1rZXkAAA\\nAAAAAABnNoYTUxMgAAAHcAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNv\\nbQAAAEgAAAAgErg3twtE6BxZF82QVlu9ggnpkGbGl6PVF9Z5Z6Vxmu4AAAAgZvBgNZqV18\\ncetxBYp7Qm0GxydaO8sUHz0HGrCiDO8kkBAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-13T09:01:00Z\"\n    },\n    {\n      \"key\": \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIIrFhXlEFEmB0gHXcGi4JNVaZFEC+yxPubAjpjaSXvbV\",\n      \"previous\": \"sha256:f2207c914758dbc0a23ebe6b43df0d6b0ea3caed9b5fa437df9b34c73cec6eb3\",\n      \"size\": 1,\n      \"head\": \"sha256:f2207c914758dbc0a23ebe6b43df0d6b0ea3caed9b5fa437df9b34c73cec6eb3\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAg17uGwQAS1Nz3Vw9rDoSeaWdtjV\\nPSz0tl8KFzJD+rTwoAAAAKdGltYmVyLWtleQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gt\\nZWQyNTUxOQAAAEA2nx6Dop5cN3tHKrFvJf9dxf94abqONY/FX5A3XX2plBVygOWf9Cc3xI\\nSyjy2fNbBd1+5mL3vALWsbONHfPH0D\\n-----END SSH SIGNATURE-----\\n\",\n      \"possession\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgisWFeUQUSYHSAddwaLgk1VpkUQ\\nL7LE+5sCOmNpJe9tUAAAAKdGltYmVyLWtleQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gt\\nZWQyNTUxOQAAAEDZgKZBEBMC5L7fnaXV/KJXHZM1erjFFpaVY0T8aBu81NV+gkHIaCMreP\\nPlb49alC5m2fryzOmQpm839f3+0HAB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-22T09:01:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "LocalOwnerKeyRevoked",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A local owner's key revoked\",\n  \"description\": \"A key of a local trust domain's owner revoked in the domain's own ledger, which no account's ledger takes: the key, a security key or a plain SSH key, the digest of the owner's previous key event, the head the signer read, a signature by a key that stands for the owner, and when it was written. Any owner key may be revoked, the last among them and the key that signs. The signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"timber.key\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"key\",\n    \"previous\",\n    \"size\",\n    \"head\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"key\": {\n      \"description\": \"The revoked key in OpenSSH's form, a security key's or a plain SSH key's, as its registration or the first entry names it.\",\n      \"$ref\": \"shared.schema.json#/$defs/person_key\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the owner's previous key event, the leaf of its entry: the place in the owner's chain the entry was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"size\": {\n      \"description\": \"The number of the last entry of the ledger that the signer read: the head the entry was signed at.\",\n      \"$ref\": \"shared.schema.json#/$defs/size\"\n    },\n    \"head\": {\n      \"description\": \"The digest of that entry, the leaf of the entry `size` numbers, so that an entry signed over a cut or another log shows.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for the owner: an `sshsig` in `timber-key` over the lines `timber-key/1`, `owner-revoked`, the domain's digest, the key, `previous`, `size` and `head`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the revocation was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"key\": \"sk-ecdsa-sha2-nistp256@openssh.com AAAAInNrLWVjZHNhLXNoYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAAAIbmlzdHAyNTYAAABBBEhS1u2h+5arVvTNfjvdgMxR6s6pCG+3VIfSG/BXpynLS+bfr+v4Z1OXDoqcSq7mhlwpY2OVsmx9rtZBGhu74rAAAAAEc3NoOg==\",\n      \"previous\": \"sha256:dd3d124b8d14fa7045a669d10fbdee24293a3cd04646b2b224a71986af23824e\",\n      \"size\": 5,\n      \"head\": \"sha256:93c6b5e1455ca9aa8877c065c292b5d6cad9df6e27b98929fcf01452ee8b85e7\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAghC0b76\\nOmlL8PPOY0zfnfFrJtL3clDXw+qG9fl4zEfYoAAAAEc3NoOgAAAAp0aW1iZXIta2V5AAAA\\nAAAAAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQKj2CX\\n7Ie8687l1kbceI7fdpvBNVOVtFKLbd2zyjd12z2aXKdGefjnN1JEHwcNjcCbzu/ufToz0k\\ndskTajE9nAwBAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-13T11:30:00Z\"\n    },\n    {\n      \"key\": \"sk-ssh-ed25519@openssh.com AAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAIIQtG++jppS/DzzmNM353xaybS93JQ18PqhvX5eMxH2KAAAABHNzaDo=\",\n      \"previous\": \"sha256:fa9a71e24c18ef173dca4d158535a0d9e78d79a2c28b96cb40d98e615be32b27\",\n      \"size\": 6,\n      \"head\": \"sha256:fa9a71e24c18ef173dca4d158535a0d9e78d79a2c28b96cb40d98e615be32b27\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAghC0b76\\nOmlL8PPOY0zfnfFrJtL3clDXw+qG9fl4zEfYoAAAAEc3NoOgAAAAp0aW1iZXIta2V5AAAA\\nAAAAAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQJvCUk\\nZv7Nha5E0Qdv/u1j7143u4215AmzbTlnVUXEB5duU030ceN5alrdQyS0BTxUqfakl+3yWO\\n1IhGLsdR/woBAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-13T11:45:00Z\"\n    },\n    {\n      \"key\": \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINe7hsEAEtTc91cPaw6EnmlnbY1T0s9LZfChcyQ/q08K\",\n      \"previous\": \"sha256:b7d2b206b630730d03a55f1cc08b4ccfaea0345e81a7caa5d2067ae1ec02f080\",\n      \"size\": 2,\n      \"head\": \"sha256:b7d2b206b630730d03a55f1cc08b4ccfaea0345e81a7caa5d2067ae1ec02f080\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgisWFeUQUSYHSAddwaLgk1VpkUQ\\nL7LE+5sCOmNpJe9tUAAAAKdGltYmVyLWtleQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gt\\nZWQyNTUxOQAAAECqQ4Ego4xtOg6+DfNKYjNg2CUOwaQiEDy4eUekD6aPXbF1TGGcWyrD8p\\n6yhAulLZstzsS5iNveVRKu7YBSZhID\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-22T11:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MachineKeyRegistered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A machine's key registered\",\n  \"description\": \"A machine's signing key in a ledger, signed by an owner: in an account's ledger, which the ledger's object writes after it checks the entry that a host of its Account carries, and no client pushes, or in a local domain's. It holds the machine by its name, its key in OpenSSH's form, the ARN of the key in AWS KMS for a KMS key, the digest of the machine's previous key event but for its first, the head the signer read, the signer, their signature, and when it was written. The signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"boomdrive.machines.keys\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"machine\",\n    \"key\",\n    \"size\",\n    \"head\",\n    \"by\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"machine\": {\n      \"description\": \"The machine whose key it is, by its name in its domain.\",\n      \"$ref\": \"shared.schema.json#/$defs/machine\"\n    },\n    \"key\": {\n      \"description\": \"The machine's key in OpenSSH's form: an `ssh-ed25519` key, or an `ecdsa-sha2-nistp256` key in AWS KMS.\",\n      \"$ref\": \"shared.schema.json#/$defs/machine_key\"\n    },\n    \"kms\": {\n      \"description\": \"The ARN of the key in AWS KMS, given for an `ecdsa-sha2-nistp256` key alone.\",\n      \"$ref\": \"shared.schema.json#/$defs/kms_key\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the machine's previous key event, the leaf of its entry; absent from the machine's first registration, whose leaf is the machine's id.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"size\": {\n      \"description\": \"The number of the last entry of the ledger that the signer read: the head the entry was signed at.\",\n      \"$ref\": \"shared.schema.json#/$defs/size\"\n    },\n    \"head\": {\n      \"description\": \"The digest of that entry, the leaf of the entry `size` numbers, so that an entry signed over a cut or another log shows.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"by\": {\n      \"description\": \"The owner who signed it, its maker.\",\n      \"$ref\": \"shared.schema.json#/$defs/signer\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for the signer: an `sshsig` in `timber-key` over the lines `timber-key/1`, `machine-registered`, the domain's digest, the machine, the key, `kms` or an empty line, `previous` or an empty line, `size`, `head` and `by`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the registration was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"machine\": \"deploy\",\n      \"key\": \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIJOaYse+GRobiK8Gxe8sltbtDNxteP9+c9+Qm1R24qps\",\n      \"size\": 12,\n      \"head\": \"sha256:ff176bb6f699145f6da33ae09637120764bfdb8098fd7c32cd290aa4ec1cfb35\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAH8AAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEbV9XxObRuuuaDXHKWnO0ekP1jWn7LrZZQWugyKxMnjybtnZ+\\nUMgH8qsQLVwi3XOcizBdxqmdAXcP0u0fOOkJ2gAAAARzc2g6AAAACnRpbWJlci1rZXkAAA\\nAAAAAABnNoYTUxMgAAAHcAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNv\\nbQAAAEgAAAAgeEnw+7xzDo7ym3mt1PE6Xt3+xg701RPTIIRXVlzo/igAAAAgEHCKbti4GD\\newXoUIBg9od/6Lyo15qaXeibMxUQq86wYBAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-13T10:00:00Z\"\n    },\n    {\n      \"machine\": \"deploy\",\n      \"key\": \"ecdsa-sha2-nistp256 AAAAE2VjZHNhLXNoYTItbmlzdHAyNTYAAAAIbmlzdHAyNTYAAABBBDL5xYb2d6zw0ghoTkKIDNTAkGEjZUWzeVDD5WtIRSDInRrck13jDr1H6a1sroRRX6FaoUn4lfRv9NcvLcS8a1Q=\",\n      \"kms\": \"arn:aws:kms:us-east-1:111122223333:key/3dae7bc2-4818-d232-2cf7-dce07897a47e\",\n      \"previous\": \"sha256:2026f945031697ba654ded1aed1819ca30ea345d8dfd3d6323a9afc79339dbad\",\n      \"size\": 4,\n      \"head\": \"sha256:017c5a6db06f9e208db325776b7becd2fa488a55e32ba81dc6f2dbf1888da7f1\",\n      \"by\": \"sha256:2d98440b243e1819eec631638d963551139563411df0c84ceef7e032865f988a\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAH8AAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEESFLW7aH7lqtW9M1+O92AzFHqzqkIb7dUh9Ib8FenKctL5t+v\\n6/hnU5cOipxKruaGXCljY5WybH2u1kEaG7visAAAAARzc2g6AAAACnRpbWJlci1rZXkAAA\\nAAAAAABnNoYTUxMgAAAHgAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNv\\nbQAAAEkAAAAgflx80O0hFgOCve3ErNiO1ECBTdy20tHrW7RFbrEpFl4AAAAhAP+h4ONj8X\\n8i/3UJXgPkPSgbObVVLb+GFQb67wvrfyJdAQAAAAE=\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-13T10:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MachineKeyRevoked",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A machine's key revoked\",\n  \"description\": \"A machine's signing key revoked in a ledger, signed by an owner: in an account's ledger, which the ledger's object writes after it checks the entry that a host of its Account carries, and no client pushes, or in a local domain's. It holds the machine by its name, the key, the digest of the machine's previous key event, the head the signer read, the signer, their signature, and when it was written. The signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"boomdrive.machines.keys\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"machine\",\n    \"key\",\n    \"previous\",\n    \"size\",\n    \"head\",\n    \"by\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"machine\": {\n      \"description\": \"The machine whose key it revokes, by its name in its domain.\",\n      \"$ref\": \"shared.schema.json#/$defs/machine\"\n    },\n    \"key\": {\n      \"description\": \"The revoked key in OpenSSH's form, as its registration names it.\",\n      \"$ref\": \"shared.schema.json#/$defs/machine_key\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the machine's previous key event, the leaf of its entry: the place in the machine's chain the entry was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"size\": {\n      \"description\": \"The number of the last entry of the ledger that the signer read: the head the entry was signed at.\",\n      \"$ref\": \"shared.schema.json#/$defs/size\"\n    },\n    \"head\": {\n      \"description\": \"The digest of that entry, the leaf of the entry `size` numbers, so that an entry signed over a cut or another log shows.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"by\": {\n      \"description\": \"The owner who signed it, its maker.\",\n      \"$ref\": \"shared.schema.json#/$defs/signer\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for the signer: an `sshsig` in `timber-key` over the lines `timber-key/1`, `machine-revoked`, the domain's digest, the machine, the key, `previous`, `size`, `head` and `by`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the revocation was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"machine\": \"deploy\",\n      \"key\": \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIJOaYse+GRobiK8Gxe8sltbtDNxteP9+c9+Qm1R24qps\",\n      \"previous\": \"sha256:d46b820fcfe2c8e59156409ad636d3e21a10eb239a2aee2f6c12362e8b5bd9c2\",\n      \"size\": 15,\n      \"head\": \"sha256:e19f46d0a92076d2de64fce9a9217a2f90f186f0730d491eab14c6efdad53e49\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAH8AAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEbV9XxObRuuuaDXHKWnO0ekP1jWn7LrZZQWugyKxMnjybtnZ+\\nUMgH8qsQLVwi3XOcizBdxqmdAXcP0u0fOOkJ2gAAAARzc2g6AAAACnRpbWJlci1rZXkAAA\\nAAAAAABnNoYTUxMgAAAHgAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNv\\nbQAAAEkAAAAgVI8Ss1qVO9OF1yxvKZ0VenA68XrTZO3tJ4Srdl7aouYAAAAhAOoojXwfa4\\n4Buvnh8BLktpi65j8dbbZMVhOgMIvDrUoVAQAAAAE=\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-13T11:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MemberKeyRegistered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A member's later key registered\",\n  \"description\": \"A member's later key in the account's ledger, which the ledger's object writes at the member's own asking, after it checks the entry, and no client pushes: the member, the key in OpenSSH's form, which may be a plain SSH key where the account allows them, the passkey's credential where the key is a passkey, the digest of the member's previous key event, a signature by a key that stands for the member and the new key's own, and when it was written. Each signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"boomdrive.read\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"member\",\n    \"key\",\n    \"previous\",\n    \"signature\",\n    \"possession\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"member\": {\n      \"description\": \"The member whose key it is, who asked for it.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"key\": {\n      \"description\": \"The new key in OpenSSH's form, a security key's, a passkey's or a plain SSH key's.\",\n      \"$ref\": \"shared.schema.json#/$defs/person_key\"\n    },\n    \"credential\": {\n      \"description\": \"The passkey's credential id, where the key is a passkey.\",\n      \"$ref\": \"shared.schema.json#/$defs/credential\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the member's previous key event, the leaf of its entry: the place in the member's chain the entry was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for the member: an `sshsig` in `timber-key` over the lines `timber-key/1`, `registered`, the domain's digest, the member, the key, the credential or an empty line, and `previous`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"possession\": {\n      \"description\": \"The new key's own signature, that its member holds it: an `sshsig` in `timber-key` over the lines `timber-key/1`, `holds`, the member and the key.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the registration was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"key\": \"sk-ecdsa-sha2-nistp256@openssh.com AAAAInNrLWVjZHNhLXNoYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAAAIbmlzdHAyNTYAAABBBFfwuf3kAe3Gg9xQyqlhaL2hNKTCpCM2C/K9ffb9bzx153WKFWZOU9p8ltmygN1LZ4kw0hkEG/KqagEjmsTZLC8AAAARYXBwLmJvb21kcml2ZS5kZXY=\",\n      \"credential\": \"AISX5i9At4vB3xYi5jRywA\",\n      \"previous\": \"sha256:de5a1025c2ae9387788335b8c757acab3b7d89ab6ffc65ae2ac97ef5586949f7\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEb70h9bG+mFiCcykUTyP3N7KwThtetyg4ifH1yWY+WzcwEs21\\nLnTilJFWZMIqR3F4ZUXM3qEII3otvuHimGIXqgAAABFhcHAuYm9vbWRyaXZlLmRldgAAAA\\np0aW1iZXIta2V5AAAAAAAAAAZzaGE1MTIAAAGMAAAAK3dlYmF1dGhuLXNrLWVjZHNhLXNo\\nYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAABIAAAAIDit18IKrStRA5410R5P5FbHAErNv3\\nAKBbvZhv2nCpazAAAAIE4/X/jZjVO9JYUpsVx6s3vYGPSpMEoPUzSzZOVZm0lVBQAAAAAA\\nAAAZaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldgAAAOd7InR5cGUiOiJ3ZWJhdXRobi5nZX\\nQiLCJjaGFsbGVuZ2UiOiJVMU5JVTBsSEFBQUFDblJwYldKbGNpMXJaWGtBQUFBQUFBQUFC\\nbk5vWVRVeE1nQUFBRUFBLU4yOUtCTlF5WnYwWC1XQm1OUkpiMGNmRERGR0MyajB3OWFiM2\\nozZkJCMWNKM0lBWDl2dDBWZlRUN2pyeWNLUlBHVmJJb0tKQnl1bEZVNmF6UTEwIiwib3Jp\\nZ2luIjoiaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldiIsImNyb3NzT3JpZ2luIjpmYWxzZX\\n0AAAAA\\n-----END SSH SIGNATURE-----\\n\",\n      \"possession\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEV/C5/eQB7caD3FDKqWFovaE0pMKkIzYL8r199v1vPHXndYoV\\nZk5T2nyW2bKA3UtniTDSGQQb8qpqASOaxNksLwAAABFhcHAuYm9vbWRyaXZlLmRldgAAAA\\np0aW1iZXIta2V5AAAAAAAAAAZzaGE1MTIAAAGMAAAAK3dlYmF1dGhuLXNrLWVjZHNhLXNo\\nYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAABIAAAAIGR4s+O7JGr0Uqyk9I3rNj2szP9ECA\\nSXQv5lt1baub2YAAAAIFHJZYXkKSw3y9/P2ql4kazoeJQ+L0K/QTvhfyK0PURwBQAAAAAA\\nAAAZaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldgAAAOd7InR5cGUiOiJ3ZWJhdXRobi5nZX\\nQiLCJjaGFsbGVuZ2UiOiJVMU5JVTBsSEFBQUFDblJwYldKbGNpMXJaWGtBQUFBQUFBQUFC\\nbk5vWVRVeE1nQUFBRUFTZjM3LUFDSHlZanZvNEk2UWE1clpmR1FBNjhyaGdMWE0wSnM1ZG\\ntLczFTRzV6NEczaXFFY1pNY1lkbGpWTHlWY3ZZMk9mMXd6SENrWkprSFJLbkYzIiwib3Jp\\nZ2luIjoiaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldiIsImNyb3NzT3JpZ2luIjpmYWxzZX\\n0AAAAA\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-12T10:15:00Z\"\n    },\n    {\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"key\": \"sk-ssh-ed25519@openssh.com AAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAILCjX+7G8c+YNsJLRPoDaTWYDtFDDzopYxnet3HvYvBJAAAABHNzaDo=\",\n      \"previous\": \"sha256:c10732ecd5a20c9e1790dedd8eb8794dba02478eb36fddf28642534a49a6d405\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEb70h9bG+mFiCcykUTyP3N7KwThtetyg4ifH1yWY+WzcwEs21\\nLnTilJFWZMIqR3F4ZUXM3qEII3otvuHimGIXqgAAABFhcHAuYm9vbWRyaXZlLmRldgAAAA\\np0aW1iZXIta2V5AAAAAAAAAAZzaGE1MTIAAAGOAAAAK3dlYmF1dGhuLXNrLWVjZHNhLXNo\\nYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAABKAAAAIQDkpa4cnCm99TKQZdCXp1FtghGk72\\naetQH2TZkLv1zEqAAAACEA2Y6PWtYIdc/E9h/27/mxKhRMMf6TjseOCQqdZTrKlLEFAAAA\\nAAAAABlodHRwczovL2FwcC5ib29tZHJpdmUuZGV2AAAA53sidHlwZSI6IndlYmF1dGhuLm\\ndldCIsImNoYWxsZW5nZSI6IlUxTklVMGxIQUFBQUNuUnBiV0psY2kxclpYa0FBQUFBQUFB\\nQUJuTm9ZVFV4TWdBQUFFQXM3YzctUHA4ZzY3OTE3YXB4b01lc1BBVG5zZks5QVY4c0Q0VF\\nJOUG5oZm9PVDFsemQxODItUFVmUXRJcDNycXExT2x3VEFQM016RklrMV94SkV5MEEiLCJv\\ncmlnaW4iOiJodHRwczovL2FwcC5ib29tZHJpdmUuZGV2IiwiY3Jvc3NPcmlnaW4iOmZhbH\\nNlfQAAAAA=\\n-----END SSH SIGNATURE-----\\n\",\n      \"possession\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgsKNf7s\\nbxz5g2wktE+gNpNZgO0UMPOiljGd63ce9i8EkAAAAEc3NoOgAAAAp0aW1iZXIta2V5AAAA\\nAAAAAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQPFurT\\nwJOvBZ61pigrfmieegnqGoe+4EdWwMZC/xPPSgL8QAZjUNXILT7rKS8PnH+vLzKLNPyCKA\\n6frKnKrB4QgBAAAABw==\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-12T10:40:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MemberKeyRevoked",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A member's key revoked\",\n  \"description\": \"A member's key revoked in the account's ledger, which the ledger's object writes at the asking of the member or of a member who may revoke any member's key, after it checks the entry, and no client pushes: the member and the key, which may be a plain SSH key, the member who revoked it, the digest of the member's previous key event, the revoker's signature, and when it was written. The signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"boomdrive.read\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"member\",\n    \"key\",\n    \"by\",\n    \"previous\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"member\": {\n      \"description\": \"The member whose key it revokes.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"key\": {\n      \"description\": \"The revoked key in OpenSSH's form, as its registration names it.\",\n      \"$ref\": \"shared.schema.json#/$defs/person_key\"\n    },\n    \"by\": {\n      \"description\": \"The member who revoked it, who asked for it: the member themselves, or a member who may revoke any member's key.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the member's previous key event, the leaf of its entry: the place in the member's chain the entry was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for the revoker: an `sshsig` in `timber-key` over the lines `timber-key/1`, `revoked`, the domain's digest, the member, the key, `previous` and `by`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the revocation was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"key\": \"sk-ecdsa-sha2-nistp256@openssh.com AAAAInNrLWVjZHNhLXNoYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAAAIbmlzdHAyNTYAAABBBFfwuf3kAe3Gg9xQyqlhaL2hNKTCpCM2C/K9ffb9bzx153WKFWZOU9p8ltmygN1LZ4kw0hkEG/KqagEjmsTZLC8AAAARYXBwLmJvb21kcml2ZS5kZXY=\",\n      \"by\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"previous\": \"sha256:1d5f0fcd82cdb8b9bcaee06eeb5f5f5c533a1015659d512c42c4743acca14512\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgsKNf7s\\nbxz5g2wktE+gNpNZgO0UMPOiljGd63ce9i8EkAAAAEc3NoOgAAAAp0aW1iZXIta2V5AAAA\\nAAAAAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQIJ1gO\\nUJszZr8pcRXFixX2mC6/MI4AK9mK7HKQECJ8kxzrByBKwfsok8WqHpL/D3/wmcG2TzV89f\\n/o/Hhm0osg4BAAAACA==\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-12T11:05:00Z\"\n    },\n    {\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"key\": \"sk-ssh-ed25519@openssh.com AAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAILCjX+7G8c+YNsJLRPoDaTWYDtFDDzopYxnet3HvYvBJAAAABHNzaDo=\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"previous\": \"sha256:37d0c6ba42a8bdeb098a5ef03e416924c3ff3a4ae2e3c420ee5ad5f142ea169d\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEulLzKsUaSflVftDE/H/3nmMAg6hyakKqKcw4mMtyyEPLWIzA\\nwXeaKrVNeUVIAOptfmGwgQ96I5m2i0nKFr543QAAABFhcHAuYm9vbWRyaXZlLmRldgAAAA\\np0aW1iZXIta2V5AAAAAAAAAAZzaGE1MTIAAAGMAAAAK3dlYmF1dGhuLXNrLWVjZHNhLXNo\\nYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAABIAAAAIBSZgUoGMjCeQnshQ7wCSMDwKGk+26\\nA1c64aSbl94gShAAAAIA6OPp8KnUp7IV1jMlaBzxzvUBTLckxFmhPp073++CX3BQAAAAAA\\nAAAZaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldgAAAOd7InR5cGUiOiJ3ZWJhdXRobi5nZX\\nQiLCJjaGFsbGVuZ2UiOiJVMU5JVTBsSEFBQUFDblJwYldKbGNpMXJaWGtBQUFBQUFBQUFC\\nbk5vWVRVeE1nQUFBRUIyX3FkWmx0dzkzRXpwNzdtSnN2SXdOeWJHU0tQZTJxbWxxanRfSm\\nhaT1NIS1ZRUlNKSEk2bTdOVmtUS1NOMkR6ajltaHphWTd1bUtoRnU4anBfWGtNIiwib3Jp\\nZ2luIjoiaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldiIsImNyb3NzT3JpZ2luIjpmYWxzZX\\n0AAAAA\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-12T11:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "PlainKeyPolicyChanged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"An account's plain SSH keys forbidden or allowed\",\n  \"description\": \"Whether the account takes a person's plain SSH key, set in the account's ledger, which the ledger's object writes at the asking of an owner, after it checks the entry, and no client pushes: the setting, the owner who signed it, the digest of the ledger's previous such entry but for the first, the owner's signature, by a key that a touch signs, and when it was written. The signature is in `timber-key`, over a message of the event's fields, so every copy checks it again. A reader applies this rule. A ledger that holds no such entry forbids persons' plain SSH keys. The setting is read at the entry where the head of the act's store entered the ledger, or at the ledger's head that the reader holds where none has, an entry of the ledger itself at its own place, and never by a time. Where it is `forbidden` there, no person's act that a plain SSH key signed counts for the account, so none that one signed after an entry that forbids them counts until an entry allows them. An act whose store's head entered the ledger before that entry still counts. A computer's keys, a host's and a machine's, are untouched. A local domain that joins an account that forbids them keeps its acts from before the join, which are checked against its own ledger, frozen at the head that its join names, and its owner's plain key counts for no act after the join.\",\n  \"x-permission\": \"boomdrive.keys.plain\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"setting\",\n    \"by\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"setting\": {\n      \"description\": \"Whether a person's plain SSH key signs for the account from this entry on: `forbidden` or `allowed`.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"forbidden\",\n        \"allowed\"\n      ]\n    },\n    \"by\": {\n      \"description\": \"The owner who signed it, who asked for it.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the ledger's previous such entry, the leaf of its entry, that the entry was signed after; absent in the ledger's first.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a security key or a passkey that stands for its signer: an `sshsig` in `timber-key` over the lines `timber-key/1`, `plain-keys`, the domain's digest, the setting, `previous` or an empty line, and `by`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the setting was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  }\n}\n",
        ),
        (
            "RoleGranted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A role granted\",\n  \"description\": \"A member's role in the account's ledger, their first or in place of the one they hold, which the ledger's object writes after it checks the entry, and no client pushes: the member, the role, who gives it, and when it was written. `givenBy` says who stands for the role. Where it is `member`, a member whose role in the ledger grants roles asked for it and signed it, after the member's previous role event: the signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again, and the write needs `boomdrive.roles.grant`. Where it is `membership`, nobody signed it: the ledger's object wrote it at the member's own entry into the Account, from the role of their membership, as their first role event, and the write needs `boomdrive.read`, which every role carries.\",\n  \"x-permission\": \"boomdrive.roles.grant\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"member\",\n    \"role\",\n    \"givenBy\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"member\": {\n      \"description\": \"The member whose role it gives.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"role\": {\n      \"description\": \"The role it gives the member, by its slug.\",\n      \"$ref\": \"shared.schema.json#/$defs/role\"\n    },\n    \"givenBy\": {\n      \"description\": \"Who gives the role: the member's own membership, or the member who signed the grant.\",\n      \"$ref\": \"shared.schema.json#/$defs/giver\"\n    },\n    \"at\": {\n      \"description\": \"When the role was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"member\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"role\": \"owner\",\n      \"givenBy\": {\n        \"is\": \"membership\",\n        \"signedIn\": \"2026-12-12T09:28:00Z\"\n      },\n      \"at\": \"2026-12-12T09:30:00Z\"\n    },\n    {\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"role\": \"viewer\",\n      \"givenBy\": {\n        \"is\": \"membership\",\n        \"signedIn\": \"2026-12-12T10:40:00Z\"\n      },\n      \"at\": \"2026-12-12T10:40:30Z\"\n    },\n    {\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"role\": \"operator\",\n      \"givenBy\": {\n        \"is\": \"member\",\n        \"member\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n        \"previous\": \"sha256:a92e142112e5e189df790658e9a7094512b766a041e65d465a47225b52b6c42b\",\n        \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEy71QQ5uFXHFnWrSdDNw9uGAKK0lahPOOb6u0fTxPvfpq17X/\\nrl9n+dMYJ+SeaAGmU93/oMzLN2Ru1dAM3T7WbAAAABFhcHAuYm9vbWRyaXZlLmRldgAAAA\\nx0aW1iZXItZ3JhbnQAAAAAAAAABnNoYTUxMgAAAZAAAAArd2ViYXV0aG4tc2stZWNkc2Et\\nc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAEkAAAAgMxIE6EFTeYcFuje16gCSV43GIl\\nZzjrKoQhb+s6tGffIAAAAhALwNdzup7zyAtk3SGL4OM8nyZpKhe0an7ynDArL4/HXABQAA\\nAAcAAAAZaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldgAAAOp7InR5cGUiOiJ3ZWJhdXRobi\\n5nZXQiLCJjaGFsbGVuZ2UiOiJVMU5JVTBsSEFBQUFESFJwYldKbGNpMW5jbUZ1ZEFBQUFB\\nQUFBQUFHYzJoaE5URXlBQUFBUU5FSU5QNU43VHo0SmwyRWotWkgwTXUwNDd3UkhaZFhBdn\\nEwM3JZVjltR2NkbEVCMHNXa1BRMVZqNVZFZnBpMk0xUHJxZ21IVHpqOEhfVU05VTc2cXBF\\nIiwib3JpZ2luIjoiaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldiIsImNyb3NzT3JpZ2luIj\\npmYWxzZX0AAAAA\\n-----END SSH SIGNATURE-----\\n\"\n      },\n      \"at\": \"2026-12-13T09:00:00Z\"\n    },\n    {\n      \"member\": \"mbr-1b3d5f7a-8c9e-4d2b-a6f4-0e1d2c3b4a59\",\n      \"role\": \"viewer\",\n      \"givenBy\": {\n        \"is\": \"member\",\n        \"member\": \"mbr-5e8d7c6b-2a1f-4b3c-9d4e-7f6a5b4c3d2e\",\n        \"previous\": null,\n        \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEMOxwHaNQthQIn3WbC3+Bav8U8F0aJvE+/S5w6h2r8f2sjEbL\\np9O7aAnjrZ+kXt3jFJWHE8KD7s2rKMpPLjiU1QAAABFhcHAuYm9vbWRyaXZlLmRldgAAAA\\nx0aW1iZXItZ3JhbnQAAAAAAAAABnNoYTUxMgAAAZAAAAArd2ViYXV0aG4tc2stZWNkc2Et\\nc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAEkAAAAgBRAXjv3uB+Fc88RaYX4Lkr37dD\\nHOOfSnlalsDNVXvYsAAAAhAI8cOrQnB411AVzxZ2z53hCeKR50vBVetQSenjbKhwa1BQAA\\nAAAAAAAZaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldgAAAOp7InR5cGUiOiJ3ZWJhdXRobi\\n5nZXQiLCJjaGFsbGVuZ2UiOiJVMU5JVTBsSEFBQUFESFJwYldKbGNpMW5jbUZ1ZEFBQUFB\\nQUFBQUFHYzJoaE5URXlBQUFBUUswa1ZNUVIzbXlDcGxPRmtuUnJXLWpoUndfeE90UkJsWG\\ndJajZneTJxN2lzMTJVMFkxQ2tld1ZtbVVvV29FbHd4WkdDOFhEMmwzdDVJYVRaWUVNeWdJ\\nIiwib3JpZ2luIjoiaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldiIsImNyb3NzT3JpZ2luIj\\npmYWxzZX0AAAAA\\n-----END SSH SIGNATURE-----\\n\"\n      },\n      \"at\": \"2026-12-13T09:10:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "RoleRemoved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A role removed\",\n  \"description\": \"A member's role ended in the account's ledger, which the ledger's object writes at the asking of a member whose role in the ledger grants roles, after it checks the entry, and no client pushes: the member, the role it ends, the member who signed it, the digest of the member's previous role event, the signer's signature, and when it was written. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again. It ends each team membership and each drive grant of the member that stands before it.\",\n  \"x-permission\": \"boomdrive.roles.grant\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"member\",\n    \"role\",\n    \"by\",\n    \"previous\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"member\": {\n      \"description\": \"The member whose role it ends.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"role\": {\n      \"description\": \"The role it ends, the one the member holds, by its slug.\",\n      \"$ref\": \"shared.schema.json#/$defs/role\"\n    },\n    \"by\": {\n      \"description\": \"The member who removed it, who signed it: a member whose role in the ledger grants roles, the member themselves among them.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the member's previous role event, the leaf of its entry: the place in the member's chain of role events the entry was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `role-removed`, the domain's digest, the member, the role, `previous` and `by`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the removal was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"role\": \"operator\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"previous\": \"sha256:9a7153b0ad6925fbef7766aaa957206ffee0123b2c431576ae10c5a8001fcf3c\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEy71QQ5uFXHFnWrSdDNw9uGAKK0lahPOOb6u0fTxPvfpq17X/\\nrl9n+dMYJ+SeaAGmU93/oMzLN2Ru1dAM3T7WbAAAABFhcHAuYm9vbWRyaXZlLmRldgAAAA\\nx0aW1iZXItZ3JhbnQAAAAAAAAABnNoYTUxMgAAAZAAAAArd2ViYXV0aG4tc2stZWNkc2Et\\nc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAEkAAAAhAKrixS7AFDoi+NzRoAW1TeJf6v\\nAN7llHl4RsoIUKfFLuAAAAIBrJ22cFsReOtm/qLGKTg0q/fdiqs9Y59kKTJaPqfMHDBQAA\\nAAcAAAAZaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldgAAAOp7InR5cGUiOiJ3ZWJhdXRobi\\n5nZXQiLCJjaGFsbGVuZ2UiOiJVMU5JVTBsSEFBQUFESFJwYldKbGNpMW5jbUZ1ZEFBQUFB\\nQUFBQUFHYzJoaE5URXlBQUFBUUNFMjJVTjg2QkRiMkJsSkQwaFAyYVpvbkdIOHNCeVhaNn\\ndhbW5XTl9qWVdibW1IX3NWblUtV3B2dWphcVJ1UU1uOGstcVNHTzJRVDN0WmVsdFhtRk9j\\nIiwib3JpZ2luIjoiaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldiIsImNyb3NzT3JpZ2luIj\\npmYWxzZX0AAAAA\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-13T15:00:00Z\"\n    },\n    {\n      \"member\": \"mbr-9a7e6d5c-4b3a-4f2e-8d1c-0b9a8f7e6d5c\",\n      \"role\": \"owner\",\n      \"by\": \"mbr-9a7e6d5c-4b3a-4f2e-8d1c-0b9a8f7e6d5c\",\n      \"previous\": \"sha256:ef0dd08b20b08a0b64755f4b65a0e93894523169349241b12e2957c1eb79693f\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgLNaARS\\nKe70UNuso/rtPyEJuLpUL6NlGXhInTCXqqkG8AAAAEc3NoOgAAAAx0aW1iZXItZ3JhbnQA\\nAAAAAAAABnNoYTUxMgAAAGcAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAABA6U\\n5TsT8vGaiIE4cscaqGcG1tGFruEi1sU23Bpc60WVn2kGr3xsAVyVLtTMtx/ltBtgIT8gwn\\nI2tgNi1Do5fTCgEAAAAH\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-13T16:00:00Z\"\n    }\n  ]\n}\n",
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
