// Written by `weir schema gen` from version 4 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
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
///An event's digest: `sha256:` and the lowercase hex of its entry's leaf in the ledger's tree, which every copy of the ledger computes alike: a key event's, a role event's, a setting of plain keys', or a local domain's first entry's.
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
///A member's first key in the account's ledger, which the ledger's object writes at the member's first visit to the account, where it holds no key of theirs, and no client pushes: the member, the passkey's credential, its key in OpenSSH's form, when the sign-in of the visit was made, the passkey's own signature, and when it was written. The passkey stands for the member in another of their ledgers, and its signature is in `timber-key`, over a message of the domain's digest and the member, so every copy checks it again. It opens the member's chain of key events.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v4.FirstKeySigned")]
pub struct FirstKeySigned {
    ///When the first key was written.
    pub at: ::std::string::String,
    ///The passkey's credential id.
    pub credential: Credential,
    ///The passkey's public key in OpenSSH's form, its application the relying party that made it.
    pub key: PasskeyKey,
    ///The member whose first key it is, who asked for it.
    pub member: Member,
    ///The passkey's signature at the visit: an `sshsig` in `timber-key` by the event's key over the lines `timber-key/1`, `first-key`, the domain's digest and the member, which is the key's proof.
    pub signature: Sshsig,
    ///When the member's sign-in of the visit was made.
    #[serde(rename = "signedIn")]
    pub signed_in: ::std::string::String,
}
///A local trust domain's first entry, which `timber init` writes in the domain's own ledger and no account's ledger takes: the owner's key, a security key or a plain SSH key, that key's own signature, and when it was written. Its leaf is the domain's digest, which a policy pins, and its owner's id, since a local domain holds one person. The signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v4.LocalDomainMade")]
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
#[event(name = "v4.LocalOwnerKeyRegistered")]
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
#[event(name = "v4.LocalOwnerKeyRevoked")]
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
#[event(name = "v4.MemberKeyRegistered")]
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
#[event(name = "v4.MemberKeyRevoked")]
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
#[event(name = "v4.PlainKeyPolicyChanged")]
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
///A member's role granted in the account's ledger, in place of the one they hold or as their first, which the ledger's object writes at the asking of a member whose role in the ledger grants roles, after it checks the entry, and no client pushes: the member, the role, the member who signed it, the digest of the member's previous role event, absent where the ledger held no role event of the member, the signer's signature, and when it was written. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v4.RoleGranted")]
pub struct RoleGranted {
    ///When the grant was written.
    pub at: ::std::string::String,
    ///The member who granted it, who signed it: a member whose role in the ledger grants roles.
    pub by: Member,
    ///The member whose role it gives.
    pub member: Member,
    ///The digest of the member's previous role event, the leaf of its entry: the place in the member's chain of role events the entry was signed for. It is absent where the ledger held no role event of the member before this one, so that the grant is their first.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub previous: ::std::option::Option<Digest>,
    ///The role it gives the member, by its slug.
    pub role: Role,
    ///The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `role-granted`, the domain's digest, the member, the role, `previous` or an empty line for the member's first role event, and `by`.
    pub signature: Sshsig,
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
impl ::livestore_schema::SchemaType for Member {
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
impl ::livestore_schema::SchemaType for Role {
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
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 4,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 4's events share: an event's digest, an armored `sshsig`, a member, a role and a passkey's credential, as version 1 defines them; the size of the ledger a signer read, as version 2 defines it; and a person's key, a member's or a local domain's owner's, `person_key`, which may be a plain `ssh-ed25519` key, in the form version 3 gives a host's key, beside a security key's and a passkey's. A signed first key's key is a passkey's alone, `passkey_key`, in the form version 1 gives a person's key, so no plain SSH key is one. No event of an account's setting of plain keys or of a member's key holds an example: each carries a signature that a touch makes, in any entry that the cloud writes, and a key in software that marks its signature as a touch's would sign one with no person present. The text of each message that they sign is committed beside its builder's tests. A local domain's three events hold examples, which plain keys sign. Those examples are of one local domain, `sha256:df07d0b44ff5493e768fb1e7a2dc265ba6aac9b919899a4aef7de7fef0b0b12d`, the leaf of its first entry and its owner's id, whose owner holds two plain keys: the first key makes the domain and signs the second key's registration, and the second signs the first's revocation, in that order, as entries 1, 2 and 3 of the domain's ledger. Each entry's leaf hashes the client `timber-ledger-local` and the session `60d83547-2b8f-4c40-80ca-3241b8eae193`. Each signature is over its message in the namespace `timber-key`, which is version 2's of the event of its name, built from the event's fields and the domain's digest, by keys that `ssh-keygen` made and signed with, whose private halves were not kept. A signed first key's examples are of the account's domain, `sha256:b79633cacba3e9fba12465963784d2b9013a8d95c14ab79dc3334b3b556ba6ef`, version 1's examples' domain, and of two members new to it, each first key a passkey of `app.boomdrive.dev` made in software, whose private half was not kept, which signs the `first-key` message of the domain's digest and its member in `timber-key` as a browser's WebAuthn assertion signs, at `https://app.boomdrive.dev` with the person present and verified; OpenSSH 10.6p1's `ssh-keygen -Y check-novalidate -n timber-key` accepted each signature over its message when they were committed. A role's grant's examples are of that domain too, each signed over its `role-granted` message in the namespace `timber-grant` by its owner's passkey, made in software in the same way, whose private half was not kept: the first is version 1's example, whose fields and message version 4 keeps, and the second names no previous role event and has an empty line in its place; OpenSSH 10.6p1's `ssh-keygen -Y check-novalidate -n timber-grant` accepted the second's signature over its message when it was committed.\",\n  \"$defs\": {\n    \"digest\": {\n      \"description\": \"An event's digest: `sha256:` and the lowercase hex of its entry's leaf in the ledger's tree, which every copy of the ledger computes alike: a key event's, a role event's, a setting of plain keys', or a local domain's first entry's.\",\n      \"type\": \"string\",\n      \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n    },\n    \"sshsig\": {\n      \"description\": \"A person's signature: an armored `sshsig`, as `ssh-keygen -Y sign` writes it, each line of base64 at most 76 characters, at most 4,096 characters in all.\",\n      \"type\": \"string\",\n      \"maxLength\": 4096,\n      \"pattern\": \"^-----BEGIN SSH SIGNATURE-----\\n(?:[A-Za-z0-9+/=]{1,76}\\n)+-----END SSH SIGNATURE-----\\n?$\"\n    },\n    \"size\": {\n      \"description\": \"The size of the ledger that a signer read: the number of its last entry, at least 1.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"member\": {\n      \"description\": \"A member, by the id the cloud minted for them: mbr- and a UUID in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^mbr-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$\"\n    },\n    \"role\": {\n      \"description\": \"A role, by its slug as the roles' definition names it: a lowercase letter and then up to 47 lowercase letters, digits or hyphens. The ledger's object takes only a role that the definition holds.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[a-z][a-z0-9-]{0,47}$\"\n    },\n    \"credential\": {\n      \"description\": \"A passkey's credential id in base64url with no padding: 1 to 1364 characters, the most that WebAuthn's 1,023 bytes give.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 1364,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    },\n    \"passkey_key\": {\n      \"description\": \"A passkey's key as OpenSSH writes it: `sk-ecdsa-sha2-nistp256@openssh.com` or `sk-ssh-ed25519@openssh.com`, a space, and the base64 of its blob, with no comment.\",\n      \"type\": \"string\",\n      \"pattern\": \"^(sk-ecdsa-sha2-nistp256|sk-ssh-ed25519)@openssh\\\\.com [A-Za-z0-9+/]+={0,2}$\"\n    },\n    \"person_key\": {\n      \"description\": \"A person's key, a member's or a local domain's owner's, as OpenSSH writes it, with no comment: a security key's or a passkey's, `sk-ecdsa-sha2-nistp256@openssh.com` or `sk-ssh-ed25519@openssh.com`, a space and the base64 of its blob; or a plain SSH key's, `ssh-ed25519`, a space, and the base64 of the key type and the key's 32 bytes.\",\n      \"type\": \"string\",\n      \"pattern\": \"^((sk-ecdsa-sha2-nistp256|sk-ssh-ed25519)@openssh\\\\.com [A-Za-z0-9+/]+={0,2}|ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI[A-Za-z0-9+/]{43})$\"\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "FirstKeySigned",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A first key signed at a visit\",\n  \"description\": \"A member's first key in the account's ledger, which the ledger's object writes at the member's first visit to the account, where it holds no key of theirs, and no client pushes: the member, the passkey's credential, its key in OpenSSH's form, when the sign-in of the visit was made, the passkey's own signature, and when it was written. The passkey stands for the member in another of their ledgers, and its signature is in `timber-key`, over a message of the domain's digest and the member, so every copy checks it again. It opens the member's chain of key events.\",\n  \"x-permission\": \"boomdrive.read\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"member\",\n    \"credential\",\n    \"key\",\n    \"signedIn\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"member\": {\n      \"description\": \"The member whose first key it is, who asked for it.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"credential\": {\n      \"description\": \"The passkey's credential id.\",\n      \"$ref\": \"shared.schema.json#/$defs/credential\"\n    },\n    \"key\": {\n      \"description\": \"The passkey's public key in OpenSSH's form, its application the relying party that made it.\",\n      \"$ref\": \"shared.schema.json#/$defs/passkey_key\"\n    },\n    \"signedIn\": {\n      \"description\": \"When the member's sign-in of the visit was made.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"signature\": {\n      \"description\": \"The passkey's signature at the visit: an `sshsig` in `timber-key` by the event's key over the lines `timber-key/1`, `first-key`, the domain's digest and the member, which is the key's proof.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the first key was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"member\": \"mbr-2c4e6a8b-1d3f-4a5b-8c7d-9e0f1a2b3c4d\",\n      \"credential\": \"FOuyfqjh0Yx0Oce6jKRkrA\",\n      \"key\": \"sk-ecdsa-sha2-nistp256@openssh.com AAAAInNrLWVjZHNhLXNoYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAAAIbmlzdHAyNTYAAABBBEPylJdOgbUmzYZfjBG1YFo7m1W3qQV174rH2MvhXBem6APaIeojNSWG/G1ENLfuzefoxIqaFZ6ANPFX0kQgjlgAAAARYXBwLmJvb21kcml2ZS5kZXY=\",\n      \"signedIn\": \"2026-12-12T11:02:00Z\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEQ/KUl06BtSbNhl+MEbVgWjubVbepBXXvisfYy+FcF6boA9oh\\n6iM1JYb8bUQ0t+7N5+jEipoVnoA08VfSRCCOWAAAABFhcHAuYm9vbWRyaXZlLmRldgAAAA\\np0aW1iZXIta2V5AAAAAAAAAAZzaGE1MTIAAAGMAAAAK3dlYmF1dGhuLXNrLWVjZHNhLXNo\\nYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAABIAAAAIH67TgVWJtwfEF7wyBbYWk++3C+2GX\\nKWWkg42myVFHdNAAAAIG2qvYWclV3NYEs5In3IU84nwOhd6NUX9+G9bbej5sovBQAAAAAA\\nAAAZaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldgAAAOd7InR5cGUiOiJ3ZWJhdXRobi5nZX\\nQiLCJjaGFsbGVuZ2UiOiJVMU5JVTBsSEFBQUFDblJwYldKbGNpMXJaWGtBQUFBQUFBQUFC\\nbk5vWVRVeE1nQUFBRUFJN0FyWjJITUxTVHl1aDlqb3hCVWNRZGFQXzM0NTliNnZXUmY5bG\\nJ3TTNrTzVyQVNhR0ZkTVhoQ01KdUZrcXE0VTZFYXJPRkF3SlgzZHVkQlg3MExHIiwib3Jp\\nZ2luIjoiaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldiIsImNyb3NzT3JpZ2luIjpmYWxzZX\\n0AAAAA\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-12T11:05:00Z\"\n    },\n    {\n      \"member\": \"mbr-7b5d3f1e-9c8a-4b6d-a2e4-6f8091a2b3c4\",\n      \"credential\": \"lAPm5pYjJl41feeiYagIqw\",\n      \"key\": \"sk-ecdsa-sha2-nistp256@openssh.com AAAAInNrLWVjZHNhLXNoYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAAAIbmlzdHAyNTYAAABBBAa3xl4Wm0icXRtqjEV9tPRvXH1A/lzMo1qCtwudgmsBR9oneg4znougSRrXfZYv4NHPulaPtuRrZqUjsk5Ebu0AAAARYXBwLmJvb21kcml2ZS5kZXY=\",\n      \"signedIn\": \"2026-12-12T11:20:00Z\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEBrfGXhabSJxdG2qMRX209G9cfUD+XMyjWoK3C52CawFH2id6\\nDjOei6BJGtd9li/g0c+6Vo+25GtmpSOyTkRu7QAAABFhcHAuYm9vbWRyaXZlLmRldgAAAA\\np0aW1iZXIta2V5AAAAAAAAAAZzaGE1MTIAAAGNAAAAK3dlYmF1dGhuLXNrLWVjZHNhLXNo\\nYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAABJAAAAICDHqE15WgRKFkSgkEJn0I3y3DTczx\\npJtKVtJypC/dpfAAAAIQDZ21yRhYnPS5SOAUjHmsAbfaI/fBYagXx2n+I7ZZSwOwUAAAAA\\nAAAAGWh0dHBzOi8vYXBwLmJvb21kcml2ZS5kZXYAAADneyJ0eXBlIjoid2ViYXV0aG4uZ2\\nV0IiwiY2hhbGxlbmdlIjoiVTFOSVUwbEhBQUFBQ25ScGJXSmxjaTFyWlhrQUFBQUFBQUFB\\nQm5Ob1lUVXhNZ0FBQUVDeFZGTGpIdlVTSEZLNHY0dVN3b2RBMUJnZEZsZWxpaXlxaHpTU3\\npBNnR2UExoOG5RcU9JdnVHQWRPWVFXMElkZ1FVbWJsRWV0RG5EcnR4WE81R0hteiIsIm9y\\naWdpbiI6Imh0dHBzOi8vYXBwLmJvb21kcml2ZS5kZXYiLCJjcm9zc09yaWdpbiI6ZmFsc2\\nV9AAAAAA==\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-12T11:21:30Z\"\n    }\n  ]\n}\n",
        ),
        (
            "LocalDomainMade",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A local domain made\",\n  \"description\": \"A local trust domain's first entry, which `timber init` writes in the domain's own ledger and no account's ledger takes: the owner's key, a security key or a plain SSH key, that key's own signature, and when it was written. Its leaf is the domain's digest, which a policy pins, and its owner's id, since a local domain holds one person. The signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"timber.key\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"key\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"key\": {\n      \"description\": \"The owner's key in OpenSSH's form, a security key's or a plain SSH key's.\",\n      \"$ref\": \"shared.schema.json#/$defs/person_key\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by the key it names: an `sshsig` in `timber-key` over the lines `timber-key/1`, `domain-made`, the key and `at` as the entry writes it.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the first entry was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"key\": \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHGyhY5112culngFD4nlcbNlXaez/u/rObsO5tIZuwgV\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgcbKFjnXXZy6WeAUPieVxs2Vdp7\\nP+7+s5uw7m0hm7CBUAAAAKdGltYmVyLWtleQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gt\\nZWQyNTUxOQAAAEDDoRmZzLjIZVwfUVtxR+UuTgup+I1i0sR9ni6a4CIuTL0eqmGnc7Y7Vv\\nBloLmGp8PPa681dh5bosZhJ9a2BbsA\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-22T09:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "LocalOwnerKeyRegistered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A local owner's key registered\",\n  \"description\": \"A further key of a local trust domain's owner, which signs as the owner, in the domain's own ledger, and no account's ledger takes: the key in OpenSSH's form, a security key or a plain SSH key, the digest of the owner's previous key event, the head the signer read, a signature by a key that stands for the owner and the new key's own, and when it was written. Each signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"timber.key\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"key\",\n    \"previous\",\n    \"size\",\n    \"head\",\n    \"signature\",\n    \"possession\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"key\": {\n      \"description\": \"The new key in OpenSSH's form, a security key's or a plain SSH key's.\",\n      \"$ref\": \"shared.schema.json#/$defs/person_key\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the owner's previous key event, the leaf of its entry, the first entry's or a later one's: the place in the owner's chain the entry was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"size\": {\n      \"description\": \"The number of the last entry of the ledger that the signer read: the head the entry was signed at.\",\n      \"$ref\": \"shared.schema.json#/$defs/size\"\n    },\n    \"head\": {\n      \"description\": \"The digest of that entry, the leaf of the entry `size` numbers, so that an entry signed over a cut or another log shows.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for the owner: an `sshsig` in `timber-key` over the lines `timber-key/1`, `owner-registered`, the domain's digest, the key, `previous`, `size` and `head`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"possession\": {\n      \"description\": \"The new key's own signature, that the owner holds it: an `sshsig` in `timber-key` over the lines `timber-key/1`, `holds`, the domain's digest, which is the owner's id, and the key.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the registration was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"key\": \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIGmcpX8zETtHPBzbNJHqBdNzGJFI4rG5wcMrGZ89rQZY\",\n      \"previous\": \"sha256:df07d0b44ff5493e768fb1e7a2dc265ba6aac9b919899a4aef7de7fef0b0b12d\",\n      \"size\": 1,\n      \"head\": \"sha256:df07d0b44ff5493e768fb1e7a2dc265ba6aac9b919899a4aef7de7fef0b0b12d\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgcbKFjnXXZy6WeAUPieVxs2Vdp7\\nP+7+s5uw7m0hm7CBUAAAAKdGltYmVyLWtleQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gt\\nZWQyNTUxOQAAAEDmlLB4moL6kK4876lRQYvqkoN5T/DJS2xHoypCEbPTQ98eoy/ignjnpK\\nMmC0+C4+13G7fiqdCCJJ4lMhQpkGYK\\n-----END SSH SIGNATURE-----\\n\",\n      \"possession\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgaZylfzMRO0c8HNs0keoF03MYkU\\njisbnBwysZnz2tBlgAAAAKdGltYmVyLWtleQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gt\\nZWQyNTUxOQAAAECzpiCR6kMwKUuxYoqUJJH4HiaLjHegyl8WkUwrd7InOF/HZWirVeL6NM\\nNbnnppaWerN+/j6AjNiepZeQx3vjAC\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-22T09:01:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "LocalOwnerKeyRevoked",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A local owner's key revoked\",\n  \"description\": \"A key of a local trust domain's owner revoked in the domain's own ledger, which no account's ledger takes: the key, a security key or a plain SSH key, the digest of the owner's previous key event, the head the signer read, a signature by a key that stands for the owner, and when it was written. Any owner key may be revoked, the last among them and the key that signs. The signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"timber.key\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"key\",\n    \"previous\",\n    \"size\",\n    \"head\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"key\": {\n      \"description\": \"The revoked key in OpenSSH's form, a security key's or a plain SSH key's, as its registration or the first entry names it.\",\n      \"$ref\": \"shared.schema.json#/$defs/person_key\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the owner's previous key event, the leaf of its entry: the place in the owner's chain the entry was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"size\": {\n      \"description\": \"The number of the last entry of the ledger that the signer read: the head the entry was signed at.\",\n      \"$ref\": \"shared.schema.json#/$defs/size\"\n    },\n    \"head\": {\n      \"description\": \"The digest of that entry, the leaf of the entry `size` numbers, so that an entry signed over a cut or another log shows.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for the owner: an `sshsig` in `timber-key` over the lines `timber-key/1`, `owner-revoked`, the domain's digest, the key, `previous`, `size` and `head`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the revocation was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"key\": \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIHGyhY5112culngFD4nlcbNlXaez/u/rObsO5tIZuwgV\",\n      \"previous\": \"sha256:e0b6dccbac13b8f9f93a907810ec9d1f5e99e71e4ffe974c975d465df69769b0\",\n      \"size\": 2,\n      \"head\": \"sha256:e0b6dccbac13b8f9f93a907810ec9d1f5e99e71e4ffe974c975d465df69769b0\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgaZylfzMRO0c8HNs0keoF03MYkU\\njisbnBwysZnz2tBlgAAAAKdGltYmVyLWtleQAAAAAAAAAGc2hhNTEyAAAAUwAAAAtzc2gt\\nZWQyNTUxOQAAAEDk9qY4upiAx+6CXLVaOVofgabeL/R88kCmjYs/DotsSRXSfdo55GInRY\\nuKzTwOukMswmup2dwQOWAsPNgliK0B\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-22T11:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MemberKeyRegistered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A member's later key registered\",\n  \"description\": \"A member's later key in the account's ledger, which the ledger's object writes at the member's own asking, after it checks the entry, and no client pushes: the member, the key in OpenSSH's form, which may be a plain SSH key where the account allows them, the passkey's credential where the key is a passkey, the digest of the member's previous key event, a signature by a key that stands for the member and the new key's own, and when it was written. Each signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"boomdrive.read\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"member\",\n    \"key\",\n    \"previous\",\n    \"signature\",\n    \"possession\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"member\": {\n      \"description\": \"The member whose key it is, who asked for it.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"key\": {\n      \"description\": \"The new key in OpenSSH's form, a security key's, a passkey's or a plain SSH key's.\",\n      \"$ref\": \"shared.schema.json#/$defs/person_key\"\n    },\n    \"credential\": {\n      \"description\": \"The passkey's credential id, where the key is a passkey.\",\n      \"$ref\": \"shared.schema.json#/$defs/credential\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the member's previous key event, the leaf of its entry: the place in the member's chain the entry was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for the member: an `sshsig` in `timber-key` over the lines `timber-key/1`, `registered`, the domain's digest, the member, the key, the credential or an empty line, and `previous`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"possession\": {\n      \"description\": \"The new key's own signature, that its member holds it: an `sshsig` in `timber-key` over the lines `timber-key/1`, `holds`, the member and the key.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the registration was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  }\n}\n",
        ),
        (
            "MemberKeyRevoked",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A member's key revoked\",\n  \"description\": \"A member's key revoked in the account's ledger, which the ledger's object writes at the asking of the member or of a member who may revoke any member's key, after it checks the entry, and no client pushes: the member and the key, which may be a plain SSH key, the member who revoked it, the digest of the member's previous key event, the revoker's signature, and when it was written. The signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"boomdrive.read\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"member\",\n    \"key\",\n    \"by\",\n    \"previous\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"member\": {\n      \"description\": \"The member whose key it revokes.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"key\": {\n      \"description\": \"The revoked key in OpenSSH's form, as its registration names it.\",\n      \"$ref\": \"shared.schema.json#/$defs/person_key\"\n    },\n    \"by\": {\n      \"description\": \"The member who revoked it, who asked for it: the member themselves, or a member who may revoke any member's key.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the member's previous key event, the leaf of its entry: the place in the member's chain the entry was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for the revoker: an `sshsig` in `timber-key` over the lines `timber-key/1`, `revoked`, the domain's digest, the member, the key, `previous` and `by`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the revocation was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  }\n}\n",
        ),
        (
            "PlainKeyPolicyChanged",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"An account's plain SSH keys forbidden or allowed\",\n  \"description\": \"Whether the account takes a person's plain SSH key, set in the account's ledger, which the ledger's object writes at the asking of an owner, after it checks the entry, and no client pushes: the setting, the owner who signed it, the digest of the ledger's previous such entry but for the first, the owner's signature, by a key that a touch signs, and when it was written. The signature is in `timber-key`, over a message of the event's fields, so every copy checks it again. A reader applies this rule. A ledger that holds no such entry forbids persons' plain SSH keys. The setting is read at the entry where the head of the act's store entered the ledger, or at the ledger's head that the reader holds where none has, an entry of the ledger itself at its own place, and never by a time. Where it is `forbidden` there, no person's act that a plain SSH key signed counts for the account, so none that one signed after an entry that forbids them counts until an entry allows them. An act whose store's head entered the ledger before that entry still counts. A computer's keys, a host's and a machine's, are untouched. A local domain that joins an account that forbids them keeps its acts from before the join, which are checked against its own ledger, frozen at the head that its join names, and its owner's plain key counts for no act after the join.\",\n  \"x-permission\": \"boomdrive.keys.plain\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"setting\",\n    \"by\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"setting\": {\n      \"description\": \"Whether a person's plain SSH key signs for the account from this entry on: `forbidden` or `allowed`.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"forbidden\",\n        \"allowed\"\n      ]\n    },\n    \"by\": {\n      \"description\": \"The owner who signed it, who asked for it.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the ledger's previous such entry, the leaf of its entry, that the entry was signed after; absent in the ledger's first.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a security key or a passkey that stands for its signer: an `sshsig` in `timber-key` over the lines `timber-key/1`, `plain-keys`, the domain's digest, the setting, `previous` or an empty line, and `by`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the setting was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  }\n}\n",
        ),
        (
            "RoleGranted",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A role granted\",\n  \"description\": \"A member's role granted in the account's ledger, in place of the one they hold or as their first, which the ledger's object writes at the asking of a member whose role in the ledger grants roles, after it checks the entry, and no client pushes: the member, the role, the member who signed it, the digest of the member's previous role event, absent where the ledger held no role event of the member, the signer's signature, and when it was written. The signature is in `timber-grant`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"boomdrive.roles.grant\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"member\",\n    \"role\",\n    \"by\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"member\": {\n      \"description\": \"The member whose role it gives.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"role\": {\n      \"description\": \"The role it gives the member, by its slug.\",\n      \"$ref\": \"shared.schema.json#/$defs/role\"\n    },\n    \"by\": {\n      \"description\": \"The member who granted it, who signed it: a member whose role in the ledger grants roles.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the member's previous role event, the leaf of its entry: the place in the member's chain of role events the entry was signed for. It is absent where the ledger held no role event of the member before this one, so that the grant is their first.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for its signer: an `sshsig` in `timber-grant` over the lines `timber-grant/1`, `role-granted`, the domain's digest, the member, the role, `previous` or an empty line for the member's first role event, and `by`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the grant was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"role\": \"operator\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"previous\": \"sha256:a92e142112e5e189df790658e9a7094512b766a041e65d465a47225b52b6c42b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEy71QQ5uFXHFnWrSdDNw9uGAKK0lahPOOb6u0fTxPvfpq17X/\\nrl9n+dMYJ+SeaAGmU93/oMzLN2Ru1dAM3T7WbAAAABFhcHAuYm9vbWRyaXZlLmRldgAAAA\\nx0aW1iZXItZ3JhbnQAAAAAAAAABnNoYTUxMgAAAZAAAAArd2ViYXV0aG4tc2stZWNkc2Et\\nc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAEkAAAAgMxIE6EFTeYcFuje16gCSV43GIl\\nZzjrKoQhb+s6tGffIAAAAhALwNdzup7zyAtk3SGL4OM8nyZpKhe0an7ynDArL4/HXABQAA\\nAAcAAAAZaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldgAAAOp7InR5cGUiOiJ3ZWJhdXRobi\\n5nZXQiLCJjaGFsbGVuZ2UiOiJVMU5JVTBsSEFBQUFESFJwYldKbGNpMW5jbUZ1ZEFBQUFB\\nQUFBQUFHYzJoaE5URXlBQUFBUU5FSU5QNU43VHo0SmwyRWotWkgwTXUwNDd3UkhaZFhBdn\\nEwM3JZVjltR2NkbEVCMHNXa1BRMVZqNVZFZnBpMk0xUHJxZ21IVHpqOEhfVU05VTc2cXBF\\nIiwib3JpZ2luIjoiaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldiIsImNyb3NzT3JpZ2luIj\\npmYWxzZX0AAAAA\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-13T09:00:00Z\"\n    },\n    {\n      \"member\": \"mbr-1b3d5f7a-8c9e-4d2b-a6f4-0e1d2c3b4a59\",\n      \"role\": \"viewer\",\n      \"by\": \"mbr-5e8d7c6b-2a1f-4b3c-9d4e-7f6a5b4c3d2e\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEMOxwHaNQthQIn3WbC3+Bav8U8F0aJvE+/S5w6h2r8f2sjEbL\\np9O7aAnjrZ+kXt3jFJWHE8KD7s2rKMpPLjiU1QAAABFhcHAuYm9vbWRyaXZlLmRldgAAAA\\nx0aW1iZXItZ3JhbnQAAAAAAAAABnNoYTUxMgAAAZAAAAArd2ViYXV0aG4tc2stZWNkc2Et\\nc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQAAAEkAAAAgBRAXjv3uB+Fc88RaYX4Lkr37dD\\nHOOfSnlalsDNVXvYsAAAAhAI8cOrQnB411AVzxZ2z53hCeKR50vBVetQSenjbKhwa1BQAA\\nAAAAAAAZaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldgAAAOp7InR5cGUiOiJ3ZWJhdXRobi\\n5nZXQiLCJjaGFsbGVuZ2UiOiJVMU5JVTBsSEFBQUFESFJwYldKbGNpMW5jbUZ1ZEFBQUFB\\nQUFBQUFHYzJoaE5URXlBQUFBUUswa1ZNUVIzbXlDcGxPRmtuUnJXLWpoUndfeE90UkJsWG\\ndJajZneTJxN2lzMTJVMFkxQ2tld1ZtbVVvV29FbHd4WkdDOFhEMmwzdDVJYVRaWUVNeWdJ\\nIiwib3JpZ2luIjoiaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldiIsImNyb3NzT3JpZ2luIj\\npmYWxzZX0AAAAA\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-13T09:10:00Z\"\n    }\n  ]\n}\n",
        ),
    ],
};
