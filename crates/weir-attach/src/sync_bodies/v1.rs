// Written by `weir schema gen` from version 1 of the schema of calls. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///The hosts connected to a store now, one line for each host.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ConnectedHostsAnswer {
    ///Each host with an open socket whose last automatic reply is at most 30 seconds old, by the newest such socket, ordered by its name.
    pub hosts: ::std::vec::Vec<ConnectedHostsAnswerHostsItem>,
    ///The store's id, as the ask named it.
    pub store: Store,
}
///A connected host: its facts, and when it was last seen.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ConnectedHostsAnswerHostsItem {
    pub free_cpu_cores: FreeCpuCores,
    pub free_memory_bytes: FreeMemoryBytes,
    pub host: Host,
    pub is_draining: IsDraining,
    ///The time of its socket's last automatic reply, in RFC 3339.
    pub last_seen_at: ::std::string::String,
    pub platforms: Platforms,
    pub signer: Signer,
    pub signer_key_fingerprint: SignerKeyFingerprint,
    pub unpushable_repositories: UnpushableRepositories,
}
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
///How many CPU cores it has free for new work.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct FreeCpuCores(pub f64);
impl ::std::ops::Deref for FreeCpuCores {
    type Target = f64;
    fn deref(&self) -> &f64 {
        &self.0
    }
}
impl ::std::convert::From<FreeCpuCores> for f64 {
    fn from(value: FreeCpuCores) -> Self {
        value.0
    }
}
impl ::std::convert::From<f64> for FreeCpuCores {
    fn from(value: f64) -> Self {
        Self(value)
    }
}
///How much memory it has free for new work, in bytes.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct FreeMemoryBytes(pub i64);
impl ::std::ops::Deref for FreeMemoryBytes {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<FreeMemoryBytes> for i64 {
    fn from(value: FreeMemoryBytes) -> Self {
        value.0
    }
}
impl ::std::convert::From<i64> for FreeMemoryBytes {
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
///The host, by its one name: the name it attached under, which the cloud holds for it.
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
///What a host says of itself to a store it is connected to: at each connect in the header `boomdrive-host-facts`, as percent-encoded JSON, and whole again by one call when a fact changes. A host whose facts changed after it wrote a connect's header makes the call once that connect is open, since the connect carries the old ones. As JSON it is at most 2,048 bytes.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct HostFacts {
    pub free_cpu_cores: FreeCpuCores,
    pub free_memory_bytes: FreeMemoryBytes,
    pub host: Host,
    pub is_draining: IsDraining,
    pub platforms: Platforms,
    pub signer: Signer,
    pub signer_key_fingerprint: SignerKeyFingerprint,
    pub unpushable_repositories: UnpushableRepositories,
}
///Whether it takes no new work.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct IsDraining(pub bool);
impl ::std::ops::Deref for IsDraining {
    type Target = bool;
    fn deref(&self) -> &bool {
        &self.0
    }
}
impl ::std::convert::From<IsDraining> for bool {
    fn from(value: IsDraining) -> Self {
        value.0
    }
}
impl ::std::convert::From<bool> for IsDraining {
    fn from(value: bool) -> Self {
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
///The platforms it runs, by the names the branch's policy gives them.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Platforms(pub ::std::vec::Vec<::std::string::String>);
impl ::std::ops::Deref for Platforms {
    type Target = ::std::vec::Vec<::std::string::String>;
    fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<Platforms> for ::std::vec::Vec<::std::string::String> {
    fn from(value: Platforms) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::vec::Vec<::std::string::String>> for Platforms {
    fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
        Self(value)
    }
}
///A connect or a call refused for the facts it carries.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Refusal {
    ///The check that refused it: `facts`, facts that do not read as `HostFacts`, `size`, facts past 2,048 bytes, or `host`, facts that name another host than the cloud holds the caller as.
    pub refused: RefusalRefused,
    ///Why, in words for a person.
    pub words: ::std::string::String,
}
///The check that refused it: `facts`, facts that do not read as `HostFacts`, `size`, facts past 2,048 bytes, or `host`, facts that name another host than the cloud holds the caller as.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum RefusalRefused {
    #[serde(rename = "facts")]
    Facts,
    #[serde(rename = "size")]
    Size,
    #[serde(rename = "host")]
    Host,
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
///The signer its results are signed by, by its name in the branch's policy, or null where it has none.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Signer(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for Signer {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<Signer> for ::std::option::Option<::std::string::String> {
    fn from(value: Signer) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>> for Signer {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///The SHA-256 fingerprint of the key that its results are signed with, such as SHA256:..., or null where it has no signer.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct SignerKeyFingerprint(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for SignerKeyFingerprint {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<SignerKeyFingerprint>
for ::std::option::Option<::std::string::String> {
    fn from(value: SignerKeyFingerprint) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>>
for SignerKeyFingerprint {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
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
///The drive's repositories whose remote takes no push from this host, by their names, owner/name. Empty as a rule. The one entry `*` stands for every repository of the drive, given only where the names would take the facts past 2,048 bytes.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct UnpushableRepositories(pub ::std::vec::Vec<::std::string::String>);
impl ::std::ops::Deref for UnpushableRepositories {
    type Target = ::std::vec::Vec<::std::string::String>;
    fn deref(&self) -> &::std::vec::Vec<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<UnpushableRepositories>
for ::std::vec::Vec<::std::string::String> {
    fn from(value: UnpushableRepositories) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::vec::Vec<::std::string::String>>
for UnpushableRepositories {
    fn from(value: ::std::vec::Vec<::std::string::String>) -> Self {
        Self(value)
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 1,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 1's bodies share: an event's number in a store's log, a SHA-256 and a hash of a store's tree, each 64 lowercase hexadecimal characters, a store's id, and each fact that a host gives of itself.\",\n  \"$defs\": {\n    \"event\": {\n      \"description\": \"An event's number in the store's log, from 1.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"sha256\": {\n      \"description\": \"A SHA-256, 64 lowercase hexadecimal characters.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"hash\": {\n      \"description\": \"A hash of the store's tree, RFC 9162's, 64 lowercase hexadecimal characters.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"store\": {\n      \"description\": \"A store's id: its name, an underscore, and its drive's id or, for an account's ledger, the account's.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"host\": {\n      \"description\": \"The host, by its one name: the name it attached under, which the cloud holds for it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"signer\": {\n      \"description\": \"The signer its results are signed by, by its name in the branch's policy, or null where it has none.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"minLength\": 1\n    },\n    \"signer_key_fingerprint\": {\n      \"description\": \"The SHA-256 fingerprint of the key that its results are signed with, such as SHA256:..., or null where it has no signer.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"minLength\": 1\n    },\n    \"platforms\": {\n      \"description\": \"The platforms it runs, by the names the branch's policy gives them.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"type\": \"string\",\n        \"minLength\": 1\n      }\n    },\n    \"free_cpu_cores\": {\n      \"description\": \"How many CPU cores it has free for new work.\",\n      \"type\": \"number\",\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"free_memory_bytes\": {\n      \"description\": \"How much memory it has free for new work, in bytes.\",\n      \"type\": \"integer\",\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"is_draining\": {\n      \"description\": \"Whether it takes no new work.\",\n      \"type\": \"boolean\"\n    },\n    \"unpushable_repositories\": {\n      \"description\": \"The drive's repositories whose remote takes no push from this host, by their names, owner/name. Empty as a rule. The one entry `*` stands for every repository of the drive, given only where the names would take the facts past 2,048 bytes.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"type\": \"string\",\n        \"minLength\": 1\n      }\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "ConnectedHostsAnswer",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The hosts connected to a store now, one line for each host.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"store\",\n    \"hosts\"\n  ],\n  \"properties\": {\n    \"store\": {\n      \"description\": \"The store's id, as the ask named it.\",\n      \"$ref\": \"shared.schema.json#/$defs/store\"\n    },\n    \"hosts\": {\n      \"description\": \"Each host with an open socket whose last automatic reply is at most 30 seconds old, by the newest such socket, ordered by its name.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"description\": \"A connected host: its facts, and when it was last seen.\",\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\n          \"host\",\n          \"signer\",\n          \"signer_key_fingerprint\",\n          \"platforms\",\n          \"free_cpu_cores\",\n          \"free_memory_bytes\",\n          \"is_draining\",\n          \"unpushable_repositories\",\n          \"last_seen_at\"\n        ],\n        \"properties\": {\n          \"host\": {\n            \"$ref\": \"shared.schema.json#/$defs/host\"\n          },\n          \"signer\": {\n            \"$ref\": \"shared.schema.json#/$defs/signer\"\n          },\n          \"signer_key_fingerprint\": {\n            \"$ref\": \"shared.schema.json#/$defs/signer_key_fingerprint\"\n          },\n          \"platforms\": {\n            \"$ref\": \"shared.schema.json#/$defs/platforms\"\n          },\n          \"free_cpu_cores\": {\n            \"$ref\": \"shared.schema.json#/$defs/free_cpu_cores\"\n          },\n          \"free_memory_bytes\": {\n            \"$ref\": \"shared.schema.json#/$defs/free_memory_bytes\"\n          },\n          \"is_draining\": {\n            \"$ref\": \"shared.schema.json#/$defs/is_draining\"\n          },\n          \"unpushable_repositories\": {\n            \"$ref\": \"shared.schema.json#/$defs/unpushable_repositories\"\n          },\n          \"last_seen_at\": {\n            \"description\": \"The time of its socket's last automatic reply, in RFC 3339.\",\n            \"type\": \"string\",\n            \"format\": \"date-time\"\n          }\n        }\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"store\": \"sluice_7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"hosts\": [\n        {\n          \"host\": \"deneb\",\n          \"signer\": \"deneb\",\n          \"signer_key_fingerprint\": \"SHA256:FLERNAwV33Oo5uEsZVW5xjK2hOWcWg0ZAiBHpvY7/XM\",\n          \"platforms\": [\n            \"aarch64-darwin\"\n          ],\n          \"free_cpu_cores\": 6,\n          \"free_memory_bytes\": 17179869184,\n          \"is_draining\": false,\n          \"unpushable_repositories\": [],\n          \"last_seen_at\": \"2026-12-26T09:40:05.000Z\"\n        },\n        {\n          \"host\": \"vega\",\n          \"signer\": null,\n          \"signer_key_fingerprint\": null,\n          \"platforms\": [\n            \"x86_64-linux\",\n            \"aarch64-linux\"\n          ],\n          \"free_cpu_cores\": 0.5,\n          \"free_memory_bytes\": 0,\n          \"is_draining\": true,\n          \"unpushable_repositories\": [\n            \"acme/shop\"\n          ],\n          \"last_seen_at\": \"2026-12-26T09:39:58.412Z\"\n        }\n      ]\n    },\n    {\n      \"store\": \"sluice_7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"hosts\": []\n    }\n  ]\n}\n",
        ),
        (
            "HostFacts",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"What a host says of itself to a store it is connected to: at each connect in the header `boomdrive-host-facts`, as percent-encoded JSON, and whole again by one call when a fact changes. A host whose facts changed after it wrote a connect's header makes the call once that connect is open, since the connect carries the old ones. As JSON it is at most 2,048 bytes.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"host\",\n    \"signer\",\n    \"signer_key_fingerprint\",\n    \"platforms\",\n    \"free_cpu_cores\",\n    \"free_memory_bytes\",\n    \"is_draining\",\n    \"unpushable_repositories\"\n  ],\n  \"properties\": {\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"signer\": {\n      \"$ref\": \"shared.schema.json#/$defs/signer\"\n    },\n    \"signer_key_fingerprint\": {\n      \"$ref\": \"shared.schema.json#/$defs/signer_key_fingerprint\"\n    },\n    \"platforms\": {\n      \"$ref\": \"shared.schema.json#/$defs/platforms\"\n    },\n    \"free_cpu_cores\": {\n      \"$ref\": \"shared.schema.json#/$defs/free_cpu_cores\"\n    },\n    \"free_memory_bytes\": {\n      \"$ref\": \"shared.schema.json#/$defs/free_memory_bytes\"\n    },\n    \"is_draining\": {\n      \"$ref\": \"shared.schema.json#/$defs/is_draining\"\n    },\n    \"unpushable_repositories\": {\n      \"$ref\": \"shared.schema.json#/$defs/unpushable_repositories\"\n    }\n  },\n  \"examples\": [\n    {\n      \"host\": \"deneb\",\n      \"signer\": \"deneb\",\n      \"signer_key_fingerprint\": \"SHA256:FLERNAwV33Oo5uEsZVW5xjK2hOWcWg0ZAiBHpvY7/XM\",\n      \"platforms\": [\n        \"aarch64-darwin\"\n      ],\n      \"free_cpu_cores\": 6,\n      \"free_memory_bytes\": 17179869184,\n      \"is_draining\": false,\n      \"unpushable_repositories\": []\n    },\n    {\n      \"host\": \"vega\",\n      \"signer\": null,\n      \"signer_key_fingerprint\": null,\n      \"platforms\": [\n        \"x86_64-linux\",\n        \"aarch64-linux\"\n      ],\n      \"free_cpu_cores\": 0.5,\n      \"free_memory_bytes\": 0,\n      \"is_draining\": true,\n      \"unpushable_repositories\": [\n        \"acme/shop\"\n      ]\n    },\n    {\n      \"host\": \"altair\",\n      \"signer\": \"altair\",\n      \"signer_key_fingerprint\": \"SHA256:2iO3koGaTXNpslvwugvxfEQjp1S0OAngwT0Q0+HqjGo\",\n      \"platforms\": [\n        \"x86_64-linux\"\n      ],\n      \"free_cpu_cores\": 8,\n      \"free_memory_bytes\": 34359738368,\n      \"is_draining\": false,\n      \"unpushable_repositories\": [\n        \"*\"\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "LedgerSnapshot",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"An account's ledger's snapshot: each event up to its size, in the log's order, but a store's signed head that a later head of the same store and drive, and for a host's head the same host, follows, each with its inclusion path at that size. A copy checks each path against the head signed at that size, and takes each key change whole from it.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"size\",\n    \"events\"\n  ],\n  \"properties\": {\n    \"size\": {\n      \"description\": \"The snapshot's size: its event, the number of the last event of the segment cut, and the size of the tree its paths prove against.\",\n      \"$ref\": \"shared.schema.json#/$defs/event\"\n    },\n    \"events\": {\n      \"description\": \"Each event kept, in the log's order.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"description\": \"An event kept, as its segment's line holds it, with its inclusion path.\",\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\n          \"seqNum\",\n          \"parentSeqNum\",\n          \"name\",\n          \"args\",\n          \"clientId\",\n          \"sessionId\",\n          \"createdAt\",\n          \"path\"\n        ],\n        \"properties\": {\n          \"seqNum\": {\n            \"description\": \"The event's number in the ledger's log.\",\n            \"$ref\": \"shared.schema.json#/$defs/event\"\n          },\n          \"parentSeqNum\": {\n            \"description\": \"The number of the event before it, 0 for the first.\",\n            \"type\": \"integer\",\n            \"minimum\": 0,\n            \"maximum\": 9007199254740991\n          },\n          \"name\": {\n            \"description\": \"The event's name, its version and its kind, as the ledger's schema names it.\",\n            \"type\": \"string\",\n            \"minLength\": 1\n          },\n          \"args\": {\n            \"description\": \"The event's arguments as the log holds them, JSON as text, or null.\",\n            \"type\": [\n              \"string\",\n              \"null\"\n            ]\n          },\n          \"clientId\": {\n            \"description\": \"The id of the client that pushed the event.\",\n            \"type\": \"string\"\n          },\n          \"sessionId\": {\n            \"description\": \"The id of the session that pushed the event.\",\n            \"type\": \"string\"\n          },\n          \"createdAt\": {\n            \"description\": \"When the ledger's object stored the event, as the log holds it.\",\n            \"type\": \"string\"\n          },\n          \"path\": {\n            \"description\": \"RFC 9162's inclusion path of the event's leaf in the tree of the snapshot's size, from the leaf's sibling up.\",\n            \"type\": \"array\",\n            \"items\": {\n              \"$ref\": \"shared.schema.json#/$defs/hash\"\n            }\n          }\n        }\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"size\": 2,\n      \"events\": [\n        {\n          \"seqNum\": 1,\n          \"parentSeqNum\": 0,\n          \"name\": \"v1.HostKeyRegistered\",\n          \"args\": \"{\\\"host\\\":\\\"hst-21fe31dfa154a261626bf854046fd227\\\",\\\"key\\\":\\\"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINdamAGCsQq31Uv+08lkBzoO4XLz2qYjJa8CGmj3B1Ea\\\",\\\"code\\\":\\\"2a9d4f6c-3e1b-4a7d-8c5e-9f0b1d2e3c4a\\\",\\\"by\\\":\\\"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\\\",\\\"signed\\\":{\\\"call\\\":\\\"attach\\\",\\\"origin\\\":\\\"https://app.boomdrive.dev\\\",\\\"digest\\\":\\\"sha256:85bd7254a391e33fcc25fb2d7a9a3db401ad257d0f107b2f77a73afb41abd7f9\\\",\\\"signature\\\":\\\"ocZQ3vZ3XROOvxlnrXSSxhNTjpnJp_HBOaPs2954WlfTjuclNzmDnkfGVKPnRvhj3hRvMrcnJX_gTwmkh6__Cg\\\"},\\\"at\\\":\\\"2026-12-15T08:00:00Z\\\"}\",\n          \"clientId\": \"ledger\",\n          \"sessionId\": \"ledger\",\n          \"createdAt\": \"2026-12-15T08:00:00.000Z\",\n          \"path\": [\n            \"f77ee466f873093fa751223ea838debac42bae7df1d534e932cc9539e7cd8e8a\"\n          ]\n        },\n        {\n          \"seqNum\": 2,\n          \"parentSeqNum\": 1,\n          \"name\": \"v1.HeadWritten\",\n          \"args\": \"{\\\"store\\\":\\\"flume\\\",\\\"drive\\\":\\\"7c9e6679-7425-40de-944b-e07fc1f90ae7\\\",\\\"writtenBy\\\":{\\\"is\\\":\\\"cloud\\\"},\\\"size\\\":3,\\\"root\\\":\\\"2Fo2W5CqQK8vfHMCyjcr/BvSSG8ZUUhLS+jyTiHNNd0=\\\",\\\"checkpoint\\\":\\\"boomdrive.dev/FlumeStore/flume_7c9e6679-7425-40de-944b-e07fc1f90ae7\\\\n3\\\\n2Fo2W5CqQK8vfHMCyjcr/BvSSG8ZUUhLS+jyTiHNNd0=\\\\n\\\\n— boomdrive.dev/FlumeStore/flume_7c9e6679-7425-40de-944b-e07fc1f90ae7 eVlfrs55WN7LNn/TOrwNe1FMSyjMAoLKWZosn1YabLiA9ywXVj24RJ4ADFbxNHb25Y2PgeF4JCm9e4qivS/L3HQuxAI=\\\\n\\\",\\\"at\\\":\\\"2026-12-15T09:00:00Z\\\"}\",\n          \"clientId\": \"ledger\",\n          \"sessionId\": \"ledger\",\n          \"createdAt\": \"2026-12-15T09:00:00.000Z\",\n          \"path\": [\n            \"322c17b6c5beb2c41c143db9e11288a94c66c6cf806a2b0287ce5d090f9b071a\"\n          ]\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "Refusal",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A connect or a call refused for the facts it carries.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"refused\",\n    \"words\"\n  ],\n  \"properties\": {\n    \"refused\": {\n      \"description\": \"The check that refused it: `facts`, facts that do not read as `HostFacts`, `size`, facts past 2,048 bytes, or `host`, facts that name another host than the cloud holds the caller as.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"facts\",\n        \"size\",\n        \"host\"\n      ]\n    },\n    \"words\": {\n      \"description\": \"Why, in words for a person.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    }\n  },\n  \"examples\": [\n    {\n      \"refused\": \"size\",\n      \"words\": \"a host's facts are at most 2,048 bytes of JSON, and these are 2,300\"\n    },\n    {\n      \"refused\": \"host\",\n      \"words\": \"these facts name the host deneb, and the cloud holds this host as vega; give the name it attached under\"\n    }\n  ]\n}\n",
        ),
        (
            "SnapshotAnswer",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A store's newest snapshot, kept at a cut of its archive, or none: what a copy starts from in place of the store's first event.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"store\", \"snapshot\"],\n  \"properties\": {\n    \"store\": {\n      \"description\": \"The store's id, as the ask named it.\",\n      \"$ref\": \"shared.schema.json#/$defs/store\"\n    },\n    \"snapshot\": {\n      \"description\": \"The newest snapshot the store's object keeps, or null where it keeps none.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"event\", \"checkpoint\", \"sha256\", \"size\", \"tables\"],\n      \"properties\": {\n        \"event\": {\n          \"description\": \"The snapshot's event: the last event of the segment cut, which the snapshot holds the store at, and which its bytes are asked for by.\",\n          \"$ref\": \"shared.schema.json#/$defs/event\"\n        },\n        \"checkpoint\": {\n          \"description\": \"The store's head as its object signed it at the snapshot's event, a C2SP signed note whose origin is `boomdrive.dev/<class>/<store id>` and whose size is the event, as text.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        },\n        \"sha256\": {\n          \"description\": \"The SHA-256 of the snapshot's bytes.\",\n          \"$ref\": \"shared.schema.json#/$defs/sha256\"\n        },\n        \"size\": {\n          \"description\": \"The snapshot's size in bytes.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"tables\": {\n          \"description\": \"LiveStore's name of the file of the store's state database, `state<hash>@<format>.db`, which carries its schema's hash, so that a copy of another shape does not take it; null for an account's ledger, whose snapshot holds no table.\",\n          \"type\": [\"string\", \"null\"],\n          \"minLength\": 1\n        }\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"store\": \"flume_7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"snapshot\": {\n        \"event\": 8192,\n        \"checkpoint\": \"boomdrive.dev/FlumeStore/flume_7c9e6679-7425-40de-944b-e07fc1f90ae7\\n8192\\nF38FQQ7av3y8ruRk1n/ATf72aypGKpjx9pcf4uh5nmk=\\n\\n— boomdrive.dev/FlumeStore/flume_7c9e6679-7425-40de-944b-e07fc1f90ae7 ifbHvktYcQTiYwKPH7OOCaFM29XPkaQyTHj8a3c/01hmU0nl/Qoe2J2IzFMFSzc7BswZIYLbi7y64abI8j7yKrP7tAg=\\n\",\n        \"sha256\": \"e59112e7e7f0085c60ee4c71e1769975424f828d9a29b0c1d7ee0a535f8580cf\",\n        \"size\": 1712128,\n        \"tables\": \"state1a2b3c4d@6.db\"\n      }\n    },\n    {\n      \"store\": \"ledger_0d7b3a52-6c4f-4f0e-9d1c-2b8a5e4f7c31\",\n      \"snapshot\": {\n        \"event\": 8192,\n        \"checkpoint\": \"boomdrive.dev/Ledger/ledger_0d7b3a52-6c4f-4f0e-9d1c-2b8a5e4f7c31\\n8192\\n2oBwnhLxL46HuEXwWoI1LlBRaioiAWkRCNz9edDjmfc=\\n\\n— boomdrive.dev/Ledger/ledger_0d7b3a52-6c4f-4f0e-9d1c-2b8a5e4f7c31 RbC5sYybYb4XVLrGsqB2SBpJwKOjVOZvFBub/yfT81v1iWbIEgGPY++fh7UsH3sYRivIlQdjsSY/8YBssP+FbvTThAI=\\n\",\n        \"sha256\": \"eb848d8667c9d34cf19fd2096a205b3fbec0ad3829ca74ea01ce097bf8b5aad4\",\n        \"size\": 4194304,\n        \"tables\": null\n      }\n    },\n    {\n      \"store\": \"sluice_7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"snapshot\": null\n    }\n  ]\n}\n",
        ),
    ],
};
