// Written by `weir schema gen` from version 2 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///An event's digest: `sha256:` and the lowercase hex of its entry's leaf in the ledger's tree, which every copy of the ledger computes alike: a key event's, or the domain's first entry's.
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
///A local trust domain's first entry, which `timber init` writes in the domain's own ledger and no account's ledger takes: the owner's security key, that key's own signature, and when it was written. Its leaf is the domain's digest, which a policy pins, and its owner's id, since a local domain holds one person. The signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v2.LocalDomainMade")]
#[serde(deny_unknown_fields)]
pub struct LocalDomainMade {
    ///When the first entry was written.
    pub at: ::std::string::String,
    ///The owner's security key in OpenSSH's form.
    pub key: PersonKey,
    ///The entry, signed by the key it names: an `sshsig` in `timber-key` over the lines `timber-key/1`, `domain-made`, the key and `at` as the entry writes it.
    pub signature: Sshsig,
}
///A further key of a local trust domain's owner, which signs as the owner, in the domain's own ledger, and no account's ledger takes: the key in OpenSSH's form, the digest of the owner's previous key event, the head the signer read, a signature by a key that stands for the owner and the new key's own, and when it was written. Each signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v2.LocalOwnerKeyRegistered")]
#[serde(deny_unknown_fields)]
pub struct LocalOwnerKeyRegistered {
    ///When the registration was written.
    pub at: ::std::string::String,
    ///The digest of that entry, the leaf of the entry `size` numbers, so that an entry signed over a cut or another log shows.
    pub head: Digest,
    ///The new key in OpenSSH's form, a security key's.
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
///A key of a local trust domain's owner revoked in the domain's own ledger, which no account's ledger takes: the key, the digest of the owner's previous key event, the head the signer read, a signature by a key that stands for the owner, and when it was written. Any owner key may be revoked, the last among them and the key that signs. The signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v2.LocalOwnerKeyRevoked")]
#[serde(deny_unknown_fields)]
pub struct LocalOwnerKeyRevoked {
    ///When the revocation was written.
    pub at: ::std::string::String,
    ///The digest of that entry, the leaf of the entry `size` numbers, so that an entry signed over a cut or another log shows.
    pub head: Digest,
    ///The revoked key in OpenSSH's form, as its registration names it.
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
#[event(name = "v2.MachineKeyRegistered")]
#[serde(deny_unknown_fields)]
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
#[event(name = "v2.MachineKeyRevoked")]
#[serde(deny_unknown_fields)]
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
impl ::livestore_schema::SchemaType for Digest {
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
impl ::livestore_schema::SchemaType for PersonKey {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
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
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 2,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 2's events share: a person's key in OpenSSH's form, an armored `sshsig` and an event's digest, as version 1 defines them, of a local owner's key events and a machine's; and a machine's name, its key in OpenSSH's form, a key's ARN in AWS KMS, the size of the ledger a signer read and a machine key event's signer, of a machine's key events. The examples are of two domains. The account's is `sha256:b79633cacba3e9fba12465963784d2b9013a8d95c14ab79dc3334b3b556ba6ef`, version 1's examples' domain, whose member `mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b` signs the machine `deploy`'s first key and its revocation. The local one's is `sha256:7d790fc8ecaa0d13b912ddc24d72a01b551b67e70fc5cb1949b5d521fa632019`, the leaf of its first entry and its owner's id, whose owner signs the owner's second key, `deploy`'s later key in AWS KMS, and the revocations of the owner's two keys. Each signature is over its message in the namespace `timber-key`, built from the event's fields and its domain's digest, by keys made in software and signed as a security key signs, whose private halves were not kept. The examples' ARN names AWS's documented example account.\",\n  \"$defs\": {\n    \"digest\": {\n      \"description\": \"An event's digest: `sha256:` and the lowercase hex of its entry's leaf in the ledger's tree, which every copy of the ledger computes alike: a key event's, or the domain's first entry's.\",\n      \"type\": \"string\",\n      \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n    },\n    \"person_key\": {\n      \"description\": \"A person's key as OpenSSH writes a security key's or a passkey's: `sk-ecdsa-sha2-nistp256@openssh.com` or `sk-ssh-ed25519@openssh.com`, a space, and the base64 of its blob, with no comment.\",\n      \"type\": \"string\",\n      \"pattern\": \"^(sk-ecdsa-sha2-nistp256|sk-ssh-ed25519)@openssh\\\\.com [A-Za-z0-9+/]+={0,2}$\"\n    },\n    \"sshsig\": {\n      \"description\": \"A person's signature: an armored `sshsig`, as `ssh-keygen -Y sign` writes it, each line of base64 at most 76 characters, at most 4,096 characters in all.\",\n      \"type\": \"string\",\n      \"maxLength\": 4096,\n      \"pattern\": \"^-----BEGIN SSH SIGNATURE-----\\n(?:[A-Za-z0-9+/=]{1,76}\\n)+-----END SSH SIGNATURE-----\\n?$\"\n    },\n    \"machine\": {\n      \"description\": \"A machine, by its name in its domain, as `timber keys add --machine` takes it: a lowercase letter, then up to 62 lowercase letters, digits and hyphens.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[a-z][a-z0-9-]{0,62}$\"\n    },\n    \"machine_key\": {\n      \"description\": \"A machine's key as OpenSSH writes it: `ssh-ed25519`, a space, and the base64 of the key type and the key's 32 bytes; or `ecdsa-sha2-nistp256`, a space, and the base64 of the key type, the curve and the key's uncompressed point.\",\n      \"type\": \"string\",\n      \"pattern\": \"^(ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI[A-Za-z0-9+/]{43}|ecdsa-sha2-nistp256 AAAAE2VjZHNhLXNoYTItbmlzdHAyNTYAAAAIbmlzdHAyNTYAAABBB[A-Za-z0-9+/]{85}[AEIMQUYcgkosw048]=)$\"\n    },\n    \"kms_key\": {\n      \"description\": \"A key in AWS KMS, by its ARN: `arn:aws:kms:`, its region, its account's 12 digits, and `key/` and the key's id, a UUID or a multi-Region key's `mrk-` id, in lower case. An alias is refused.\",\n      \"type\": \"string\",\n      \"pattern\": \"^arn:aws:kms:[a-z]{2}(-[a-z]+)+-[0-9]+:[0-9]{12}:key/([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}|mrk-[0-9a-f]{32})$\"\n    },\n    \"size\": {\n      \"description\": \"The size of the ledger that a signer read: the number of its last entry, at least 1.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"signer\": {\n      \"description\": \"Who signed a machine's key event: in an account's ledger, a member, by the id the cloud minted for them, mbr- and a UUID in lower case; in a local domain's, its owner, by their id, the domain's digest, `sha256:` and 64 hexadecimal digits in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^(mbr-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}|sha256:[0-9a-f]{64})$\"\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "LocalDomainMade",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A local domain made\",\n  \"description\": \"A local trust domain's first entry, which `timber init` writes in the domain's own ledger and no account's ledger takes: the owner's security key, that key's own signature, and when it was written. Its leaf is the domain's digest, which a policy pins, and its owner's id, since a local domain holds one person. The signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"timber.key\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"key\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"key\": {\n      \"description\": \"The owner's security key in OpenSSH's form.\",\n      \"$ref\": \"shared.schema.json#/$defs/person_key\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by the key it names: an `sshsig` in `timber-key` over the lines `timber-key/1`, `domain-made`, the key and `at` as the entry writes it.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the first entry was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"key\": \"sk-ssh-ed25519@openssh.com AAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAIKNIkV1e7TsVsUzpCKDaK4hJQ6KgXNhmRj2by8SJ40yqAAAABHNzaDo=\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgo0iRXV\\n7tOxWxTOkIoNoriElDoqBc2GZGPZvLxInjTKoAAAAEc3NoOgAAAAp0aW1iZXIta2V5AAAA\\nAAAAAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQI5oCH\\nK5Wu3JhS3KNhWXiOISDkJht5qnHTkAhdYbUiA7peM63WCw5gT/fezMUlziFv+mGQzu+xbI\\ncOSu0Nx/lg8BAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-13T09:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "LocalOwnerKeyRegistered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A local owner's key registered\",\n  \"description\": \"A further key of a local trust domain's owner, which signs as the owner, in the domain's own ledger, and no account's ledger takes: the key in OpenSSH's form, the digest of the owner's previous key event, the head the signer read, a signature by a key that stands for the owner and the new key's own, and when it was written. Each signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"timber.key\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"key\",\n    \"previous\",\n    \"size\",\n    \"head\",\n    \"signature\",\n    \"possession\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"key\": {\n      \"description\": \"The new key in OpenSSH's form, a security key's.\",\n      \"$ref\": \"shared.schema.json#/$defs/person_key\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the owner's previous key event, the leaf of its entry, the first entry's or a later one's: the place in the owner's chain the entry was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"size\": {\n      \"description\": \"The number of the last entry of the ledger that the signer read: the head the entry was signed at.\",\n      \"$ref\": \"shared.schema.json#/$defs/size\"\n    },\n    \"head\": {\n      \"description\": \"The digest of that entry, the leaf of the entry `size` numbers, so that an entry signed over a cut or another log shows.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for the owner: an `sshsig` in `timber-key` over the lines `timber-key/1`, `owner-registered`, the domain's digest, the key, `previous`, `size` and `head`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"possession\": {\n      \"description\": \"The new key's own signature, that the owner holds it: an `sshsig` in `timber-key` over the lines `timber-key/1`, `holds`, the domain's digest, which is the owner's id, and the key.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the registration was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"key\": \"sk-ecdsa-sha2-nistp256@openssh.com AAAAInNrLWVjZHNhLXNoYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAAAIbmlzdHAyNTYAAABBBMrAuk393OF69o5E2xXTafCF/MH4NpMvR+g/eueJk/KwAAIRQss0u5v6y+pBFYQ8JG4A8mM/Ycu7yrCPBhH2RvwAAAAEc3NoOg==\",\n      \"previous\": \"sha256:7d790fc8ecaa0d13b912ddc24d72a01b551b67e70fc5cb1949b5d521fa632019\",\n      \"size\": 1,\n      \"head\": \"sha256:7d790fc8ecaa0d13b912ddc24d72a01b551b67e70fc5cb1949b5d521fa632019\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgo0iRXV\\n7tOxWxTOkIoNoriElDoqBc2GZGPZvLxInjTKoAAAAEc3NoOgAAAAp0aW1iZXIta2V5AAAA\\nAAAAAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQAxpKA\\nyz1lPUkQa/oXExc8aFhDvlhsUxE24SF0K2q+qZxZz4qkigk3ozP7qmodiM8XedHYqtY9Wk\\nmFJfUh+lXw4BAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"possession\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAH8AAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEysC6Tf3c4Xr2jkTbFdNp8IX8wfg2ky9H6D9654mT8rAAAhFC\\nyzS7m/rL6kEVhDwkbgDyYz9hy7vKsI8GEfZG/AAAAARzc2g6AAAACnRpbWJlci1rZXkAAA\\nAAAAAABnNoYTUxMgAAAHkAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNv\\nbQAAAEoAAAAhALRRXJCjgltmjaIZONjN4Z+a8ZcTN/ag0+VwLA6YtCsLAAAAIQDkruzbbi\\nNncSknhtwiWwlGCFVAo6Vuf3pzKGjqTpJHgQEAAAAB\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-13T09:01:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "LocalOwnerKeyRevoked",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A local owner's key revoked\",\n  \"description\": \"A key of a local trust domain's owner revoked in the domain's own ledger, which no account's ledger takes: the key, the digest of the owner's previous key event, the head the signer read, a signature by a key that stands for the owner, and when it was written. Any owner key may be revoked, the last among them and the key that signs. The signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"timber.key\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"key\",\n    \"previous\",\n    \"size\",\n    \"head\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"key\": {\n      \"description\": \"The revoked key in OpenSSH's form, as its registration names it.\",\n      \"$ref\": \"shared.schema.json#/$defs/person_key\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the owner's previous key event, the leaf of its entry: the place in the owner's chain the entry was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"size\": {\n      \"description\": \"The number of the last entry of the ledger that the signer read: the head the entry was signed at.\",\n      \"$ref\": \"shared.schema.json#/$defs/size\"\n    },\n    \"head\": {\n      \"description\": \"The digest of that entry, the leaf of the entry `size` numbers, so that an entry signed over a cut or another log shows.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for the owner: an `sshsig` in `timber-key` over the lines `timber-key/1`, `owner-revoked`, the domain's digest, the key, `previous`, `size` and `head`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the revocation was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"key\": \"sk-ecdsa-sha2-nistp256@openssh.com AAAAInNrLWVjZHNhLXNoYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAAAIbmlzdHAyNTYAAABBBMrAuk393OF69o5E2xXTafCF/MH4NpMvR+g/eueJk/KwAAIRQss0u5v6y+pBFYQ8JG4A8mM/Ycu7yrCPBhH2RvwAAAAEc3NoOg==\",\n      \"previous\": \"sha256:32b40367cf25d00a228b06896dd13ba3451b7d48f37ee1a8fe786c82137be7a9\",\n      \"size\": 5,\n      \"head\": \"sha256:2184c3a9cbca3ce18a89e7d77c53b718195cdb3adfd5cf0940569bd41ccbf473\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgo0iRXV\\n7tOxWxTOkIoNoriElDoqBc2GZGPZvLxInjTKoAAAAEc3NoOgAAAAp0aW1iZXIta2V5AAAA\\nAAAAAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQMDEsA\\np51Bc9PNNg81rzBj+r2qhT/niUalecXHdgkZ3MAUNe1olEPVj3F7nw/P/5cYwT+aGH0uE5\\n1Tdzzzw36QUBAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-13T11:30:00Z\"\n    },\n    {\n      \"key\": \"sk-ssh-ed25519@openssh.com AAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAIKNIkV1e7TsVsUzpCKDaK4hJQ6KgXNhmRj2by8SJ40yqAAAABHNzaDo=\",\n      \"previous\": \"sha256:48a4908ba81dcbf1d1a49ece80da9fc62e7f2e0d61bc8602eb313e60775c4483\",\n      \"size\": 6,\n      \"head\": \"sha256:48a4908ba81dcbf1d1a49ece80da9fc62e7f2e0d61bc8602eb313e60775c4483\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgo0iRXV\\n7tOxWxTOkIoNoriElDoqBc2GZGPZvLxInjTKoAAAAEc3NoOgAAAAp0aW1iZXIta2V5AAAA\\nAAAAAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQCS670\\nJ4/eAoiQQcZZtrDN+X+i9ueDNQsMYWe/epSb+bTODo6/VGjyNBCmNOWEn2Ao2nNQDbPKmj\\nOR6nrjJt0wABAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-13T11:45:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MachineKeyRegistered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A machine's key registered\",\n  \"description\": \"A machine's signing key in a ledger, signed by an owner: in an account's ledger, which the ledger's object writes after it checks the entry that a host of its Account carries, and no client pushes, or in a local domain's. It holds the machine by its name, its key in OpenSSH's form, the ARN of the key in AWS KMS for a KMS key, the digest of the machine's previous key event but for its first, the head the signer read, the signer, their signature, and when it was written. The signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"boomdrive.machines.keys\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"machine\",\n    \"key\",\n    \"size\",\n    \"head\",\n    \"by\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"machine\": {\n      \"description\": \"The machine whose key it is, by its name in its domain.\",\n      \"$ref\": \"shared.schema.json#/$defs/machine\"\n    },\n    \"key\": {\n      \"description\": \"The machine's key in OpenSSH's form: an `ssh-ed25519` key, or an `ecdsa-sha2-nistp256` key in AWS KMS.\",\n      \"$ref\": \"shared.schema.json#/$defs/machine_key\"\n    },\n    \"kms\": {\n      \"description\": \"The ARN of the key in AWS KMS, given for an `ecdsa-sha2-nistp256` key alone.\",\n      \"$ref\": \"shared.schema.json#/$defs/kms_key\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the machine's previous key event, the leaf of its entry; absent from the machine's first registration, whose leaf is the machine's id.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"size\": {\n      \"description\": \"The number of the last entry of the ledger that the signer read: the head the entry was signed at.\",\n      \"$ref\": \"shared.schema.json#/$defs/size\"\n    },\n    \"head\": {\n      \"description\": \"The digest of that entry, the leaf of the entry `size` numbers, so that an entry signed over a cut or another log shows.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"by\": {\n      \"description\": \"The owner who signed it, its maker.\",\n      \"$ref\": \"shared.schema.json#/$defs/signer\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for the signer: an `sshsig` in `timber-key` over the lines `timber-key/1`, `machine-registered`, the domain's digest, the machine, the key, `kms` or an empty line, `previous` or an empty line, `size`, `head` and `by`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the registration was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"machine\": \"deploy\",\n      \"key\": \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIJOaYse+GRobiK8Gxe8sltbtDNxteP9+c9+Qm1R24qps\",\n      \"size\": 12,\n      \"head\": \"sha256:ff176bb6f699145f6da33ae09637120764bfdb8098fd7c32cd290aa4ec1cfb35\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAH8AAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEbV9XxObRuuuaDXHKWnO0ekP1jWn7LrZZQWugyKxMnjybtnZ+\\nUMgH8qsQLVwi3XOcizBdxqmdAXcP0u0fOOkJ2gAAAARzc2g6AAAACnRpbWJlci1rZXkAAA\\nAAAAAABnNoYTUxMgAAAHcAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNv\\nbQAAAEgAAAAgeEnw+7xzDo7ym3mt1PE6Xt3+xg701RPTIIRXVlzo/igAAAAgEHCKbti4GD\\newXoUIBg9od/6Lyo15qaXeibMxUQq86wYBAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-13T10:00:00Z\"\n    },\n    {\n      \"machine\": \"deploy\",\n      \"key\": \"ecdsa-sha2-nistp256 AAAAE2VjZHNhLXNoYTItbmlzdHAyNTYAAAAIbmlzdHAyNTYAAABBBDL5xYb2d6zw0ghoTkKIDNTAkGEjZUWzeVDD5WtIRSDInRrck13jDr1H6a1sroRRX6FaoUn4lfRv9NcvLcS8a1Q=\",\n      \"kms\": \"arn:aws:kms:us-east-1:111122223333:key/3dae7bc2-4818-d232-2cf7-dce07897a47e\",\n      \"previous\": \"sha256:1413cd9dbc5be15817e58fedc588db72a439a9da0812e50857c146eab4c869b6\",\n      \"size\": 4,\n      \"head\": \"sha256:7fb5116d48cdb73d6a4d974e41da7862979954faf1b3e1978cece3e1be6eb12d\",\n      \"by\": \"sha256:7d790fc8ecaa0d13b912ddc24d72a01b551b67e70fc5cb1949b5d521fa632019\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAH8AAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEysC6Tf3c4Xr2jkTbFdNp8IX8wfg2ky9H6D9654mT8rAAAhFC\\nyzS7m/rL6kEVhDwkbgDyYz9hy7vKsI8GEfZG/AAAAARzc2g6AAAACnRpbWJlci1rZXkAAA\\nAAAAAABnNoYTUxMgAAAHgAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNv\\nbQAAAEkAAAAhANuWJWcWXiut4H7UhAiWaB/BGcKE1SYQBiA+OhuQqReKAAAAIHxf+nIgK/\\nEEZKhBuB3Ab9saLUl85NmfWhAo/aEJFXkGAQAAAAE=\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-13T10:30:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MachineKeyRevoked",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A machine's key revoked\",\n  \"description\": \"A machine's signing key revoked in a ledger, signed by an owner: in an account's ledger, which the ledger's object writes after it checks the entry that a host of its Account carries, and no client pushes, or in a local domain's. It holds the machine by its name, the key, the digest of the machine's previous key event, the head the signer read, the signer, their signature, and when it was written. The signature is in `timber-key`, over a message of the event's fields, so every copy checks it again.\",\n  \"x-permission\": \"boomdrive.machines.keys\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"machine\",\n    \"key\",\n    \"previous\",\n    \"size\",\n    \"head\",\n    \"by\",\n    \"signature\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"machine\": {\n      \"description\": \"The machine whose key it revokes, by its name in its domain.\",\n      \"$ref\": \"shared.schema.json#/$defs/machine\"\n    },\n    \"key\": {\n      \"description\": \"The revoked key in OpenSSH's form, as its registration names it.\",\n      \"$ref\": \"shared.schema.json#/$defs/machine_key\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the machine's previous key event, the leaf of its entry: the place in the machine's chain the entry was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"size\": {\n      \"description\": \"The number of the last entry of the ledger that the signer read: the head the entry was signed at.\",\n      \"$ref\": \"shared.schema.json#/$defs/size\"\n    },\n    \"head\": {\n      \"description\": \"The digest of that entry, the leaf of the entry `size` numbers, so that an entry signed over a cut or another log shows.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"by\": {\n      \"description\": \"The owner who signed it, its maker.\",\n      \"$ref\": \"shared.schema.json#/$defs/signer\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for the signer: an `sshsig` in `timber-key` over the lines `timber-key/1`, `machine-revoked`, the domain's digest, the machine, the key, `previous`, `size`, `head` and `by`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"at\": {\n      \"description\": \"When the revocation was written.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  },\n  \"examples\": [\n    {\n      \"machine\": \"deploy\",\n      \"key\": \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIJOaYse+GRobiK8Gxe8sltbtDNxteP9+c9+Qm1R24qps\",\n      \"previous\": \"sha256:d46b820fcfe2c8e59156409ad636d3e21a10eb239a2aee2f6c12362e8b5bd9c2\",\n      \"size\": 15,\n      \"head\": \"sha256:e19f46d0a92076d2de64fce9a9217a2f90f186f0730d491eab14c6efdad53e49\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAH8AAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEbV9XxObRuuuaDXHKWnO0ekP1jWn7LrZZQWugyKxMnjybtnZ+\\nUMgH8qsQLVwi3XOcizBdxqmdAXcP0u0fOOkJ2gAAAARzc2g6AAAACnRpbWJlci1rZXkAAA\\nAAAAAABnNoYTUxMgAAAHgAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNv\\nbQAAAEkAAAAgVI8Ss1qVO9OF1yxvKZ0VenA68XrTZO3tJ4Srdl7aouYAAAAhAOoojXwfa4\\n4Buvnh8BLktpi65j8dbbZMVhOgMIvDrUoVAQAAAAE=\\n-----END SSH SIGNATURE-----\\n\",\n      \"at\": \"2026-12-13T11:00:00Z\"\n    }\n  ]\n}\n",
        ),
    ],
};
