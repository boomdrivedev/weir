// Written by `weir schema gen` from version 1 of the schema of calls. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///The host attached, its account and the account's drives.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct AttachAnswer {
    ///The account's id.
    pub account: ::std::string::String,
    ///Each drive of the account, in the order the account made them.
    pub drives: ::std::vec::Vec<AttachAnswerDrivesItem>,
    ///The host's id: hst- and the first 32 hex digits of the SHA-256 digest of its key's bytes.
    pub host: ::std::string::String,
}
///A drive of the account, by its id and its name.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct AttachAnswerDrivesItem {
    ///The drive's id.
    pub id: ::std::string::String,
    ///The drive's name, left out once its text is erased.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
}
///A host attaches to the account its code names.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct AttachRequest {
    ///The host's Ed25519 public key, 32 bytes in base64url without padding.
    pub key: ::std::string::String,
    ///The name of the host's machine.
    pub machine: ::std::string::String,
    ///The key's Ed25519 signature, 64 bytes in base64url without padding, over the attach's context.
    pub signature: ::std::string::String,
}
///When a token ends, in RFC 3339.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct ExpiresAt(pub ::std::string::String);
impl ::std::ops::Deref for ExpiresAt {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ExpiresAt> for ::std::string::String {
    fn from(value: ExpiresAt) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for ExpiresAt {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A forge token for one repository, and when it ends, as the forge gives it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ForgeTokenAnswer {
    pub expires_at: ExpiresAt,
    pub repository: Repository,
    ///The forge token, a secret.
    pub token: ::std::string::String,
}
///A tool asks for a forge token of one repository.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ForgeTokenRequest {
    pub repository: Repository,
}
///A call refused, naming its check.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Refusal {
    ///The check that refused the call.
    pub refused: RefusalRefused,
    ///One sentence a person reads.
    pub words: ::std::string::String,
}
///The check that refused the call.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum RefusalRefused {
    #[serde(rename = "body")]
    Body,
    #[serde(rename = "code")]
    Code,
    #[serde(rename = "signature")]
    Signature,
    #[serde(rename = "key")]
    Key,
    #[serde(rename = "lapsed")]
    Lapsed,
    #[serde(rename = "taken")]
    Taken,
    #[serde(rename = "another-account")]
    AnotherAccount,
    #[serde(rename = "statement")]
    Statement,
    #[serde(rename = "store")]
    Store,
    #[serde(rename = "unregistered")]
    Unregistered,
    #[serde(rename = "not-installed")]
    NotInstalled,
    #[serde(rename = "forge-failed")]
    ForgeFailed,
}
///A repository's address, owner/name.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Repository(pub ::std::string::String);
impl ::std::ops::Deref for Repository {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Repository> for ::std::string::String {
    fn from(value: Repository) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Repository {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A sync token for one store, and when it ends.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct SyncTokenAnswer {
    pub expires_at: ExpiresAt,
    ///The store's id.
    pub store: ::std::string::String,
    ///The sync token, a secret.
    pub token: ::std::string::String,
}
///A tool asks for a sync token of one store.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct SyncTokenRequest {
    ///The store's id.
    pub store: ::std::string::String,
}
