// Written by `weir schema gen` from version 2 of the schema of calls. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///The host attached, its account and the account's drives, each with its stores.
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
///A drive of the account, by its id and its name, with the stores the cloud keeps for it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct AttachAnswerDrivesItem {
    ///The drive's id.
    pub id: ::std::string::String,
    ///The drive's name, left out once its text is erased.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub name: ::std::option::Option<::std::string::String>,
    ///Each store the cloud keeps for the drive and whose schema it publishes, by its name, each once, in the order of the cloud's list of stores.
    pub stores: ::std::vec::Vec<Store>,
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
///Each file of the store asked for, and a download for each R2 holds.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FileDownloadsAnswer {
    pub files: ::std::vec::Vec<FileDownloadsAnswerFilesItem>,
    pub store: ::std::string::String,
}
///A file asked for, in the order asked: held with its download's URL and end, or not held.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FileDownloadsAnswerFilesItem {
    ///When the URL ends, the sync token's end, in RFC 3339.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub expires_at: ::std::option::Option<ExpiresAt>,
    pub fingerprint: Fingerprint,
    ///Whether R2 holds the file under the store's drive at its size and with its checksum.
    pub held: bool,
    pub size: Size,
    ///A presigned GET of the file's key, where it is held.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub url: ::std::option::Option<::std::string::String>,
}
///A tool asks for a download of each file of one store that R2 holds.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FileDownloadsRequest {
    pub files: ::std::vec::Vec<FileDownloadsRequestFilesItem>,
    ///The store's id.
    pub store: ::std::string::String,
}
///A file the store's events list, by its fingerprint and its size.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FileDownloadsRequestFilesItem {
    pub fingerprint: Fingerprint,
    pub size: Size,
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
///A store's name, a lowercase letter and then at most 31 lowercase letters and digits.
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
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 2,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 2's bodies share.\",\n  \"$defs\": {\n    \"repository\": {\n      \"description\": \"A repository's address, owner/name.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[A-Za-z0-9._-]+/[A-Za-z0-9._-]+$\"\n    },\n    \"expires_at\": {\n      \"description\": \"When a token ends, in RFC 3339.\",\n      \"type\": \"string\"\n    },\n    \"fingerprint\": {\n      \"description\": \"The SHA-256 of the file's bytes, 64 lowercase hexadecimal characters.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"size\": {\n      \"description\": \"The file's size in bytes.\",\n      \"type\": \"integer\",\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"store\": {\n      \"description\": \"A store's name, a lowercase letter and then at most 31 lowercase letters and digits.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[a-z][a-z0-9]{0,31}$\"\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "AttachAnswer",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The host attached, its account and the account's drives, each with its stores.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"host\", \"account\", \"drives\"],\n  \"properties\": {\n    \"host\": {\n      \"description\": \"The host's id: hst- and the first 32 hex digits of the SHA-256 digest of its key's bytes.\",\n      \"type\": \"string\"\n    },\n    \"account\": { \"description\": \"The account's id.\", \"type\": \"string\" },\n    \"drives\": {\n      \"description\": \"Each drive of the account, in the order the account made them.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"description\": \"A drive of the account, by its id and its name, with the stores the cloud keeps for it.\",\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"id\", \"stores\"],\n        \"properties\": {\n          \"id\": { \"description\": \"The drive's id.\", \"type\": \"string\" },\n          \"name\": {\n            \"description\": \"The drive's name, left out once its text is erased.\",\n            \"type\": \"string\"\n          },\n          \"stores\": {\n            \"description\": \"Each store the cloud keeps for the drive and whose schema it publishes, by its name, each once, in the order of the cloud's list of stores.\",\n            \"type\": \"array\",\n            \"items\": { \"$ref\": \"shared.schema.json#/$defs/store\" }\n          }\n        }\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"host\": \"hst-21fe31dfa154a261626bf854046fd227\",\n      \"account\": \"acct-1\",\n      \"drives\": [\n        {\n          \"id\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n          \"name\": \"atlas\",\n          \"stores\": [\"flume\", \"sluice\", \"boom\", \"millpond\", \"timber\", \"rollway\"]\n        },\n        {\n          \"id\": \"16fd2706-8baf-433b-82eb-8c7fada847da\",\n          \"name\": \"boreas\",\n          \"stores\": [\"flume\", \"sluice\", \"boom\", \"millpond\", \"timber\", \"rollway\"]\n        }\n      ]\n    },\n    {\n      \"host\": \"hst-21fe31dfa154a261626bf854046fd227\",\n      \"account\": \"acct-1\",\n      \"drives\": [\n        {\n          \"id\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n          \"stores\": [\"flume\", \"sluice\", \"boom\", \"millpond\", \"timber\", \"rollway\"]\n        }\n      ]\n    },\n    { \"host\": \"hst-21fe31dfa154a261626bf854046fd227\", \"account\": \"acct-1\", \"drives\": [] }\n  ]\n}\n",
        ),
        (
            "AttachRequest",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A host attaches to the account its code names.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"key\", \"machine\", \"signature\"],\n  \"properties\": {\n    \"key\": {\n      \"description\": \"The host's Ed25519 public key, 32 bytes in base64url without padding.\",\n      \"type\": \"string\"\n    },\n    \"machine\": {\n      \"description\": \"The name of the host's machine.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 255\n    },\n    \"signature\": {\n      \"description\": \"The key's Ed25519 signature, 64 bytes in base64url without padding, over the attach's context.\",\n      \"type\": \"string\"\n    }\n  },\n  \"examples\": [\n    {\n      \"key\": \"11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo\",\n      \"machine\": \"studio\",\n      \"signature\": \"5VZDAMNgrHKQhuLMgG6CioSHfx645dl02HPgZSJJAVVfuIIVkKM7rMYeOXAc-bRr0lv18FlbviRlUUFDjnoQCw\"\n    }\n  ]\n}\n",
        ),
        (
            "FileDownloadsAnswer",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"Each file of the store asked for, and a download for each R2 holds.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"store\", \"files\"],\n  \"properties\": {\n    \"store\": { \"type\": \"string\" },\n    \"files\": {\n      \"type\": \"array\",\n      \"items\": {\n        \"description\": \"A file asked for, in the order asked: held with its download's URL and end, or not held.\",\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"fingerprint\", \"size\", \"held\"],\n        \"properties\": {\n          \"fingerprint\": { \"$ref\": \"shared.schema.json#/$defs/fingerprint\" },\n          \"size\": { \"$ref\": \"shared.schema.json#/$defs/size\" },\n          \"held\": {\n            \"description\": \"Whether R2 holds the file under the store's drive at its size and with its checksum.\",\n            \"type\": \"boolean\"\n          },\n          \"url\": {\n            \"description\": \"A presigned GET of the file's key, where it is held.\",\n            \"type\": \"string\"\n          },\n          \"expires_at\": {\n            \"description\": \"When the URL ends, the sync token's end, in RFC 3339.\",\n            \"$ref\": \"shared.schema.json#/$defs/expires_at\"\n          }\n        }\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"store\": \"test_7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"files\": [\n        {\n          \"fingerprint\": \"2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824\",\n          \"size\": 5,\n          \"held\": true,\n          \"url\": \"https://files.example/drives/7c9e6679-7425-40de-944b-e07fc1f90ae7/files/2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824?X-Amz-Expires=900&X-Amz-Signature=feedface\",\n          \"expires_at\": \"2026-12-01T10:15:00Z\"\n        }\n      ]\n    },\n    {\n      \"store\": \"test_7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"files\": [\n        {\n          \"fingerprint\": \"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855\",\n          \"size\": 0,\n          \"held\": false\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "FileDownloadsRequest",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A tool asks for a download of each file of one store that R2 holds.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"store\", \"files\"],\n  \"properties\": {\n    \"store\": { \"description\": \"The store's id.\", \"type\": \"string\" },\n    \"files\": {\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"maxItems\": 64,\n      \"items\": {\n        \"description\": \"A file the store's events list, by its fingerprint and its size.\",\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"fingerprint\", \"size\"],\n        \"properties\": {\n          \"fingerprint\": { \"$ref\": \"shared.schema.json#/$defs/fingerprint\" },\n          \"size\": { \"$ref\": \"shared.schema.json#/$defs/size\" }\n        }\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"store\": \"test_7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"files\": [\n        {\n          \"fingerprint\": \"2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824\",\n          \"size\": 5\n        },\n        {\n          \"fingerprint\": \"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855\",\n          \"size\": 0\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "FileUploadsAnswer",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"Each file of the store asked for, and an upload for each R2 lacks.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"store\", \"files\"],\n  \"properties\": {\n    \"store\": { \"type\": \"string\" },\n    \"files\": {\n      \"type\": \"array\",\n      \"items\": {\n        \"description\": \"A file asked for, in the order asked: held, or not held with its upload's URL, headers and end.\",\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"fingerprint\", \"size\", \"held\"],\n        \"properties\": {\n          \"fingerprint\": { \"$ref\": \"shared.schema.json#/$defs/fingerprint\" },\n          \"size\": { \"$ref\": \"shared.schema.json#/$defs/size\" },\n          \"held\": {\n            \"description\": \"Whether R2 holds the file at its size and with its checksum.\",\n            \"type\": \"boolean\"\n          },\n          \"url\": {\n            \"description\": \"A presigned PUT of the file's key, where it is not held.\",\n            \"type\": \"string\"\n          },\n          \"headers\": {\n            \"description\": \"The headers the upload sends, each signed into its URL.\",\n            \"type\": \"object\",\n            \"additionalProperties\": false,\n            \"required\": [\"content-length\", \"x-amz-checksum-sha256\"],\n            \"properties\": {\n              \"content-length\": { \"type\": \"string\" },\n              \"x-amz-checksum-sha256\": { \"type\": \"string\" }\n            }\n          },\n          \"expires_at\": {\n            \"description\": \"When the URL ends, the sync token's end, in RFC 3339.\",\n            \"$ref\": \"shared.schema.json#/$defs/expires_at\"\n          }\n        }\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"store\": \"test_7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"files\": [\n        {\n          \"fingerprint\": \"2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824\",\n          \"size\": 5,\n          \"held\": false,\n          \"url\": \"https://files.example/drives/7c9e6679-7425-40de-944b-e07fc1f90ae7/files/2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824?X-Amz-Expires=900&X-Amz-Signature=feedface\",\n          \"headers\": {\n            \"content-length\": \"5\",\n            \"x-amz-checksum-sha256\": \"LPJNul+wow4m6DsqxbninhsWHlwfp0JecwQzYpOLmCQ=\"\n          },\n          \"expires_at\": \"2026-12-01T10:15:00Z\"\n        }\n      ]\n    },\n    {\n      \"store\": \"test_7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"files\": [\n        {\n          \"fingerprint\": \"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855\",\n          \"size\": 0,\n          \"held\": true\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "FileUploadsRequest",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A tool asks for an upload of each file of one store that R2 does not hold.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"store\", \"files\"],\n  \"properties\": {\n    \"store\": { \"description\": \"The store's id.\", \"type\": \"string\" },\n    \"files\": {\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"maxItems\": 64,\n      \"items\": {\n        \"description\": \"A file the store's events list, by its fingerprint and its size.\",\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"fingerprint\", \"size\"],\n        \"properties\": {\n          \"fingerprint\": { \"$ref\": \"shared.schema.json#/$defs/fingerprint\" },\n          \"size\": { \"$ref\": \"shared.schema.json#/$defs/size\" }\n        }\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"store\": \"test_7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"files\": [\n        {\n          \"fingerprint\": \"2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824\",\n          \"size\": 5\n        },\n        {\n          \"fingerprint\": \"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855\",\n          \"size\": 0\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "ForgeTokenAnswer",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A forge token for one repository, and when it ends, as the forge gives it.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"repository\", \"token\", \"expires_at\"],\n  \"properties\": {\n    \"repository\": { \"$ref\": \"shared.schema.json#/$defs/repository\" },\n    \"token\": { \"description\": \"The forge token, a secret.\", \"type\": \"string\" },\n    \"expires_at\": { \"$ref\": \"shared.schema.json#/$defs/expires_at\" }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"example/app\",\n      \"token\": \"forge-token-of-the-example\",\n      \"expires_at\": \"2026-12-01T11:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "ForgeTokenRequest",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A tool asks for a forge token of one repository.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"repository\"],\n  \"properties\": {\n    \"repository\": { \"$ref\": \"shared.schema.json#/$defs/repository\" }\n  },\n  \"examples\": [{ \"repository\": \"example/app\" }]\n}\n",
        ),
        (
            "Refusal",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A call refused, naming its check.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"refused\", \"words\"],\n  \"properties\": {\n    \"refused\": {\n      \"description\": \"The check that refused the call.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"body\",\n        \"code\",\n        \"signature\",\n        \"key\",\n        \"lapsed\",\n        \"taken\",\n        \"another-account\",\n        \"statement\",\n        \"store\",\n        \"unregistered\",\n        \"not-installed\",\n        \"forge-failed\",\n        \"token\",\n        \"removed\"\n      ]\n    },\n    \"words\": { \"description\": \"One sentence a person reads.\", \"type\": \"string\" }\n  },\n  \"examples\": [\n    { \"refused\": \"statement\", \"words\": \"The statement was not taken.\" },\n    {\n      \"refused\": \"unregistered\",\n      \"words\": \"No drive of the host's account registers the repository.\"\n    },\n    { \"refused\": \"token\", \"words\": \"The sync token was not taken.\" },\n    { \"refused\": \"removed\", \"words\": \"The host was removed.\" }\n  ]\n}\n",
        ),
        (
            "SyncTokenAnswer",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A sync token for one store, and when it ends.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"token\", \"store\", \"expires_at\"],\n  \"properties\": {\n    \"token\": { \"description\": \"The sync token, a secret.\", \"type\": \"string\" },\n    \"store\": { \"description\": \"The store's id.\", \"type\": \"string\" },\n    \"expires_at\": { \"$ref\": \"shared.schema.json#/$defs/expires_at\" }\n  },\n  \"examples\": [\n    {\n      \"token\": \"bds1.abc\",\n      \"store\": \"test_7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"expires_at\": \"2026-12-01T10:15:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "SyncTokenRequest",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A tool asks for a sync token of one store.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"store\"],\n  \"properties\": {\n    \"store\": { \"description\": \"The store's id.\", \"type\": \"string\" }\n  },\n  \"examples\": [{ \"store\": \"test_7c9e6679-7425-40de-944b-e07fc1f90ae7\" }]\n}\n",
        ),
    ],
};
