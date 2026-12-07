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
///Each file of the store asked for, and an upload for each R2 lacks.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FileUploadsAnswer {
    pub files: ::std::vec::Vec<FileUploadsAnswerFilesItem>,
    pub store: ::std::string::String,
}
///A file asked for, in the order asked: held, or not held with its upload's URL, headers and end.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FileUploadsAnswerFilesItem {
    ///When the URL ends, the sync token's end, in RFC 3339.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub expires_at: ::std::option::Option<ExpiresAt>,
    pub fingerprint: Fingerprint,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub headers: ::std::option::Option<FileUploadsAnswerFilesItemHeaders>,
    ///Whether R2 holds the file at its size and with its checksum.
    pub held: bool,
    pub size: Size,
    ///A presigned PUT of the file's key, where it is not held.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub url: ::std::option::Option<::std::string::String>,
}
///The headers the upload sends, each signed into its URL.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FileUploadsAnswerFilesItemHeaders {
    #[serde(rename = "content-length")]
    pub content_length: ::std::string::String,
    #[serde(rename = "x-amz-checksum-sha256")]
    pub x_amz_checksum_sha256: ::std::string::String,
}
///A tool asks for an upload of each file of one store that R2 does not hold.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FileUploadsRequest {
    pub files: ::std::vec::Vec<FileUploadsRequestFilesItem>,
    ///The store's id.
    pub store: ::std::string::String,
}
///A file the store's events list, by its fingerprint and its size.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FileUploadsRequestFilesItem {
    pub fingerprint: Fingerprint,
    pub size: Size,
}
///The SHA-256 of the file's bytes, 64 lowercase hexadecimal characters.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Fingerprint(pub ::std::string::String);
impl ::std::ops::Deref for Fingerprint {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Fingerprint> for ::std::string::String {
    fn from(value: Fingerprint) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Fingerprint {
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
    #[serde(rename = "token")]
    Token,
    #[serde(rename = "removed")]
    Removed,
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
///The file's size in bytes.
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
