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
///An event's digest: `sha256:` and the lowercase hex of its entry's leaf in the ledger's tree, which every copy of the ledger computes alike: a key event's, or a role event's.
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
///The store's drive, by its id as a store's id writes it, or `local` for a store of the host's own drive.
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
///A drive's start in the account's ledger, which the ledger's object writes at the member's own asking, after it checks the entry, and no client pushes: the drive, the member who started it, their signature, and when it was written. The signature is an `sshsig` in `timber-grant`, by a key that stands for the member, over the lines `timber-grant/1`, `drive-started`, the domain's digest, the drive and the member, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.DriveStarted")]
#[serde(deny_unknown_fields)]
pub struct DriveStarted {
    ///When the start was written.
    pub at: ::std::string::String,
    ///The drive started, by its id: a UUID in lower case, derived from the Account, the member and the start.
    pub drive: ::std::string::String,
    ///The member who started the drive, who asked for it.
    pub member: Member,
    ///The start, signed by a key that stands for the member: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `drive-started`, the domain's digest, the drive and the member.
    pub signature: Sshsig,
}
///A member's first key in the account's ledger, which the ledger's object writes at the member's own sign-in and no client pushes: the member, the passkey's credential, its key in OpenSSH's form, when the sign-in that vouches for it was made, and when it was written. It opens the member's chain of key events.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.FirstKeyRegistered")]
#[serde(deny_unknown_fields)]
pub struct FirstKeyRegistered {
    ///When the first key was written.
    pub at: ::std::string::String,
    ///The passkey's credential id.
    pub credential: Credential,
    ///The passkey's public key in OpenSSH's form, its application the relying party that made it.
    pub key: Key,
    ///The member whose first key it is, who asked for it.
    pub member: Member,
    ///When the member's sign-in that vouches for the key was made: the key's proof.
    #[serde(rename = "signedIn")]
    pub signed_in: ::std::string::String,
}
///A member's first role in the account's ledger, which the ledger's object writes at the member's own sign-in, from the role of their membership, and no client pushes: the member, the role, when the sign-in that vouches for it was made, and when it was written. It opens the member's chain of role events, and the ledger writes it only where it holds no role event of the member.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.FirstRoleRegistered")]
#[serde(deny_unknown_fields)]
pub struct FirstRoleRegistered {
    ///When the first role was written.
    pub at: ::std::string::String,
    ///The member whose first role it is, who asked for it.
    pub member: Member,
    ///The role of the member's membership at the sign-in, by its slug.
    pub role: Role,
    ///When the member's sign-in that vouches for the role was made: the role's proof.
    #[serde(rename = "signedIn")]
    pub signed_in: ::std::string::String,
}
///A store's signed head, as the tool that keeps the store wrote it into its account's ledger after a signed act: the store and its drive, the host that wrote it, the store's tree's size and root, and the head as the tool signed it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.HeadWritten")]
#[serde(deny_unknown_fields)]
pub struct HeadWritten {
    ///When the head was written.
    pub at: ::std::string::String,
    ///The head as its tool signed it, a signed note, as text. The ledger keeps it as written and verifies none of it.
    pub checkpoint: ::std::string::String,
    ///The store's drive, or `local` for the host's own.
    pub drive: Drive,
    ///The host that wrote the head, which pushes it.
    pub host: Host,
    ///The store's tree's root at that size.
    pub root: Root,
    ///The size of the store's tree at the head: the number of its log's events.
    pub size: i64,
    ///The store whose head it is.
    pub store: Store,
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
///A host's key in the account's ledger, which the ledger's object writes for its Account at the host's attach and no client pushes: the host, its key in OpenSSH's form, the attach code that vouches for it, the digest of the host's previous key event, but for its first, and when it was written. No machine's name is in it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.HostKeyRegistered")]
#[serde(deny_unknown_fields)]
pub struct HostKeyRegistered {
    ///When the registration was written.
    pub at: ::std::string::String,
    ///The attach code the host took, by its id: the key's proof.
    pub code: Code,
    ///The host whose key it is, the id its key gives it.
    pub host: Host,
    ///The host's Ed25519 key in OpenSSH's form.
    pub key: HostKey,
    ///The digest of the host's previous key event, the leaf of its entry; absent from the host's first registration.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub previous: ::std::option::Option<Digest>,
}
///A host's key revoked in the account's ledger, which the ledger's object writes for its Account at the host's removal and no client pushes: the host, its key and the attach code of the registration it revokes, who removed the host, a member or a reset of the stage's test drives, the digest of the host's previous key event, the member's signature where a member removed it, and when it was written. No machine's name is in it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.HostKeyRevoked")]
#[serde(deny_unknown_fields)]
pub struct HostKeyRevoked {
    ///When the revocation was written.
    pub at: ::std::string::String,
    ///Who removed the host: the member, by their id, or a reset of the stage's test drives, by its principal.
    pub by: Remover,
    ///The attach code of the registration it revokes, by its id.
    pub code: Code,
    ///The host whose key it revokes.
    pub host: Host,
    ///The revoked key in OpenSSH's form, as its registration names it.
    pub key: HostKey,
    ///The digest of the host's previous key event, the leaf of its entry.
    pub previous: Digest,
    ///The signature of the member who removed the host, by a key that stands for them: an armored `sshsig` in the namespace `timber-key` over the lines `timber-key/1`, `host-revoked`, the domain's digest, the host, the key, the previous key event and the member, each ending in a newline. A member's removal carries it, and a reset's does not.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub signature: ::std::option::Option<Sshsig>,
}
///A store's signed head, as the store's object in the cloud wrote it into its account's ledger in an hour that the head moved, which no client pushes: the store and its drive, the store's tree's size and root, and the head as the store's object signed it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.HourlyHeadWritten")]
#[serde(deny_unknown_fields)]
pub struct HourlyHeadWritten {
    ///When the head was written.
    pub at: ::std::string::String,
    ///The head as the store's object signed it, a signed note whose origin is `boomdrive.dev/<class>/<store id>`, as text. The ledger keeps it as written and verifies none of it.
    pub checkpoint: ::std::string::String,
    ///The store's drive, by its id: a drive the cloud keeps, never `local`.
    pub drive: Drive,
    ///The store's tree's root at that size.
    pub root: Root,
    ///The size of the store's tree at the head: the number of its log's events.
    pub size: i64,
    ///The store whose head it is.
    pub store: Store,
}
///A passkey's public key as OpenSSH writes a security key's: `sk-ecdsa-sha2-nistp256@openssh.com`, a space, and the base64 of the key type, the curve, the point and the application, the relying party that made it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Key(pub ::std::string::String);
impl ::std::ops::Deref for Key {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Key> for ::std::string::String {
    fn from(value: Key) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Key {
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
///A member's later key in the account's ledger, which the ledger's object writes at the member's own asking, after it checks the entry, and no client pushes: the member, the key in OpenSSH's form, the passkey's credential where the key is a passkey, the digest of the member's previous key event, a signature by a key that stands for the member and the new key's own, and when it was written. Each signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.MemberKeyRegistered")]
#[serde(deny_unknown_fields)]
pub struct MemberKeyRegistered {
    ///When the registration was written.
    pub at: ::std::string::String,
    ///The passkey's credential id, where the key is a passkey.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub credential: ::std::option::Option<Credential>,
    ///The new key in OpenSSH's form, a security key's or a passkey's.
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
///A member's key revoked in the account's ledger, which the ledger's object writes at the asking of the member or of a member who may revoke any member's key, after it checks the entry, and no client pushes: the member and the key, the member who revoked it, the digest of the member's previous key event, the revoker's signature, and when it was written. The signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.MemberKeyRevoked")]
#[serde(deny_unknown_fields)]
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
///A person's key as OpenSSH writes a security key's or a passkey's: `sk-ecdsa-sha2-nistp256@openssh.com` or `sk-ssh-ed25519@openssh.com`, a space, and the base64 of its blob, with no comment.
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
///Who removed a host: a member, by the id the cloud minted for them, mbr- and a UUID in lower case; or a reset of a stage's test drives, by its principal, test-drives: and the Account's id, a UUID in lower case.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Remover(pub ::std::string::String);
impl ::std::ops::Deref for Remover {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Remover> for ::std::string::String {
    fn from(value: Remover) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Remover {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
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
///A member's role granted in the account's ledger, in place of the one they hold, which the ledger's object writes at the asking of a member whose role in the ledger grants roles, after it checks the entry, and no client pushes: the member, the role, the member who signed it, the digest of the member's previous role event, the signer's signature, and when it was written. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.RoleGranted")]
#[serde(deny_unknown_fields)]
pub struct RoleGranted {
    ///When the grant was written.
    pub at: ::std::string::String,
    ///The member who granted it, who signed it: a member whose role in the ledger grants roles.
    pub by: Member,
    ///The member whose role it gives.
    pub member: Member,
    ///The digest of the member's previous role event, the leaf of its entry: the place in the member's chain of role events the entry was signed for.
    pub previous: Digest,
    ///The role it gives the member, by its slug.
    pub role: Role,
    ///The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `role-granted`, the domain's digest, the member, the role, `previous` and `by`.
    pub signature: Sshsig,
}
///A member's role ended in the account's ledger, which the ledger's object writes at the asking of a member whose role in the ledger grants roles, after it checks the entry, and no client pushes: the member, the role it ends, the member who signed it, the digest of the member's previous role event, the signer's signature, and when it was written. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.RoleRemoved")]
#[serde(deny_unknown_fields)]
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
impl ::livestore_schema::SchemaType for Key {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Member {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for PersonKey {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Remover {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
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
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 1,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 1's events share: a store's name, a drive or `local`, a host and a tree's root, of a head, and a store's name, a drive and a tree's root, of an hourly head; a member, a passkey's credential and its key in OpenSSH's form, of a first key; a host's key in OpenSSH's form, an attach code's id, who removed a host and a key event's digest, of a host's key events; an armored `sshsig`, of a member's removal of a host; a person's key in OpenSSH's form and an armored `sshsig`, of a member's key events; a role's slug, of a member's role events; and a member and an armored `sshsig`, of a drive's start. The examples of a member's key events, of a member's removal of a host, of a member's role events and of a drive's start are of one domain, whose digest is `sha256:b79633cacba3e9fba12465963784d2b9013a8d95c14ab79dc3334b3b556ba6ef`: each key event's signature, a host's removal's among them, is over its message in the namespace `timber-key`, and each grant's, removal's and start's over its message in the namespace `timber-grant`, built from the event's fields and that digest, by keys made in software and signed as a passkey or a security key signs, whose private halves were not kept.\",\n  \"$defs\": {\n    \"store\": {\n      \"description\": \"A store, by its name as a store's id writes it: 1 to 32 lowercase letters and digits, starting with a letter.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[a-z][a-z0-9]{0,31}$\"\n    },\n    \"drive\": {\n      \"description\": \"The store's drive, by its id as a store's id writes it, or `local` for a store of the host's own drive.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    },\n    \"host\": {\n      \"description\": \"A host, by its id as the cloud names it: hst- and 32 hexadecimal digits in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^hst-[0-9a-f]{32}$\"\n    },\n    \"root\": {\n      \"description\": \"A tree's root, the 32 bytes of its SHA-256 hash in base64 with its padding, as a checkpoint writes it.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[A-Za-z0-9+/]{42}[AEIMQUYcgkosw048]=$\"\n    },\n    \"member\": {\n      \"description\": \"A member, by the id the cloud minted for them: mbr- and a UUID in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^mbr-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$\"\n    },\n    \"remover\": {\n      \"description\": \"Who removed a host: a member, by the id the cloud minted for them, mbr- and a UUID in lower case; or a reset of a stage's test drives, by its principal, test-drives: and the Account's id, a UUID in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^(mbr-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}|test-drives:[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})$\"\n    },\n    \"credential\": {\n      \"description\": \"A passkey's credential id in base64url with no padding: 1 to 1364 characters, the most that WebAuthn's 1,023 bytes give.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 1364,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    },\n    \"key\": {\n      \"description\": \"A passkey's public key as OpenSSH writes a security key's: `sk-ecdsa-sha2-nistp256@openssh.com`, a space, and the base64 of the key type, the curve, the point and the application, the relying party that made it.\",\n      \"type\": \"string\",\n      \"pattern\": \"^sk-ecdsa-sha2-nistp256@openssh\\\\.com [A-Za-z0-9+/]+={0,2}$\"\n    },\n    \"host_key\": {\n      \"description\": \"A host's Ed25519 key as OpenSSH writes it: `ssh-ed25519`, a space, and the base64 of the key type and the key's 32 bytes.\",\n      \"type\": \"string\",\n      \"pattern\": \"^ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI[A-Za-z0-9+/]{43}$\"\n    },\n    \"code\": {\n      \"description\": \"An attach code, by its id: a UUID in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$\"\n    },\n    \"digest\": {\n      \"description\": \"An event's digest: `sha256:` and the lowercase hex of its entry's leaf in the ledger's tree, which every copy of the ledger computes alike: a key event's, or a role event's.\",\n      \"type\": \"string\",\n      \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n    },\n    \"person_key\": {\n      \"description\": \"A person's key as OpenSSH writes a security key's or a passkey's: `sk-ecdsa-sha2-nistp256@openssh.com` or `sk-ssh-ed25519@openssh.com`, a space, and the base64 of its blob, with no comment.\",\n      \"type\": \"string\",\n      \"pattern\": \"^(sk-ecdsa-sha2-nistp256|sk-ssh-ed25519)@openssh\\\\.com [A-Za-z0-9+/]+={0,2}$\"\n    },\n    \"sshsig\": {\n      \"description\": \"A person's signature: an armored `sshsig`, as `ssh-keygen -Y sign` writes it, each line of base64 at most 76 characters, at most 4,096 characters in all.\",\n      \"type\": \"string\",\n      \"maxLength\": 4096,\n      \"pattern\": \"^-----BEGIN SSH SIGNATURE-----\\n(?:[A-Za-z0-9+/=]{1,76}\\n)+-----END SSH SIGNATURE-----\\n?$\"\n    },\n    \"role\": {\n      \"description\": \"A role, by its slug as the roles' definition names it: a lowercase letter and then up to 47 lowercase letters, digits or hyphens. The ledger's object takes only a role that the definition holds.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[a-z][a-z0-9-]{0,47}$\"\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "DriveStarted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A drive started\",\n  \"description\": \"A drive's start in the account's ledger, which the ledger's object writes at the member's own asking, after it checks the entry, and no client pushes: the drive, the member who started it, their signature, and when it was written. The signature is an `sshsig` in `timber-grant`, by a key that stands for the member, over the lines `timber-grant/1`, `drive-started`, the domain's digest, the drive and the member, so every copy checks it again.\",\n  \"x-permission\": \"boomdrive.drive.create\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"drive\",\n    \"member\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"drive\": {\n      \"description\": \"The drive started, by its id: a UUID in lower case, derived from the Account, the member and the start.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$\"\n    },\n    \"member\": {\n      \"description\": \"The member who started the drive, who asked for it.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"signature\": {\n      \"description\": \"The start, signed by a key that stands for the member: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `drive-started`, the domain's digest, the drive and the member.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the start was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"drive\": \"0bc8f58a-dcdf-80a9-974d-71196d4a35ed\",\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgr0L9GX\\n3NrFArCiLGeNyUJT5b8/NJx6YxOkNWkVulWMoAAAAEc3NoOgAAAAx0aW1iZXItZ3JhbnQA\\nAAAAAAAABnNoYTUxMgAAAGcAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAABAil\\nuqI4RBv9VUQK/vnx/RyMiadOm03AWDugPJTSJbo75l9wLUh6+JioUB4a7hT+TmkHJFfhH9\\nKyOt2NaZZ5FHCgEAAAAB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T09:20:00Z\"\n    },\n    {\n      \"drive\": \"a3459958-b39d-8194-9de9-dbc3599bef7f\",\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgr0L9GX\\n3NrFArCiLGeNyUJT5b8/NJx6YxOkNWkVulWMoAAAAEc3NoOgAAAAx0aW1iZXItZ3JhbnQA\\nAAAAAAAABnNoYTUxMgAAAGcAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAABA9H\\n0DmZLv9mKGFjKf1QoCFPwNwS+rW75O5sSbFrm5ODX92BvpYIZ9ZarsL03rM3ub10JtTAPo\\npIl5I9zNLr/3DwEAAAAB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-14T11:05:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "FirstKeyRegistered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A first key registered\",\n  \"description\": \"A member's first key in the account's ledger, which the ledger's object writes at the member's own sign-in and no client pushes: the member, the passkey's credential, its key in OpenSSH's form, when the sign-in that vouches for it was made, and when it was written. It opens the member's chain of key events.\",\n  \"x-permission\": \"boomdrive.read\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"member\", \"credential\", \"key\", \"signedIn\", \"at\"],\n  \"properties\": {\n    \"member\": {\n      \"description\": \"The member whose first key it is, who asked for it.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"credential\": {\n      \"description\": \"The passkey's credential id.\",\n      \"$ref\": \"shared.schema.json#/$defs/credential\"\n    },\n    \"key\": {\n      \"description\": \"The passkey's public key in OpenSSH's form, its application the relying party that made it.\",\n      \"$ref\": \"shared.schema.json#/$defs/key\"\n    },\n    \"signedIn\": {\n      \"description\": \"When the member's sign-in that vouches for the key was made: the key's proof.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"at\": {\n      \"description\": \"When the first key was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"member\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"credential\": \"Xq9VWm1QfE3dJ2rT8uYbNg\",\n      \"key\": \"sk-ecdsa-sha2-nistp256@openssh.com AAAAInNrLWVjZHNhLXNoYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAAAIbmlzdHAyNTYAAABBBGsX0fLhLEJH+Lzm5WOkQPJ3A32BLeszoPShOUXYmMKWT+NC4v4af5uO5+tKfA+eFivOM1drMV7Oy7ZAaDe/UfUAAAARYXBwLmJvb21kcml2ZS5kZXY=\",\n      \"signedIn\": \"2026-12-12T09:28:00Z\",\n      \"at\": \"2026-12-12T09:30:00Z\"\n    },\n    {\n      \"member\": \"mbr-9a7e6d5c-4b3a-4f2e-8d1c-0b9a8f7e6d5c\",\n      \"credential\": \"pL4kR7sT2vW9xY1zA3bC5dE6fG8hJ0kM\",\n      \"key\": \"sk-ecdsa-sha2-nistp256@openssh.com AAAAInNrLWVjZHNhLXNoYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAAAIbmlzdHAyNTYAAABBBB76xlvwexoemgRqmosX4BT/68+Y6RHaYl8TgdyhRQz77HIS64YdpG4arlrwwyuwO7T9Z8RcjrxPjzeDss8SwlwAAAARYXBwLmJvb21kcml2ZS5kZXY=\",\n      \"signedIn\": \"2026-12-12T10:05:00Z\",\n      \"at\": \"2026-12-12T10:06:30Z\"\n    }\n  ]\n}\n",
        ),
        (
            "FirstRoleRegistered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A first role registered\",\n  \"description\": \"A member's first role in the account's ledger, which the ledger's object writes at the member's own sign-in, from the role of their membership, and no client pushes: the member, the role, when the sign-in that vouches for it was made, and when it was written. It opens the member's chain of role events, and the ledger writes it only where it holds no role event of the member.\",\n  \"x-permission\": \"boomdrive.read\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"member\",\n    \"role\",\n    \"signedIn\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"member\": {\n      \"description\": \"The member whose first role it is, who asked for it.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"role\": {\n      \"description\": \"The role of the member's membership at the sign-in, by its slug.\",\n      \"$ref\": \"shared.schema.json#/$defs/role\"\n    },\n    \"signedIn\": {\n      \"description\": \"When the member's sign-in that vouches for the role was made: the role's proof.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"at\": {\n      \"description\": \"When the first role was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"member\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"role\": \"owner\",\n      \"signedIn\": \"2026-12-12T09:28:00Z\",\n      \"at\": \"2026-12-12T09:30:00Z\"\n    },\n    {\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"role\": \"viewer\",\n      \"signedIn\": \"2026-12-12T10:40:00Z\",\n      \"at\": \"2026-12-12T10:40:30Z\"\n    }\n  ]\n}\n",
        ),
        (
            "HeadWritten",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A head written\",\n  \"description\": \"A store's signed head, as the tool that keeps the store wrote it into its account's ledger after a signed act: the store and its drive, the host that wrote it, the store's tree's size and root, and the head as the tool signed it.\",\n  \"x-permission\": \"timber.head\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"store\", \"drive\", \"host\", \"size\", \"root\", \"checkpoint\", \"at\"],\n  \"properties\": {\n    \"store\": {\n      \"description\": \"The store whose head it is.\",\n      \"$ref\": \"shared.schema.json#/$defs/store\"\n    },\n    \"drive\": {\n      \"description\": \"The store's drive, or `local` for the host's own.\",\n      \"$ref\": \"shared.schema.json#/$defs/drive\"\n    },\n    \"host\": {\n      \"description\": \"The host that wrote the head, which pushes it.\",\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"size\": {\n      \"description\": \"The size of the store's tree at the head: the number of its log's events.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"root\": {\n      \"description\": \"The store's tree's root at that size.\",\n      \"$ref\": \"shared.schema.json#/$defs/root\"\n    },\n    \"checkpoint\": {\n      \"description\": \"The head as its tool signed it, a signed note, as text. The ledger keeps it as written and verifies none of it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"at\": {\n      \"description\": \"When the head was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"store\": \"boom\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"host\": \"hst-21fe31dfa154a261626bf854046fd227\",\n      \"size\": 12,\n      \"root\": \"bQwYhLVQM2np+Hnphq8LrWkFlWAEJFblSyfJk0GNEw8=\",\n      \"checkpoint\": \"boomdrive.dev/boom/7c9e6679-7425-40de-944b-e07fc1f90ae7\\n12\\nbQwYhLVQM2np+Hnphq8LrWkFlWAEJFblSyfJk0GNEw8=\\n\\n— boomdrive.dev/boom/7c9e6679-7425-40de-944b-e07fc1f90ae7 e1P7yWjsSf5FJsrDH6SYmyFird9EDqwZCP30Il3nDkj1h7GxNmXJ7kvcgG3mK8o1lxrGimvIu9m8xXBcvgyFF7n9bms=\\n\",\n      \"at\": \"2026-12-12T09:30:00Z\"\n    },\n    {\n      \"store\": \"sluice\",\n      \"drive\": \"local\",\n      \"host\": \"hst-21fe31dfa154a261626bf854046fd227\",\n      \"size\": 3,\n      \"root\": \"8KC60fL2sp05/U+C5fErQgdgMwvlNyE+O/SIP4pd1lY=\",\n      \"checkpoint\": \"boomdrive.dev/sluice/local/hst-21fe31dfa154a261626bf854046fd227\\n3\\n8KC60fL2sp05/U+C5fErQgdgMwvlNyE+O/SIP4pd1lY=\\n\\n— boomdrive.dev/sluice/local/hst-21fe31dfa154a261626bf854046fd227 W1/Q/kcZw59FIpJrpoik3X3sU+m40KRZWLnUvonK6mb4w71WLBiLcJK3C1K5oCTWpXtFZ14SF1TZokYCvfIkb/6mEyU=\\n\",\n      \"at\": \"2026-12-12T09:31:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "HostKeyRegistered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A host's key registered\",\n  \"description\": \"A host's key in the account's ledger, which the ledger's object writes for its Account at the host's attach and no client pushes: the host, its key in OpenSSH's form, the attach code that vouches for it, the digest of the host's previous key event, but for its first, and when it was written. No machine's name is in it.\",\n  \"x-permission\": \"timber.key\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"host\", \"key\", \"code\", \"at\"],\n  \"properties\": {\n    \"host\": {\n      \"description\": \"The host whose key it is, the id its key gives it.\",\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"key\": {\n      \"description\": \"The host's Ed25519 key in OpenSSH's form.\",\n      \"$ref\": \"shared.schema.json#/$defs/host_key\"\n    },\n    \"code\": {\n      \"description\": \"The attach code the host took, by its id: the key's proof.\",\n      \"$ref\": \"shared.schema.json#/$defs/code\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the host's previous key event, the leaf of its entry; absent from the host's first registration.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"at\": {\n      \"description\": \"When the registration was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"host\": \"hst-21fe31dfa154a261626bf854046fd227\",\n      \"key\": \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINdamAGCsQq31Uv+08lkBzoO4XLz2qYjJa8CGmj3B1Ea\",\n      \"code\": \"0b7c4e8a-2f1d-4c6b-9a3e-5d8f7c6b4a21\",\n      \"at\": \"2026-12-12T09:20:00Z\"\n    },\n    {\n      \"host\": \"hst-21fe31dfa154a261626bf854046fd227\",\n      \"key\": \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINdamAGCsQq31Uv+08lkBzoO4XLz2qYjJa8CGmj3B1Ea\",\n      \"code\": \"6e2d9f1a-8b4c-4e7d-a1f3-0c5b9e8d7a64\",\n      \"previous\": \"sha256:4f1c9e2a7b3d8e6f0a5c1b9d7e3f2a8c6b4d0e9f1a7c3b5d8e2f6a0c4b9d7e1f\",\n      \"at\": \"2026-12-12T11:05:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "HostKeyRevoked",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A host's key revoked\",\n  \"description\": \"A host's key revoked in the account's ledger, which the ledger's object writes for its Account at the host's removal and no client pushes: the host, its key and the attach code of the registration it revokes, who removed the host, a member or a reset of the stage's test drives, the digest of the host's previous key event, the member's signature where a member removed it, and when it was written. No machine's name is in it.\",\n  \"x-permission\": \"timber.key\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"host\", \"key\", \"code\", \"by\", \"previous\", \"at\"],\n  \"properties\": {\n    \"host\": {\n      \"description\": \"The host whose key it revokes.\",\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"key\": {\n      \"description\": \"The revoked key in OpenSSH's form, as its registration names it.\",\n      \"$ref\": \"shared.schema.json#/$defs/host_key\"\n    },\n    \"code\": {\n      \"description\": \"The attach code of the registration it revokes, by its id.\",\n      \"$ref\": \"shared.schema.json#/$defs/code\"\n    },\n    \"by\": {\n      \"description\": \"Who removed the host: the member, by their id, or a reset of the stage's test drives, by its principal.\",\n      \"$ref\": \"shared.schema.json#/$defs/remover\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the host's previous key event, the leaf of its entry.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"signature\": {\n      \"description\": \"The signature of the member who removed the host, by a key that stands for them: an armored `sshsig` in the namespace `timber-key` over the lines `timber-key/1`, `host-revoked`, the domain's digest, the host, the key, the previous key event and the member, each ending in a newline. A member's removal carries it, and a reset's does not.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the revocation was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"host\": \"hst-21fe31dfa154a261626bf854046fd227\",\n      \"key\": \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINdamAGCsQq31Uv+08lkBzoO4XLz2qYjJa8CGmj3B1Ea\",\n      \"code\": \"0b7c4e8a-2f1d-4c6b-9a3e-5d8f7c6b4a21\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"previous\": \"sha256:9d2e7a4c1b8f3e6d0a5c9b2f7e4d1a8c3b6f0e9d2a7c4b1f8e3d6a0c5b9f2e7a\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgVKPCAj\\n2QH2fV0YefSd4bvQZiRUqTY6lEMBv9Gw7rjeAAAAAEc3NoOgAAAAp0aW1iZXIta2V5AAAA\\nAAAAAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQM8TPp\\nzTjKAKV35/wD0tGZdQUAjCoO/s9w9wXv9X+AtiWqFu7wLQQonC7B3evtmocHhCvgGKCeVA\\n6xVO66auEw8BAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-12T10:40:00Z\"\n    },\n    {\n      \"host\": \"hst-21fe31dfa154a261626bf854046fd227\",\n      \"key\": \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINdamAGCsQq31Uv+08lkBzoO4XLz2qYjJa8CGmj3B1Ea\",\n      \"code\": \"3f6a9c2e-7b1d-4e8a-9c5f-2d4b6e8a0c13\",\n      \"by\": \"test-drives:9b2e4c6a-1d3f-4a5b-8c7d-6e5f4a3b2c1d\",\n      \"previous\": \"sha256:4c8e2a6d0b9f7e5c3a1d8b6f4e2c0a9d7b5f3e1c8a6d4b2f0e9c7a5d3b1f8e6c\",\n      \"at\": \"2026-12-13T09:05:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "HourlyHeadWritten",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"An hourly head written\",\n  \"description\": \"A store's signed head, as the store's object in the cloud wrote it into its account's ledger in an hour that the head moved, which no client pushes: the store and its drive, the store's tree's size and root, and the head as the store's object signed it.\",\n  \"x-permission\": \"timber.head\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"store\", \"drive\", \"size\", \"root\", \"checkpoint\", \"at\"],\n  \"properties\": {\n    \"store\": {\n      \"description\": \"The store whose head it is.\",\n      \"$ref\": \"shared.schema.json#/$defs/store\"\n    },\n    \"drive\": {\n      \"description\": \"The store's drive, by its id: a drive the cloud keeps, never `local`.\",\n      \"$ref\": \"shared.schema.json#/$defs/drive\"\n    },\n    \"size\": {\n      \"description\": \"The size of the store's tree at the head: the number of its log's events.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"root\": {\n      \"description\": \"The store's tree's root at that size.\",\n      \"$ref\": \"shared.schema.json#/$defs/root\"\n    },\n    \"checkpoint\": {\n      \"description\": \"The head as the store's object signed it, a signed note whose origin is `boomdrive.dev/<class>/<store id>`, as text. The ledger keeps it as written and verifies none of it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"at\": {\n      \"description\": \"When the head was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"store\": \"flume\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"size\": 3,\n      \"root\": \"2Fo2W5CqQK8vfHMCyjcr/BvSSG8ZUUhLS+jyTiHNNd0=\",\n      \"checkpoint\": \"boomdrive.dev/FlumeStore/flume_7c9e6679-7425-40de-944b-e07fc1f90ae7\\n3\\n2Fo2W5CqQK8vfHMCyjcr/BvSSG8ZUUhLS+jyTiHNNd0=\\n\\n— boomdrive.dev/FlumeStore/flume_7c9e6679-7425-40de-944b-e07fc1f90ae7 eVlfrs55WN7LNn/TOrwNe1FMSyjMAoLKWZosn1YabLiA9ywXVj24RJ4ADFbxNHb25Y2PgeF4JCm9e4qivS/L3HQuxAI=\\n\",\n      \"at\": \"2026-12-12T10:00:00Z\"\n    },\n    {\n      \"store\": \"boom\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"size\": 12,\n      \"root\": \"3T/siCPoeocWVIUzAS+gvLdeXtFGE3SYJdk8j1SlwTM=\",\n      \"checkpoint\": \"boomdrive.dev/BoomStore/boom_7c9e6679-7425-40de-944b-e07fc1f90ae7\\n12\\n3T/siCPoeocWVIUzAS+gvLdeXtFGE3SYJdk8j1SlwTM=\\n\\n— boomdrive.dev/BoomStore/boom_7c9e6679-7425-40de-944b-e07fc1f90ae7 IJDBOEQDR+Sm5pT0wr1GMQHrNVUt8NS/duCvoljt0yjvxKHQ5SNdQKusYfZSongIGos/TR40owbql9YDmdDPTMFr4AQ=\\n\",\n      \"at\": \"2026-12-12T10:05:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MemberKeyRegistered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A member's later key registered\",\n  \"description\": \"A member's later key in the account's ledger, which the ledger's object writes at the member's own asking, after it checks the entry, and no client pushes: the member, the key in OpenSSH's form, the passkey's credential where the key is a passkey, the digest of the member's previous key event, a signature by a key that stands for the member and the new key's own, and when it was written. Each signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"boomdrive.read\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"member\",\n    \"key\",\n    \"previous\",\n    \"signature\",\n    \"possession\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"member\": {\n      \"description\": \"The member whose key it is, who asked for it.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"key\": {\n      \"description\": \"The new key in OpenSSH's form, a security key's or a passkey's.\",\n      \"$ref\": \"shared.schema.json#/$defs/person_key\"\n    },\n    \"credential\": {\n      \"description\": \"The passkey's credential id, where the key is a passkey.\",\n      \"$ref\": \"shared.schema.json#/$defs/credential\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the member's previous key event, the leaf of its entry: the place in the member's chain the entry was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for the member: an `sshsig` in `timber-key` over the lines `timber-key/1`, `registered`, the domain's digest, the member, the key, the credential or an empty line, and `previous`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"possession\": {\n      \"description\": \"The new key's own signature, that its member holds it: an `sshsig` in `timber-key` over the lines `timber-key/1`, `holds`, the member and the key.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the registration was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"key\": \"sk-ecdsa-sha2-nistp256@openssh.com AAAAInNrLWVjZHNhLXNoYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAAAIbmlzdHAyNTYAAABBBFfwuf3kAe3Gg9xQyqlhaL2hNKTCpCM2C/K9ffb9bzx153WKFWZOU9p8ltmygN1LZ4kw0hkEG/KqagEjmsTZLC8AAAARYXBwLmJvb21kcml2ZS5kZXY=\",\n      \"credential\": \"AISX5i9At4vB3xYi5jRywA\",\n      \"previous\": \"sha256:de5a1025c2ae9387788335b8c757acab3b7d89ab6ffc65ae2ac97ef5586949f7\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEb70h9bG+mFiCcykUTyP3N7KwThtetyg4ifH1yWY+WzcwEs21\\nLnTilJFWZMIqR3F4ZUXM3qEII3otvuHimGIXqgAAABFhcHAuYm9vbWRyaXZlLmRldgAAAA\\np0aW1iZXIta2V5AAAAAAAAAAZzaGE1MTIAAAGMAAAAK3dlYmF1dGhuLXNrLWVjZHNhLXNo\\nYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAABIAAAAIDit18IKrStRA5410R5P5FbHAErNv3\\nAKBbvZhv2nCpazAAAAIE4/X/jZjVO9JYUpsVx6s3vYGPSpMEoPUzSzZOVZm0lVBQAAAAAA\\nAAAZaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldgAAAOd7InR5cGUiOiJ3ZWJhdXRobi5nZX\\nQiLCJjaGFsbGVuZ2UiOiJVMU5JVTBsSEFBQUFDblJwYldKbGNpMXJaWGtBQUFBQUFBQUFC\\nbk5vWVRVeE1nQUFBRUFBLU4yOUtCTlF5WnYwWC1XQm1OUkpiMGNmRERGR0MyajB3OWFiM2\\nozZkJCMWNKM0lBWDl2dDBWZlRUN2pyeWNLUlBHVmJJb0tKQnl1bEZVNmF6UTEwIiwib3Jp\\nZ2luIjoiaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldiIsImNyb3NzT3JpZ2luIjpmYWxzZX\\n0AAAAA\\n-----END SSH SIGNATURE-----\\n\",\n      \"possession\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEV/C5/eQB7caD3FDKqWFovaE0pMKkIzYL8r199v1vPHXndYoV\\nZk5T2nyW2bKA3UtniTDSGQQb8qpqASOaxNksLwAAABFhcHAuYm9vbWRyaXZlLmRldgAAAA\\np0aW1iZXIta2V5AAAAAAAAAAZzaGE1MTIAAAGMAAAAK3dlYmF1dGhuLXNrLWVjZHNhLXNo\\nYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAABIAAAAIGR4s+O7JGr0Uqyk9I3rNj2szP9ECA\\nSXQv5lt1baub2YAAAAIFHJZYXkKSw3y9/P2ql4kazoeJQ+L0K/QTvhfyK0PURwBQAAAAAA\\nAAAZaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldgAAAOd7InR5cGUiOiJ3ZWJhdXRobi5nZX\\nQiLCJjaGFsbGVuZ2UiOiJVMU5JVTBsSEFBQUFDblJwYldKbGNpMXJaWGtBQUFBQUFBQUFC\\nbk5vWVRVeE1nQUFBRUFTZjM3LUFDSHlZanZvNEk2UWE1clpmR1FBNjhyaGdMWE0wSnM1ZG\\ntLczFTRzV6NEczaXFFY1pNY1lkbGpWTHlWY3ZZMk9mMXd6SENrWkprSFJLbkYzIiwib3Jp\\nZ2luIjoiaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldiIsImNyb3NzT3JpZ2luIjpmYWxzZX\\n0AAAAA\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-12T10:15:00Z\"\n    },\n    {\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"key\": \"sk-ssh-ed25519@openssh.com AAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAILCjX+7G8c+YNsJLRPoDaTWYDtFDDzopYxnet3HvYvBJAAAABHNzaDo=\",\n      \"previous\": \"sha256:c10732ecd5a20c9e1790dedd8eb8794dba02478eb36fddf28642534a49a6d405\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEb70h9bG+mFiCcykUTyP3N7KwThtetyg4ifH1yWY+WzcwEs21\\nLnTilJFWZMIqR3F4ZUXM3qEII3otvuHimGIXqgAAABFhcHAuYm9vbWRyaXZlLmRldgAAAA\\np0aW1iZXIta2V5AAAAAAAAAAZzaGE1MTIAAAGOAAAAK3dlYmF1dGhuLXNrLWVjZHNhLXNo\\nYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAABKAAAAIQDkpa4cnCm99TKQZdCXp1FtghGk72\\naetQH2TZkLv1zEqAAAACEA2Y6PWtYIdc/E9h/27/mxKhRMMf6TjseOCQqdZTrKlLEFAAAA\\nAAAAABlodHRwczovL2FwcC5ib29tZHJpdmUuZGV2AAAA53sidHlwZSI6IndlYmF1dGhuLm\\ndldCIsImNoYWxsZW5nZSI6IlUxTklVMGxIQUFBQUNuUnBiV0psY2kxclpYa0FBQUFBQUFB\\nQUJuTm9ZVFV4TWdBQUFFQXM3YzctUHA4ZzY3OTE3YXB4b01lc1BBVG5zZks5QVY4c0Q0VF\\nJOUG5oZm9PVDFsemQxODItUFVmUXRJcDNycXExT2x3VEFQM016RklrMV94SkV5MEEiLCJv\\ncmlnaW4iOiJodHRwczovL2FwcC5ib29tZHJpdmUuZGV2IiwiY3Jvc3NPcmlnaW4iOmZhbH\\nNlfQAAAAA=\\n-----END SSH SIGNATURE-----\\n\",\n      \"possession\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgsKNf7s\\nbxz5g2wktE+gNpNZgO0UMPOiljGd63ce9i8EkAAAAEc3NoOgAAAAp0aW1iZXIta2V5AAAA\\nAAAAAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQPFurT\\nwJOvBZ61pigrfmieegnqGoe+4EdWwMZC/xPPSgL8QAZjUNXILT7rKS8PnH+vLzKLNPyCKA\\n6frKnKrB4QgBAAAABw==\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-12T10:40:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MemberKeyRevoked",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A member's key revoked\",\n  \"description\": \"A member's key revoked in the account's ledger, which the ledger's object writes at the asking of the member or of a member who may revoke any member's key, after it checks the entry, and no client pushes: the member and the key, the member who revoked it, the digest of the member's previous key event, the revoker's signature, and when it was written. The signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"boomdrive.read\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"member\",\n    \"key\",\n    \"by\",\n    \"previous\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"member\": {\n      \"description\": \"The member whose key it revokes.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"key\": {\n      \"description\": \"The revoked key in OpenSSH's form, as its registration names it.\",\n      \"$ref\": \"shared.schema.json#/$defs/person_key\"\n    },\n    \"by\": {\n      \"description\": \"The member who revoked it, who asked for it: the member themselves, or a member who may revoke any member's key.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the member's previous key event, the leaf of its entry: the place in the member's chain the entry was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for the revoker: an `sshsig` in `timber-key` over the lines `timber-key/1`, `revoked`, the domain's digest, the member, the key, `previous` and `by`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the revocation was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"key\": \"sk-ecdsa-sha2-nistp256@openssh.com AAAAInNrLWVjZHNhLXNoYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAAAIbmlzdHAyNTYAAABBBFfwuf3kAe3Gg9xQyqlhaL2hNKTCpCM2C/K9ffb9bzx153WKFWZOU9p8ltmygN1LZ4kw0hkEG/KqagEjmsTZLC8AAAARYXBwLmJvb21kcml2ZS5kZXY=\",\n      \"by\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"previous\": \"sha256:1d5f0fcd82cdb8b9bcaee06eeb5f5f5c533a1015659d512c42c4743acca14512\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgsKNf7s\\nbxz5g2wktE+gNpNZgO0UMPOiljGd63ce9i8EkAAAAEc3NoOgAAAAp0aW1iZXIta2V5AAAA\\nAAAAAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQIJ1gO\\nUJszZr8pcRXFixX2mC6/MI4AK9mK7HKQECJ8kxzrByBKwfsok8WqHpL/D3/wmcG2TzV89f\\n/o/Hhm0osg4BAAAACA==\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-12T11:05:00Z\"\n    },\n    {\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"key\": \"sk-ssh-ed25519@openssh.com AAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAILCjX+7G8c+YNsJLRPoDaTWYDtFDDzopYxnet3HvYvBJAAAABHNzaDo=\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"previous\": \"sha256:37d0c6ba42a8bdeb098a5ef03e416924c3ff3a4ae2e3c420ee5ad5f142ea169d\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEulLzKsUaSflVftDE/H/3nmMAg6hyakKqKcw4mMtyyEPLWIzA\\nwXeaKrVNeUVIAOptfmGwgQ96I5m2i0nKFr543QAAABFhcHAuYm9vbWRyaXZlLmRldgAAAA\\np0aW1iZXIta2V5AAAAAAAAAAZzaGE1MTIAAAGMAAAAK3dlYmF1dGhuLXNrLWVjZHNhLXNo\\nYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAABIAAAAIBSZgUoGMjCeQnshQ7wCSMDwKGk+26\\nA1c64aSbl94gShAAAAIA6OPp8KnUp7IV1jMlaBzxzvUBTLckxFmhPp073++CX3BQAAAAAA\\nAAAZaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldgAAAOd7InR5cGUiOiJ3ZWJhdXRobi5nZX\\nQiLCJjaGFsbGVuZ2UiOiJVMU5JVTBsSEFBQUFDblJwYldKbGNpMXJaWGtBQUFBQUFBQUFC\\nbk5vWVRVeE1nQUFBRUIyX3FkWmx0dzkzRXpwNzdtSnN2SXdOeWJHU0tQZTJxbWxxanRfSm\\nhaT1NIS1ZRUlNKSEk2bTdOVmtUS1NOMkR6ajltaHphWTd1bUtoRnU4anBfWGtNIiwib3Jp\\nZ2luIjoiaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldiIsImNyb3NzT3JpZ2luIjpmYWxzZX\\n0AAAAA\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-12T11:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "RoleGranted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A role granted\",\n  \"description\": \"A member's role granted in the account's ledger, in place of the one they hold, which the ledger's object writes at the asking of a member whose role in the ledger grants roles, after it checks the entry, and no client pushes: the member, the role, the member who signed it, the digest of the member's previous role event, the signer's signature, and when it was written. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"boomdrive.roles.grant\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"member\",\n    \"role\",\n    \"by\",\n    \"previous\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"member\": {\n      \"description\": \"The member whose role it gives.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"role\": {\n      \"description\": \"The role it gives the member, by its slug.\",\n      \"$ref\": \"shared.schema.json#/$defs/role\"\n    },\n    \"by\": {\n      \"description\": \"The member who granted it, who signed it: a member whose role in the ledger grants roles.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the member's previous role event, the leaf of its entry: the place in the member's chain of role events the entry was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `role-granted`, the domain's digest, the member, the role, `previous` and `by`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the grant was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"role\": \"operator\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"previous\": \"sha256:a92e142112e5e189df790658e9a7094512b766a041e65d465a47225b52b6c42b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEy71QQ5uFXHFnWrSdDNw9uGAKK0lahPOOb6u0fTxPvfpq17X/\\nrl9n+dMYJ+SeaAGmU93/oMzLN2Ru1dAM3T7WbAAAABFhcHAuYm9vbWRyaXZlLmRldgAAAA\\nx0aW1iZXItZ3JhbnQAAAAAAAAABnNoYTUxMgAAAZAAAAArd2ViYXV0aG4tc2stZWNkc2Et\\nc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAEkAAAAgMxIE6EFTeYcFuje16gCSV43GIl\\nZzjrKoQhb+s6tGffIAAAAhALwNdzup7zyAtk3SGL4OM8nyZpKhe0an7ynDArL4/HXABQAA\\nAAcAAAAZaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldgAAAOp7InR5cGUiOiJ3ZWJhdXRobi\\n5nZXQiLCJjaGFsbGVuZ2UiOiJVMU5JVTBsSEFBQUFESFJwYldKbGNpMW5jbUZ1ZEFBQUFB\\nQUFBQUFHYzJoaE5URXlBQUFBUU5FSU5QNU43VHo0SmwyRWotWkgwTXUwNDd3UkhaZFhBdn\\nEwM3JZVjltR2NkbEVCMHNXa1BRMVZqNVZFZnBpMk0xUHJxZ21IVHpqOEhfVU05VTc2cXBF\\nIiwib3JpZ2luIjoiaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldiIsImNyb3NzT3JpZ2luIj\\npmYWxzZX0AAAAA\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-13T09:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "RoleRemoved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A role removed\",\n  \"description\": \"A member's role ended in the account's ledger, which the ledger's object writes at the asking of a member whose role in the ledger grants roles, after it checks the entry, and no client pushes: the member, the role it ends, the member who signed it, the digest of the member's previous role event, the signer's signature, and when it was written. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"boomdrive.roles.grant\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"member\",\n    \"role\",\n    \"by\",\n    \"previous\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"member\": {\n      \"description\": \"The member whose role it ends.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"role\": {\n      \"description\": \"The role it ends, the one the member holds, by its slug.\",\n      \"$ref\": \"shared.schema.json#/$defs/role\"\n    },\n    \"by\": {\n      \"description\": \"The member who removed it, who signed it: a member whose role in the ledger grants roles, the member themselves among them.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the member's previous role event, the leaf of its entry: the place in the member's chain of role events the entry was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `role-removed`, the domain's digest, the member, the role, `previous` and `by`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the removal was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"role\": \"operator\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"previous\": \"sha256:9a7153b0ad6925fbef7766aaa957206ffee0123b2c431576ae10c5a8001fcf3c\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEy71QQ5uFXHFnWrSdDNw9uGAKK0lahPOOb6u0fTxPvfpq17X/\\nrl9n+dMYJ+SeaAGmU93/oMzLN2Ru1dAM3T7WbAAAABFhcHAuYm9vbWRyaXZlLmRldgAAAA\\nx0aW1iZXItZ3JhbnQAAAAAAAAABnNoYTUxMgAAAZAAAAArd2ViYXV0aG4tc2stZWNkc2Et\\nc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAEkAAAAhAKrixS7AFDoi+NzRoAW1TeJf6v\\nAN7llHl4RsoIUKfFLuAAAAIBrJ22cFsReOtm/qLGKTg0q/fdiqs9Y59kKTJaPqfMHDBQAA\\nAAcAAAAZaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldgAAAOp7InR5cGUiOiJ3ZWJhdXRobi\\n5nZXQiLCJjaGFsbGVuZ2UiOiJVMU5JVTBsSEFBQUFESFJwYldKbGNpMW5jbUZ1ZEFBQUFB\\nQUFBQUFHYzJoaE5URXlBQUFBUUNFMjJVTjg2QkRiMkJsSkQwaFAyYVpvbkdIOHNCeVhaNn\\ndhbW5XTl9qWVdibW1IX3NWblUtV3B2dWphcVJ1UU1uOGstcVNHTzJRVDN0WmVsdFhtRk9j\\nIiwib3JpZ2luIjoiaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldiIsImNyb3NzT3JpZ2luIj\\npmYWxzZX0AAAAA\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-13T15:00:00Z\"\n    },\n    {\n      \"member\": \"mbr-9a7e6d5c-4b3a-4f2e-8d1c-0b9a8f7e6d5c\",\n      \"role\": \"owner\",\n      \"by\": \"mbr-9a7e6d5c-4b3a-4f2e-8d1c-0b9a8f7e6d5c\",\n      \"previous\": \"sha256:ef0dd08b20b08a0b64755f4b65a0e93894523169349241b12e2957c1eb79693f\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgLNaARS\\nKe70UNuso/rtPyEJuLpUL6NlGXhInTCXqqkG8AAAAEc3NoOgAAAAx0aW1iZXItZ3JhbnQA\\nAAAAAAAABnNoYTUxMgAAAGcAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAABA6U\\n5TsT8vGaiIE4cscaqGcG1tGFruEi1sU23Bpc60WVn2kGr3xsAVyVLtTMtx/ltBtgIT8gwn\\nI2tgNi1Do5fTCgEAAAAH\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-13T16:00:00Z\"\n    }\n  ]\n}\n",
        ),
    ],
};
