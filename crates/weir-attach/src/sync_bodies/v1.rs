// Written by `weir schema gen` from version 1 of the schema of calls. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///An event's number in the store's log, from 1.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Event(pub i64);
impl ::std::ops::Deref for Event {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<Event> for i64 {
    fn from(value: Event) -> Self {
        value.0
    }
}
impl ::std::convert::From<i64> for Event {
    fn from(value: i64) -> Self {
        Self(value)
    }
}
///A hash of the store's tree, RFC 9162's, 64 lowercase hexadecimal characters.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Hash(pub ::std::string::String);
impl ::std::ops::Deref for Hash {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Hash> for ::std::string::String {
    fn from(value: Hash) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Hash {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///An account's ledger's snapshot: each event up to its size, in the log's order, but a store's signed head that a later head of the same store and drive, and for a host's head the same host, follows, each with its inclusion path at that size. A copy checks each path against the head signed at that size, and takes each key change whole from it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct LedgerSnapshot {
    ///Each event kept, in the log's order.
    pub events: ::std::vec::Vec<LedgerSnapshotEventsItem>,
    ///The snapshot's size: its event, the number of the last event of the segment cut, and the size of the tree its paths prove against.
    pub size: Event,
}
///An event kept, as its segment's line holds it, with its inclusion path.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct LedgerSnapshotEventsItem {
    ///The event's arguments as the log holds them, JSON as text, or null.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub args: ::std::option::Option<::std::string::String>,
    ///The id of the client that pushed the event.
    #[serde(rename = "clientId")]
    pub client_id: ::std::string::String,
    ///When the ledger's object stored the event, as the log holds it.
    #[serde(rename = "createdAt")]
    pub created_at: ::std::string::String,
    ///The event's name, its version and its kind, as the ledger's schema names it.
    pub name: ::std::string::String,
    ///The number of the event before it, 0 for the first.
    #[serde(rename = "parentSeqNum")]
    pub parent_seq_num: i64,
    ///RFC 9162's inclusion path of the event's leaf in the tree of the snapshot's size, from the leaf's sibling up.
    pub path: ::std::vec::Vec<Hash>,
    ///The event's number in the ledger's log.
    #[serde(rename = "seqNum")]
    pub seq_num: Event,
    ///The id of the session that pushed the event.
    #[serde(rename = "sessionId")]
    pub session_id: ::std::string::String,
}
///A SHA-256, 64 lowercase hexadecimal characters.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Sha256(pub ::std::string::String);
impl ::std::ops::Deref for Sha256 {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Sha256> for ::std::string::String {
    fn from(value: Sha256) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Sha256 {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A store's newest snapshot, kept at a cut of its archive, or none: what a copy starts from in place of the store's first event.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct SnapshotAnswer {
    ///The newest snapshot the store's object keeps, or null where it keeps none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub snapshot: ::std::option::Option<SnapshotAnswerSnapshot>,
    ///The store's id, as the ask named it.
    pub store: Store,
}
///The newest snapshot the store's object keeps, or null where it keeps none.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct SnapshotAnswerSnapshot {
    ///The store's head as its object signed it at the snapshot's event, a C2SP signed note whose origin is `boomdrive.dev/<class>/<store id>` and whose size is the event, as text.
    pub checkpoint: ::std::string::String,
    ///The snapshot's event: the last event of the segment cut, which the snapshot holds the store at, and which its bytes are asked for by.
    pub event: Event,
    ///The SHA-256 of the snapshot's bytes.
    pub sha256: Sha256,
    ///The snapshot's size in bytes.
    pub size: i64,
    ///LiveStore's name of the file of the store's state database, `state<hash>@<format>.db`, which carries its schema's hash, so that a copy of another shape does not take it; null for an account's ledger, whose snapshot holds no table.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub tables: ::std::option::Option<::std::string::String>,
}
///A store's id: its name, an underscore, and its drive's id or, for an account's ledger, the account's.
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
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 1,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 1's bodies share: an event's number in a store's log, a SHA-256 and a hash of a store's tree, each 64 lowercase hexadecimal characters, and a store's id.\",\n  \"$defs\": {\n    \"event\": {\n      \"description\": \"An event's number in the store's log, from 1.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"sha256\": {\n      \"description\": \"A SHA-256, 64 lowercase hexadecimal characters.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"hash\": {\n      \"description\": \"A hash of the store's tree, RFC 9162's, 64 lowercase hexadecimal characters.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"store\": {\n      \"description\": \"A store's id: its name, an underscore, and its drive's id or, for an account's ledger, the account's.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "LedgerSnapshot",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"An account's ledger's snapshot: each event up to its size, in the log's order, but a store's signed head that a later head of the same store and drive, and for a host's head the same host, follows, each with its inclusion path at that size. A copy checks each path against the head signed at that size, and takes each key change whole from it.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"size\", \"events\"],\n  \"properties\": {\n    \"size\": {\n      \"description\": \"The snapshot's size: its event, the number of the last event of the segment cut, and the size of the tree its paths prove against.\",\n      \"$ref\": \"shared.schema.json#/$defs/event\"\n    },\n    \"events\": {\n      \"description\": \"Each event kept, in the log's order.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"description\": \"An event kept, as its segment's line holds it, with its inclusion path.\",\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\n          \"seqNum\",\n          \"parentSeqNum\",\n          \"name\",\n          \"args\",\n          \"clientId\",\n          \"sessionId\",\n          \"createdAt\",\n          \"path\"\n        ],\n        \"properties\": {\n          \"seqNum\": {\n            \"description\": \"The event's number in the ledger's log.\",\n            \"$ref\": \"shared.schema.json#/$defs/event\"\n          },\n          \"parentSeqNum\": {\n            \"description\": \"The number of the event before it, 0 for the first.\",\n            \"type\": \"integer\",\n            \"minimum\": 0,\n            \"maximum\": 9007199254740991\n          },\n          \"name\": {\n            \"description\": \"The event's name, its version and its kind, as the ledger's schema names it.\",\n            \"type\": \"string\",\n            \"minLength\": 1\n          },\n          \"args\": {\n            \"description\": \"The event's arguments as the log holds them, JSON as text, or null.\",\n            \"type\": [\"string\", \"null\"]\n          },\n          \"clientId\": {\n            \"description\": \"The id of the client that pushed the event.\",\n            \"type\": \"string\"\n          },\n          \"sessionId\": {\n            \"description\": \"The id of the session that pushed the event.\",\n            \"type\": \"string\"\n          },\n          \"createdAt\": {\n            \"description\": \"When the ledger's object stored the event, as the log holds it.\",\n            \"type\": \"string\"\n          },\n          \"path\": {\n            \"description\": \"RFC 9162's inclusion path of the event's leaf in the tree of the snapshot's size, from the leaf's sibling up.\",\n            \"type\": \"array\",\n            \"items\": { \"$ref\": \"shared.schema.json#/$defs/hash\" }\n          }\n        }\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"size\": 2,\n      \"events\": [\n        {\n          \"seqNum\": 1,\n          \"parentSeqNum\": 0,\n          \"name\": \"v1.HostKeyRegistered\",\n          \"args\": \"{\\\"host\\\":\\\"hst-21fe31dfa154a261626bf854046fd227\\\",\\\"key\\\":\\\"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINdamAGCsQq31Uv+08lkBzoO4XLz2qYjJa8CGmj3B1Ea\\\",\\\"code\\\":\\\"0b7c4e8a-2f1d-4c6b-9a3e-5d8f7c6b4a21\\\",\\\"at\\\":\\\"2026-12-12T09:20:00Z\\\"}\",\n          \"clientId\": \"ledger\",\n          \"sessionId\": \"ledger\",\n          \"createdAt\": \"2026-12-12T09:20:00.000Z\",\n          \"path\": [\"f01880377b5c2c6c3371da33db680278a561d072cf5c663900ab82870f68c421\"]\n        },\n        {\n          \"seqNum\": 2,\n          \"parentSeqNum\": 1,\n          \"name\": \"v1.HourlyHeadWritten\",\n          \"args\": \"{\\\"store\\\":\\\"flume\\\",\\\"drive\\\":\\\"7c9e6679-7425-40de-944b-e07fc1f90ae7\\\",\\\"size\\\":3,\\\"root\\\":\\\"2Fo2W5CqQK8vfHMCyjcr/BvSSG8ZUUhLS+jyTiHNNd0=\\\",\\\"checkpoint\\\":\\\"boomdrive.dev/FlumeStore/flume_7c9e6679-7425-40de-944b-e07fc1f90ae7\\\\n3\\\\n2Fo2W5CqQK8vfHMCyjcr/BvSSG8ZUUhLS+jyTiHNNd0=\\\\n\\\\n— boomdrive.dev/FlumeStore/flume_7c9e6679-7425-40de-944b-e07fc1f90ae7 eVlfrs55WN7LNn/TOrwNe1FMSyjMAoLKWZosn1YabLiA9ywXVj24RJ4ADFbxNHb25Y2PgeF4JCm9e4qivS/L3HQuxAI=\\\\n\\\",\\\"at\\\":\\\"2026-12-12T10:00:00Z\\\"}\",\n          \"clientId\": \"ledger\",\n          \"sessionId\": \"ledger\",\n          \"createdAt\": \"2026-12-12T10:00:00.000Z\",\n          \"path\": [\"0a996b033dd250ec007b6c60ecf8f67ce6f927ff7e02cee963a1d7687dd7f347\"]\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "SnapshotAnswer",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A store's newest snapshot, kept at a cut of its archive, or none: what a copy starts from in place of the store's first event.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"store\", \"snapshot\"],\n  \"properties\": {\n    \"store\": {\n      \"description\": \"The store's id, as the ask named it.\",\n      \"$ref\": \"shared.schema.json#/$defs/store\"\n    },\n    \"snapshot\": {\n      \"description\": \"The newest snapshot the store's object keeps, or null where it keeps none.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"event\", \"checkpoint\", \"sha256\", \"size\", \"tables\"],\n      \"properties\": {\n        \"event\": {\n          \"description\": \"The snapshot's event: the last event of the segment cut, which the snapshot holds the store at, and which its bytes are asked for by.\",\n          \"$ref\": \"shared.schema.json#/$defs/event\"\n        },\n        \"checkpoint\": {\n          \"description\": \"The store's head as its object signed it at the snapshot's event, a C2SP signed note whose origin is `boomdrive.dev/<class>/<store id>` and whose size is the event, as text.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        },\n        \"sha256\": {\n          \"description\": \"The SHA-256 of the snapshot's bytes.\",\n          \"$ref\": \"shared.schema.json#/$defs/sha256\"\n        },\n        \"size\": {\n          \"description\": \"The snapshot's size in bytes.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"tables\": {\n          \"description\": \"LiveStore's name of the file of the store's state database, `state<hash>@<format>.db`, which carries its schema's hash, so that a copy of another shape does not take it; null for an account's ledger, whose snapshot holds no table.\",\n          \"type\": [\"string\", \"null\"],\n          \"minLength\": 1\n        }\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"store\": \"flume_7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"snapshot\": {\n        \"event\": 8192,\n        \"checkpoint\": \"boomdrive.dev/FlumeStore/flume_7c9e6679-7425-40de-944b-e07fc1f90ae7\\n8192\\nF38FQQ7av3y8ruRk1n/ATf72aypGKpjx9pcf4uh5nmk=\\n\\n— boomdrive.dev/FlumeStore/flume_7c9e6679-7425-40de-944b-e07fc1f90ae7 ifbHvktYcQTiYwKPH7OOCaFM29XPkaQyTHj8a3c/01hmU0nl/Qoe2J2IzFMFSzc7BswZIYLbi7y64abI8j7yKrP7tAg=\\n\",\n        \"sha256\": \"e59112e7e7f0085c60ee4c71e1769975424f828d9a29b0c1d7ee0a535f8580cf\",\n        \"size\": 1712128,\n        \"tables\": \"state1a2b3c4d@6.db\"\n      }\n    },\n    {\n      \"store\": \"ledger_0d7b3a52-6c4f-4f0e-9d1c-2b8a5e4f7c31\",\n      \"snapshot\": {\n        \"event\": 8192,\n        \"checkpoint\": \"boomdrive.dev/Ledger/ledger_0d7b3a52-6c4f-4f0e-9d1c-2b8a5e4f7c31\\n8192\\n2oBwnhLxL46HuEXwWoI1LlBRaioiAWkRCNz9edDjmfc=\\n\\n— boomdrive.dev/Ledger/ledger_0d7b3a52-6c4f-4f0e-9d1c-2b8a5e4f7c31 RbC5sYybYb4XVLrGsqB2SBpJwKOjVOZvFBub/yfT81v1iWbIEgGPY++fh7UsH3sYRivIlQdjsSY/8YBssP+FbvTThAI=\\n\",\n        \"sha256\": \"eb848d8667c9d34cf19fd2096a205b3fbec0ad3829ca74ea01ce097bf8b5aad4\",\n        \"size\": 4194304,\n        \"tables\": null\n      }\n    },\n    {\n      \"store\": \"sluice_7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"snapshot\": null\n    }\n  ]\n}\n",
        ),
    ],
};
