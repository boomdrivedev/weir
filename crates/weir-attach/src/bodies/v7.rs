// Written by `weir schema gen` from version 7 of the schema of calls. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///An agent's identity, a JWT the cloud signed with RS256, and when it ends.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct AgentIdentityAnswer {
    pub expires_at: ExpiresAt,
    ///The identity, a JWT whose subject names the drive and the phase, a secret.
    pub token: ::std::string::String,
}
///A host asks for the identity of one agent, by its drive, its phase, its place and its task, for one audience.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct AgentIdentityRequest {
    ///The relying party the identity is for, as it names itself, such as `sts.amazonaws.com`.
    pub audience: ::std::string::String,
    ///The id of the drive the agent works on, a drive of the host's account.
    pub drive: Drive,
    ///The phase the agent runs in, whose user the host gives the identity to alone.
    pub phase: AgentIdentityRequestPhase,
    ///The agent's place, by its name: a letter or a digit and then at most 127 letters, digits, `.`, `_` or `-`.
    pub place: ::std::string::String,
    ///The agent's task, in words.
    pub task: ::std::string::String,
}
///The phase the agent runs in, whose user the host gives the identity to alone.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum AgentIdentityRequestPhase {
    #[serde(rename = "inception")]
    Inception,
    #[serde(rename = "construction")]
    Construction,
    #[serde(rename = "operation")]
    Operation,
}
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
///A sign-in code's attach code: none while the code waits, with the sign-in code's lapse; once a member confirmed it, the attach code of that member and the account they chose, with the attach code's lapse.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct AttachCodeAnswer {
    ///The attach code, `bda1.<account>.<id>.<secret>`, a secret, the secret the machine's own; or null while the code waits.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub code: ::std::option::Option<::std::string::String>,
    pub lapses_at: LapsesAt,
}
///A machine asks for the attach code of its sign-in code, by the code's secret alone.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct AttachCodeRequest {
    pub secret: SignInSecret,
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
///A channel, by its name under its component: 1 to 64 letters, digits, `.`, `_` or `-`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Channel(pub ::std::string::String);
impl ::std::ops::Deref for Channel {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Channel> for ::std::string::String {
    fn from(value: Channel) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Channel {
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
///A digest, `sha256:` and 64 lowercase hexadecimal digits.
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
///A drive's id.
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
///A signed claim's envelope whole, as its host pushed it: the base64 of its canonical JSON, the bytes whose SHA-256 is its digest.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Envelope(pub ::std::string::String);
impl ::std::ops::Deref for Envelope {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Envelope> for ::std::string::String {
    fn from(value: Envelope) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Envelope {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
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
///A follow's id, as its drive made it: a version 4 UUID in lowercase.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Follow(pub ::std::string::String);
impl ::std::ops::Deref for Follow {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Follow> for ::std::string::String {
    fn from(value: Follow) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Follow {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A followed repository's releases on the follow's channel: for each component whose channel a promotion moved, the channel's head, each signed move of its chain from the first to the head, and each version those moves name; and each signed record of the repository's policy, whatever the channel.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FollowReleasesAnswer {
    ///The channel the follow names.
    pub channel: Channel,
    ///Each component of the repository whose channel a promotion moved, in the order of the components' names.
    pub components: ::std::vec::Vec<FollowReleasesAnswerComponentsItem>,
    ///Each signed record of the repository's policy that the publishing drive's timber store holds, on any branch, in the order the store recorded them; empty where it holds none. The cloud verifies none of them.
    pub policy_records: ::std::vec::Vec<FollowReleasesAnswerPolicyRecordsItem>,
    ///The repository, as the call named it.
    pub repository: Repository,
}
///One component's releases on the channel.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FollowReleasesAnswerComponentsItem {
    ///The component, as its repository declares it.
    pub component: ::std::string::String,
    pub head: FollowReleasesAnswerComponentsItemHead,
    ///Each promotion of the channel's chain, walked back from the head by predecessor, from the first the cloud holds to the head.
    pub moves: ::std::vec::Vec<FollowReleasesAnswerComponentsItemMovesItem>,
    ///Each version a move names, once, in the order of the moves; none for an index that no publish names.
    pub versions: ::std::vec::Vec<FollowReleasesAnswerComponentsItemVersionsItem>,
}
///The channel's head: the index it is at and its promotion's digest.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FollowReleasesAnswerComponentsItemHead {
    ///The digest of the head's promotion.
    pub digest: Digest,
    ///The digest of the index the channel is at.
    pub index: Digest,
}
///A promotion, its signed claim whole.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FollowReleasesAnswerComponentsItemMovesItem {
    ///The digest of the promotion's envelope.
    pub digest: Digest,
    pub envelope: Envelope,
    ///The digest of the index the channel moved to.
    pub index: Digest,
    ///The digest of the promotion it follows, or null for the chain's first.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub predecessor: ::std::option::Option<::std::string::String>,
}
///A version, as its first publish gave it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FollowReleasesAnswerComponentsItemVersionsItem {
    ///The digest of the version's index.
    pub index: Digest,
    ///What the version's notes were rendered from, or null where its publish gave none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub notes: ::std::option::Option<
        FollowReleasesAnswerComponentsItemVersionsItemNotes,
    >,
    ///When the version was published, in RFC 3339.
    pub published_at: ::std::string::String,
    ///The landed revision the version was published from.
    pub revision: Revision,
    ///The tag the version was claimed under in the history.
    pub tag: ::std::string::String,
    ///The version, as timber derived it from the history.
    pub version: ::std::string::String,
}
///What the version's notes were rendered from, or null where its publish gave none.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FollowReleasesAnswerComponentsItemVersionsItemNotes {
    ///Each commit the notes were rendered from, in the order the history gives them.
    pub commits: ::std::vec::Vec<Revision>,
    ///The last release tag, as the history spells it, or null where there is none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub last: ::std::option::Option<::std::string::String>,
}
///A signed record of the repository's policy, its signed claim whole. The claim names each root file by its digest, and the record holds the bytes of no file.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FollowReleasesAnswerPolicyRecordsItem {
    ///The branch whose policy the record is of.
    pub branch: ::std::string::String,
    ///The digest of the record's envelope.
    pub digest: Digest,
    pub envelope: Envelope,
    ///`landing` for the timber workflow's record of a policy's landing, and `approval` for a member's approval of a policy.
    pub kind: FollowReleasesAnswerPolicyRecordsItemKind,
    ///The digest of the policy file at the revision, by which the publishing drive's registry gives its bytes.
    pub policy: Digest,
    ///The revision whose policy the record is of.
    pub revision: Revision,
}
///`landing` for the timber workflow's record of a policy's landing, and `approval` for a member's approval of a policy.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum FollowReleasesAnswerPolicyRecordsItemKind {
    #[serde(rename = "landing")]
    Landing,
    #[serde(rename = "approval")]
    Approval,
}
///A host reads a followed repository's releases under its drive's follow.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct FollowReleasesRequest {
    ///The following drive's id.
    pub drive: Drive,
    ///The follow's id, as the following drive holds it.
    pub follow: Follow,
    ///The followed repository, owner/name, as timber's events name it, in any case.
    pub repository: Repository,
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
///The join the ledger holds for the entry: its number in the ledger's log and when it was written, alike for a first write and a second delivery.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct JoinAnswer {
    ///When the event was written, in RFC 3339.
    pub at: ::std::string::String,
    ///The event's number in the ledger's log.
    pub number: i64,
}
///A host carries the entry that joins its local trust domain to its Account, once it carried the domain's ledger whole: the fields of a `v3.LocalDomainJoined` but `at`, which the ledger writes.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct JoinRequest {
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
    pub size: LedgerSize,
}
///When a code lapses, in RFC 3339.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct LapsesAt(pub ::std::string::String);
impl ::std::ops::Deref for LapsesAt {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<LapsesAt> for ::std::string::String {
    fn from(value: LapsesAt) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for LapsesAt {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The size of a ledger: the number of its last entry, at least 1.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct LedgerSize(pub i64);
impl ::std::ops::Deref for LedgerSize {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<LedgerSize> for i64 {
    fn from(value: LedgerSize) -> Self {
        value.0
    }
}
impl ::std::convert::From<i64> for LedgerSize {
    fn from(value: i64) -> Self {
        Self(value)
    }
}
///An entry of a host's ledger, as timber wrote it in the local domain's own ledger: its number and its parent's, its event's name and arguments, and the client and the session that wrote it, the fields its leaf is the hash of.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct LocalEntry {
    ///The event's arguments, as its schema of the ledger gives them.
    pub args: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    ///The id of the client that wrote the entry.
    pub client: ::std::string::String,
    ///The entry's event, by its versioned name, as `v2.LocalDomainMade`.
    pub name: ::std::string::String,
    ///The entry's number in the domain's ledger, from 1.
    pub number: i64,
    ///The number of the entry before it, 0 for the first.
    pub parent: i64,
    ///The id of the session that wrote the entry.
    pub session: ::std::string::String,
}
///The copy of the host's ledger the Account's ledger keeps after the page: its size and the digest of its last leaf, alike for a page written and one sent again.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct LocalLedgerAnswer {
    ///The local domain, by its digest.
    pub domain: Digest,
    ///The digest of that entry, the leaf of the entry `size` numbers.
    pub head: Digest,
    ///The number of the last entry the copy holds.
    pub size: LedgerSize,
}
///A host carries a page of its local trust domain's ledger to its Account's ledger, which keeps it whole beside its own log, from the domain's first entry, in the order of the host's ledger: the domain and from 1 to 256 of its entries.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct LocalLedgerRequest {
    ///The local domain, by its digest: the leaf of its ledger's first entry, a `v2.LocalDomainMade`, which is its owner's id.
    pub domain: Digest,
    ///The page's entries, in the order of their numbers: each one after the last the Account's ledger keeps of the domain, or one it keeps already.
    pub entries: ::std::vec::Vec<LocalEntry>,
}
///The machine's key event the ledger holds for the entry: its number in the ledger's log and when it was written, alike for a first write and a second delivery.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct MachineKeyAnswer {
    ///When the event was written, in RFC 3339.
    pub at: ::std::string::String,
    ///The event's number in the ledger's log.
    pub number: i64,
}
///A host carries an owner's signed entry that registers or revokes a machine's key in its Account's ledger: the entry's kind and the event's fields but `at`, which the ledger writes.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct MachineKeyRequest {
    ///The owner who signed it, its maker.
    pub by: ::std::string::String,
    ///Whether the entry registers the machine's key or revokes it: `registered`, a `v2.MachineKeyRegistered`, or `revoked`, a `v2.MachineKeyRevoked`.
    pub entry: MachineKeyRequestEntry,
    ///The digest of that entry, the leaf of the entry `size` numbers, so that an entry signed over a cut or another log shows.
    pub head: ::std::string::String,
    ///The machine's key in OpenSSH's form: an `ssh-ed25519` key, or an `ecdsa-sha2-nistp256` key in AWS KMS; of a revocation, the revoked key, as its registration names it.
    pub key: ::std::string::String,
    ///The ARN of the key in AWS KMS, given for an `ecdsa-sha2-nistp256` key alone.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub kms: ::std::option::Option<::std::string::String>,
    ///The machine whose key it is, by its name in its domain.
    pub machine: ::std::string::String,
    ///The digest of the machine's previous key event, the leaf of its entry; absent from the machine's first registration, and required of a revocation.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub previous: ::std::option::Option<::std::string::String>,
    ///The entry, signed by a key that stands for the signer: an `sshsig` in `timber-key` over the lines `timber-key/1`, `machine-registered`, the domain's digest, the machine, the key, `kms` or an empty line, `previous` or an empty line, `size`, `head` and `by`; or, of a revocation, `timber-key/1`, `machine-revoked`, the domain's digest, the machine, the key, `previous`, `size`, `head` and `by`.
    pub signature: ::std::string::String,
    ///The number of the last entry of the ledger that the signer read: the head the entry was signed at.
    pub size: i64,
}
///Whether the entry registers the machine's key or revokes it: `registered`, a `v2.MachineKeyRegistered`, or `revoked`, a `v2.MachineKeyRevoked`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum MachineKeyRequestEntry {
    #[serde(rename = "registered")]
    Registered,
    #[serde(rename = "revoked")]
    Revoked,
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
///A person's key in OpenSSH's form: a security key's or a passkey's, `sk-ecdsa-sha2-nistp256@openssh.com` or `sk-ssh-ed25519@openssh.com`, a space and the base64 of its blob, or a plain `ssh-ed25519` key, `ssh-ed25519`, a space and the base64 of its 32 bytes, each with no comment. The call takes a plain key, and the ledger refuses one until an owner of its Account allows it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct MemberKey(pub ::std::string::String);
impl ::std::ops::Deref for MemberKey {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<MemberKey> for ::std::string::String {
    fn from(value: MemberKey) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for MemberKey {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The member's key event the ledger holds for the entry: its number in the ledger's log and when it was written, alike for a first write and a second delivery.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct MemberKeyAnswer {
    ///When the event was written, in RFC 3339.
    pub at: ::std::string::String,
    ///The event's number in the ledger's log.
    pub number: i64,
}
///A host carries a member's signed entry that registers a later key of theirs, or revokes a key of a member, in its Account's ledger: the entry's kind and the event's fields but `at`, which the ledger writes. The host signs nothing of it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct MemberKeyRequest {
    ///The member who revoked it, who asked for it: the member themselves, or a member who may revoke any member's key; of a revocation alone.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub by: ::std::option::Option<Member>,
    ///The passkey's credential id, where the key is a passkey; of a registration alone.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub credential: ::std::option::Option<Credential>,
    ///Whether the entry registers the member's key or revokes it: `registered`, a `v1.MemberKeyRegistered`, which holds `possession` and no `by`; or `revoked`, a `v1.MemberKeyRevoked`, which holds `by` and no `credential` or `possession`.
    pub entry: MemberKeyRequestEntry,
    ///Of a registration, the new key in OpenSSH's form, a security key's or a passkey's; of a revocation, the revoked key, as its registration names it.
    pub key: MemberKey,
    ///The member whose key it is: of a registration, who asked for it; of a revocation, whose key it revokes.
    pub member: Member,
    ///The new key's own signature, that its member holds it: an `sshsig` in `timber-key` over the lines `timber-key/1`, `holds`, the member and the key; of a registration alone.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub possession: ::std::option::Option<Sshsig>,
    ///The digest of the member's previous key event, the leaf of its entry: the place in the member's chain the entry was signed for.
    pub previous: Digest,
    ///The entry, signed by a key that stands for its maker, the member of a registration or the revoker of a revocation: an `sshsig` in `timber-key` over the lines `timber-key/1`, `registered`, the domain's digest, the member, the key, the credential or an empty line, and `previous`; or, of a revocation, `timber-key/1`, `revoked`, the domain's digest, the member, the key, `previous` and `by`.
    pub signature: Sshsig,
}
///Whether the entry registers the member's key or revokes it: `registered`, a `v1.MemberKeyRegistered`, which holds `possession` and no `by`; or `revoked`, a `v1.MemberKeyRevoked`, which holds `by` and no `credential` or `possession`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum MemberKeyRequestEntry {
    #[serde(rename = "registered")]
    Registered,
    #[serde(rename = "revoked")]
    Revoked,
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
    #[serde(rename = "follow")]
    Follow,
    #[serde(rename = "repository")]
    Repository,
    #[serde(rename = "unreachable")]
    Unreachable,
    #[serde(rename = "behind")]
    Behind,
    #[serde(rename = "entry")]
    Entry,
    #[serde(rename = "drive")]
    Drive,
    #[serde(rename = "issuer")]
    Issuer,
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
///A commit, as git names it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Revision(pub ::std::string::String);
impl ::std::ops::Deref for Revision {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Revision> for ::std::string::String {
    fn from(value: Revision) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Revision {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A sign-in code as a person reads it: eight letters of `BCDFGHJKLMNPQRSTVWXZ`, two groups of four joined by `-`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct SignInCode(pub ::std::string::String);
impl ::std::ops::Deref for SignInCode {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<SignInCode> for ::std::string::String {
    fn from(value: SignInCode) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for SignInCode {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A new sign-in code: the code the person confirms, the secret the machine trades for its attach code, the confirm page and its link with the code, when the code lapses, and how often to ask.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct SignInCodeAnswer {
    ///The confirm page at the address the call reached, an absolute URL.
    pub address: ::std::string::String,
    pub code: SignInCode,
    ///How many seconds the machine waits between its asks for the attach code.
    pub interval: i64,
    pub lapses_at: LapsesAt,
    ///The confirm page with the code, an absolute URL, which the machine may open in the person's browser.
    pub link: ::std::string::String,
    pub secret: SignInSecret,
}
///A machine that holds no credential yet asks for a sign-in code, by its name alone.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct SignInCodeRequest {
    ///The name of the machine, which the confirm page shows the person.
    pub machine: ::std::string::String,
}
///A sign-in code's secret, which only the machine that asked for it holds: 32 random bytes in base64url without padding, 43 characters.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct SignInSecret(pub ::std::string::String);
impl ::std::ops::Deref for SignInSecret {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<SignInSecret> for ::std::string::String {
    fn from(value: SignInSecret) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for SignInSecret {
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
///A sync token for one store, and when it ends; for timber's store of a drive, the drive's registry too.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct SyncTokenAnswer {
    pub expires_at: ExpiresAt,
    ///The drive's registry, which timber publishes the drive's versions to, given for timber's store alone: null where the drive has none, and its host keeps its versions on its own disk.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub registry: ::std::option::Option<SyncTokenAnswerRegistry>,
    ///The store's id.
    pub store: ::std::string::String,
    ///The sync token, a secret.
    pub token: ::std::string::String,
}
///The drive's registry, which timber publishes the drive's versions to, given for timber's store alone: null where the drive has none, and its host keeps its versions on its own disk.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct SyncTokenAnswerRegistry {
    ///Whether it is the hosted registry, which a host reaches with its key and a job with its forge token; another registry is reached with the caller's own credential.
    pub hosted: bool,
    ///The registry's name, its host and path, as the OCI distribution's names take it.
    pub name: ::std::string::String,
    ///The drive's path in the registry, its path name.
    pub path: ::std::string::String,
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
    number: 7,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"The definitions that version 7's bodies share: version 6's, and a sign-in code, its secret and its lapse, of a machine's sign-in.\",\n  \"$defs\": {\n    \"repository\": {\n      \"description\": \"A repository's address, owner/name.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[A-Za-z0-9._-]+/[A-Za-z0-9._-]+$\"\n    },\n    \"expires_at\": {\n      \"description\": \"When a token ends, in RFC 3339.\",\n      \"type\": \"string\"\n    },\n    \"fingerprint\": {\n      \"description\": \"The SHA-256 of the file's bytes, 64 lowercase hexadecimal characters.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"size\": {\n      \"description\": \"The file's size in bytes.\",\n      \"type\": \"integer\",\n      \"minimum\": 0,\n      \"maximum\": 9007199254740991\n    },\n    \"store\": {\n      \"description\": \"A store's name, a lowercase letter and then at most 31 lowercase letters and digits.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[a-z][a-z0-9]{0,31}$\"\n    },\n    \"drive\": {\n      \"description\": \"A drive's id.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[A-Za-z0-9_-]{1,64}$\"\n    },\n    \"follow\": {\n      \"description\": \"A follow's id, as its drive made it: a version 4 UUID in lowercase.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"channel\": {\n      \"description\": \"A channel, by its name under its component: 1 to 64 letters, digits, `.`, `_` or `-`.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[A-Za-z0-9._-]{1,64}$\"\n    },\n    \"digest\": {\n      \"description\": \"A digest, `sha256:` and 64 lowercase hexadecimal digits.\",\n      \"type\": \"string\",\n      \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n    },\n    \"envelope\": {\n      \"description\": \"A signed claim's envelope whole, as its host pushed it: the base64 of its canonical JSON, the bytes whose SHA-256 is its digest.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"pattern\": \"^[A-Za-z0-9+/]*={0,2}$\"\n    },\n    \"revision\": {\n      \"description\": \"A commit, as git names it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"member\": {\n      \"description\": \"A member, by the id the cloud minted for them: mbr- and a UUID in lower case.\",\n      \"type\": \"string\",\n      \"pattern\": \"^mbr-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$\"\n    },\n    \"sshsig\": {\n      \"description\": \"A person's signature: an armored `sshsig`, as `ssh-keygen -Y sign` writes it, each line of base64 at most 76 characters, at most 4,096 characters in all.\",\n      \"type\": \"string\",\n      \"maxLength\": 4096,\n      \"pattern\": \"^-----BEGIN SSH SIGNATURE-----\\n(?:[A-Za-z0-9+/=]{1,76}\\n)+-----END SSH SIGNATURE-----\\n?$\"\n    },\n    \"ledger_size\": {\n      \"description\": \"The size of a ledger: the number of its last entry, at least 1.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"local_entry\": {\n      \"description\": \"An entry of a host's ledger, as timber wrote it in the local domain's own ledger: its number and its parent's, its event's name and arguments, and the client and the session that wrote it, the fields its leaf is the hash of.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"number\",\n        \"parent\",\n        \"name\",\n        \"args\",\n        \"client\",\n        \"session\"\n      ],\n      \"properties\": {\n        \"number\": {\n          \"description\": \"The entry's number in the domain's ledger, from 1.\",\n          \"type\": \"integer\",\n          \"minimum\": 1,\n          \"maximum\": 9007199254740991\n        },\n        \"parent\": {\n          \"description\": \"The number of the entry before it, 0 for the first.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"name\": {\n          \"description\": \"The entry's event, by its versioned name, as `v2.LocalDomainMade`.\",\n          \"type\": \"string\",\n          \"pattern\": \"^v[0-9]+\\\\.[A-Z][A-Za-z0-9]{0,63}$\"\n        },\n        \"args\": {\n          \"description\": \"The event's arguments, as its schema of the ledger gives them.\",\n          \"type\": \"object\",\n          \"additionalProperties\": {}\n        },\n        \"client\": {\n          \"description\": \"The id of the client that wrote the entry.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 256\n        },\n        \"session\": {\n          \"description\": \"The id of the session that wrote the entry.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 256\n        }\n      }\n    },\n    \"member_key\": {\n      \"description\": \"A person's key in OpenSSH's form: a security key's or a passkey's, `sk-ecdsa-sha2-nistp256@openssh.com` or `sk-ssh-ed25519@openssh.com`, a space and the base64 of its blob, or a plain `ssh-ed25519` key, `ssh-ed25519`, a space and the base64 of its 32 bytes, each with no comment. The call takes a plain key, and the ledger refuses one until an owner of its Account allows it.\",\n      \"type\": \"string\",\n      \"pattern\": \"^((sk-ecdsa-sha2-nistp256|sk-ssh-ed25519)@openssh\\\\.com [A-Za-z0-9+/]+={0,2}|ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI[A-Za-z0-9+/]{43})$\"\n    },\n    \"credential\": {\n      \"description\": \"A passkey's credential id in base64url with no padding: 1 to 1364 characters, the most that WebAuthn's 1,023 bytes give.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 1364,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    },\n    \"sign_in_code\": {\n      \"description\": \"A sign-in code as a person reads it: eight letters of `BCDFGHJKLMNPQRSTVWXZ`, two groups of four joined by `-`.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[BCDFGHJKLMNPQRSTVWXZ]{4}-[BCDFGHJKLMNPQRSTVWXZ]{4}$\"\n    },\n    \"sign_in_secret\": {\n      \"description\": \"A sign-in code's secret, which only the machine that asked for it holds: 32 random bytes in base64url without padding, 43 characters.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[A-Za-z0-9_-]{43}$\"\n    },\n    \"lapses_at\": {\n      \"description\": \"When a code lapses, in RFC 3339.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "AgentIdentityAnswer",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"An agent's identity, a JWT the cloud signed with RS256, and when it ends.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"token\", \"expires_at\"],\n  \"properties\": {\n    \"token\": {\n      \"description\": \"The identity, a JWT whose subject names the drive and the phase, a secret.\",\n      \"type\": \"string\"\n    },\n    \"expires_at\": { \"$ref\": \"shared.schema.json#/$defs/expires_at\" }\n  },\n  \"examples\": [\n    {\n      \"token\": \"eyJhbGciOiJSUzI1NiIsInR5cCI6IkpXVCIsImtpZCI6ImFiYyJ9.eyJzdWIiOiJkcml2ZTo3YzllNjY3OS03NDI1LTQwZGUtOTQ0Yi1lMDdmYzFmOTBhZTc6cGhhc2U6b3BlcmF0aW9uIn0.c2lnbmF0dXJl\",\n      \"expires_at\": \"2026-12-15T10:10:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "AgentIdentityRequest",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A host asks for the identity of one agent, by its drive, its phase, its place and its task, for one audience.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"drive\", \"phase\", \"place\", \"task\", \"audience\"],\n  \"properties\": {\n    \"drive\": {\n      \"description\": \"The id of the drive the agent works on, a drive of the host's account.\",\n      \"$ref\": \"shared.schema.json#/$defs/drive\"\n    },\n    \"phase\": {\n      \"description\": \"The phase the agent runs in, whose user the host gives the identity to alone.\",\n      \"type\": \"string\",\n      \"enum\": [\"inception\", \"construction\", \"operation\"]\n    },\n    \"place\": {\n      \"description\": \"The agent's place, by its name: a letter or a digit and then at most 127 letters, digits, `.`, `_` or `-`.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[A-Za-z0-9][A-Za-z0-9._-]{0,127}$\"\n    },\n    \"task\": {\n      \"description\": \"The agent's task, in words.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 500\n    },\n    \"audience\": {\n      \"description\": \"The relying party the identity is for, as it names itself, such as `sts.amazonaws.com`.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 255\n    }\n  },\n  \"examples\": [\n    {\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"phase\": \"operation\",\n      \"place\": \"change--the-console-lists-each-drives-captures\",\n      \"task\": \"make and remove a scratch organization in WorkOS staging\",\n      \"audience\": \"sts.amazonaws.com\"\n    },\n    {\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"phase\": \"construction\",\n      \"place\": \"change--the-cloud-issues-each-agents-identity\",\n      \"task\": \"build the identity's ask and its tests\",\n      \"audience\": \"api://AzureADTokenExchange\"\n    }\n  ]\n}\n",
        ),
        (
            "AttachAnswer",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The host attached, its account and the account's drives, each with its stores.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"host\", \"account\", \"drives\"],\n  \"properties\": {\n    \"host\": {\n      \"description\": \"The host's id: hst- and the first 32 hex digits of the SHA-256 digest of its key's bytes.\",\n      \"type\": \"string\"\n    },\n    \"account\": { \"description\": \"The account's id.\", \"type\": \"string\" },\n    \"drives\": {\n      \"description\": \"Each drive of the account, in the order the account made them.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"description\": \"A drive of the account, by its id and its name, with the stores the cloud keeps for it.\",\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"id\", \"stores\"],\n        \"properties\": {\n          \"id\": { \"description\": \"The drive's id.\", \"type\": \"string\" },\n          \"name\": {\n            \"description\": \"The drive's name, left out once its text is erased.\",\n            \"type\": \"string\"\n          },\n          \"stores\": {\n            \"description\": \"Each store the cloud keeps for the drive and whose schema it publishes, by its name, each once, in the order of the cloud's list of stores.\",\n            \"type\": \"array\",\n            \"items\": { \"$ref\": \"shared.schema.json#/$defs/store\" }\n          }\n        }\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"host\": \"hst-21fe31dfa154a261626bf854046fd227\",\n      \"account\": \"acct-1\",\n      \"drives\": [\n        {\n          \"id\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n          \"name\": \"atlas\",\n          \"stores\": [\"flume\", \"sluice\", \"boom\", \"millpond\", \"timber\", \"rollway\"]\n        },\n        {\n          \"id\": \"16fd2706-8baf-433b-82eb-8c7fada847da\",\n          \"name\": \"boreas\",\n          \"stores\": [\"flume\", \"sluice\", \"boom\", \"millpond\", \"timber\", \"rollway\"]\n        }\n      ]\n    },\n    {\n      \"host\": \"hst-21fe31dfa154a261626bf854046fd227\",\n      \"account\": \"acct-1\",\n      \"drives\": [\n        {\n          \"id\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n          \"stores\": [\"flume\", \"sluice\", \"boom\", \"millpond\", \"timber\", \"rollway\"]\n        }\n      ]\n    },\n    { \"host\": \"hst-21fe31dfa154a261626bf854046fd227\", \"account\": \"acct-1\", \"drives\": [] }\n  ]\n}\n",
        ),
        (
            "AttachCodeAnswer",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A sign-in code's attach code: none while the code waits, with the sign-in code's lapse; once a member confirmed it, the attach code of that member and the account they chose, with the attach code's lapse.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"code\", \"lapses_at\"],\n  \"properties\": {\n    \"code\": {\n      \"description\": \"The attach code, `bda1.<account>.<id>.<secret>`, a secret, the secret the machine's own; or null while the code waits.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^bda1\\\\.[^.\\\\s]+\\\\.[^.\\\\s]+\\\\.[A-Za-z0-9_-]{43}$\"\n    },\n    \"lapses_at\": { \"$ref\": \"shared.schema.json#/$defs/lapses_at\" }\n  },\n  \"examples\": [\n    { \"code\": null, \"lapses_at\": \"2026-12-18T10:10:00Z\" },\n    {\n      \"code\": \"bda1.acct-1.0b8f6c1e-9a4d-4c2b-8f3e-1d2c3b4a5f60.EHGqGMuuhKO-l_RujelX7Y8G0-bqh8PfLLQwUzv62ew\",\n      \"lapses_at\": \"2026-12-18T10:14:30Z\"\n    }\n  ]\n}\n",
        ),
        (
            "AttachCodeRequest",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A machine asks for the attach code of its sign-in code, by the code's secret alone.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"secret\"],\n  \"properties\": {\n    \"secret\": { \"$ref\": \"shared.schema.json#/$defs/sign_in_secret\" }\n  },\n  \"examples\": [{ \"secret\": \"EHGqGMuuhKO-l_RujelX7Y8G0-bqh8PfLLQwUzv62ew\" }]\n}\n",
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
            "FollowReleasesAnswer",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A followed repository's releases on the follow's channel: for each component whose channel a promotion moved, the channel's head, each signed move of its chain from the first to the head, and each version those moves name; and each signed record of the repository's policy, whatever the channel.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"repository\", \"channel\", \"components\", \"policy_records\"],\n  \"properties\": {\n    \"repository\": {\n      \"description\": \"The repository, as the call named it.\",\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    },\n    \"channel\": {\n      \"description\": \"The channel the follow names.\",\n      \"$ref\": \"shared.schema.json#/$defs/channel\"\n    },\n    \"components\": {\n      \"description\": \"Each component of the repository whose channel a promotion moved, in the order of the components' names.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"description\": \"One component's releases on the channel.\",\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"component\", \"head\", \"moves\", \"versions\"],\n        \"properties\": {\n          \"component\": {\n            \"description\": \"The component, as its repository declares it.\",\n            \"type\": \"string\",\n            \"minLength\": 1\n          },\n          \"head\": {\n            \"description\": \"The channel's head: the index it is at and its promotion's digest.\",\n            \"type\": \"object\",\n            \"additionalProperties\": false,\n            \"required\": [\"index\", \"digest\"],\n            \"properties\": {\n              \"index\": {\n                \"description\": \"The digest of the index the channel is at.\",\n                \"$ref\": \"shared.schema.json#/$defs/digest\"\n              },\n              \"digest\": {\n                \"description\": \"The digest of the head's promotion.\",\n                \"$ref\": \"shared.schema.json#/$defs/digest\"\n              }\n            }\n          },\n          \"moves\": {\n            \"description\": \"Each promotion of the channel's chain, walked back from the head by predecessor, from the first the cloud holds to the head.\",\n            \"type\": \"array\",\n            \"items\": {\n              \"description\": \"A promotion, its signed claim whole.\",\n              \"type\": \"object\",\n              \"additionalProperties\": false,\n              \"required\": [\"index\", \"digest\", \"predecessor\", \"envelope\"],\n              \"properties\": {\n                \"index\": {\n                  \"description\": \"The digest of the index the channel moved to.\",\n                  \"$ref\": \"shared.schema.json#/$defs/digest\"\n                },\n                \"digest\": {\n                  \"description\": \"The digest of the promotion's envelope.\",\n                  \"$ref\": \"shared.schema.json#/$defs/digest\"\n                },\n                \"predecessor\": {\n                  \"description\": \"The digest of the promotion it follows, or null for the chain's first.\",\n                  \"type\": [\"string\", \"null\"],\n                  \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n                },\n                \"envelope\": { \"$ref\": \"shared.schema.json#/$defs/envelope\" }\n              }\n            }\n          },\n          \"versions\": {\n            \"description\": \"Each version a move names, once, in the order of the moves; none for an index that no publish names.\",\n            \"type\": \"array\",\n            \"items\": {\n              \"description\": \"A version, as its first publish gave it.\",\n              \"type\": \"object\",\n              \"additionalProperties\": false,\n              \"required\": [\"version\", \"tag\", \"revision\", \"index\", \"published_at\", \"notes\"],\n              \"properties\": {\n                \"version\": {\n                  \"description\": \"The version, as timber derived it from the history.\",\n                  \"type\": \"string\",\n                  \"minLength\": 1\n                },\n                \"tag\": {\n                  \"description\": \"The tag the version was claimed under in the history.\",\n                  \"type\": \"string\",\n                  \"minLength\": 1\n                },\n                \"revision\": {\n                  \"description\": \"The landed revision the version was published from.\",\n                  \"$ref\": \"shared.schema.json#/$defs/revision\"\n                },\n                \"index\": {\n                  \"description\": \"The digest of the version's index.\",\n                  \"$ref\": \"shared.schema.json#/$defs/digest\"\n                },\n                \"published_at\": {\n                  \"description\": \"When the version was published, in RFC 3339.\",\n                  \"type\": \"string\",\n                  \"format\": \"date-time\"\n                },\n                \"notes\": {\n                  \"description\": \"What the version's notes were rendered from, or null where its publish gave none.\",\n                  \"type\": [\"object\", \"null\"],\n                  \"additionalProperties\": false,\n                  \"required\": [\"last\", \"commits\"],\n                  \"properties\": {\n                    \"last\": {\n                      \"description\": \"The last release tag, as the history spells it, or null where there is none.\",\n                      \"type\": [\"string\", \"null\"]\n                    },\n                    \"commits\": {\n                      \"description\": \"Each commit the notes were rendered from, in the order the history gives them.\",\n                      \"type\": \"array\",\n                      \"items\": { \"$ref\": \"shared.schema.json#/$defs/revision\" }\n                    }\n                  }\n                }\n              }\n            }\n          }\n        }\n      }\n    },\n    \"policy_records\": {\n      \"description\": \"Each signed record of the repository's policy that the publishing drive's timber store holds, on any branch, in the order the store recorded them; empty where it holds none. The cloud verifies none of them.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"description\": \"A signed record of the repository's policy, its signed claim whole. The claim names each root file by its digest, and the record holds the bytes of no file.\",\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"kind\", \"branch\", \"revision\", \"policy\", \"digest\", \"envelope\"],\n        \"properties\": {\n          \"kind\": {\n            \"description\": \"`landing` for the timber workflow's record of a policy's landing, and `approval` for a member's approval of a policy.\",\n            \"enum\": [\"landing\", \"approval\"]\n          },\n          \"branch\": {\n            \"description\": \"The branch whose policy the record is of.\",\n            \"type\": \"string\",\n            \"minLength\": 1\n          },\n          \"revision\": {\n            \"description\": \"The revision whose policy the record is of.\",\n            \"$ref\": \"shared.schema.json#/$defs/revision\"\n          },\n          \"policy\": {\n            \"description\": \"The digest of the policy file at the revision, by which the publishing drive's registry gives its bytes.\",\n            \"$ref\": \"shared.schema.json#/$defs/digest\"\n          },\n          \"digest\": {\n            \"description\": \"The digest of the record's envelope.\",\n            \"$ref\": \"shared.schema.json#/$defs/digest\"\n          },\n          \"envelope\": { \"$ref\": \"shared.schema.json#/$defs/envelope\" }\n        }\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"repository\": \"madswan/atlas\",\n      \"channel\": \"beta\",\n      \"components\": [\n        {\n          \"component\": \"web\",\n          \"head\": {\n            \"index\": \"sha256:4300430043004300430043004300430043004300430043004300430043004300\",\n            \"digest\": \"sha256:be03be03be03be03be03be03be03be03be03be03be03be03be03be03be03be03\"\n          },\n          \"moves\": [\n            {\n              \"index\": \"sha256:4200420042004200420042004200420042004200420042004200420042004200\",\n              \"digest\": \"sha256:be02be02be02be02be02be02be02be02be02be02be02be02be02be02be02be02\",\n              \"predecessor\": null,\n              \"envelope\": \"eyJwYXlsb2FkX3R5cGUiOiJhcHBsaWNhdGlvbi92bmQuaW4tdG90bytqc29uIn0=\"\n            },\n            {\n              \"index\": \"sha256:4300430043004300430043004300430043004300430043004300430043004300\",\n              \"digest\": \"sha256:be03be03be03be03be03be03be03be03be03be03be03be03be03be03be03be03\",\n              \"predecessor\": \"sha256:be02be02be02be02be02be02be02be02be02be02be02be02be02be02be02be02\",\n              \"envelope\": \"eyJwYXlsb2FkX3R5cGUiOiJhcHBsaWNhdGlvbi92bmQuaW4tdG90bytqc29uIn0=\"\n            }\n          ],\n          \"versions\": [\n            {\n              \"version\": \"0.42.0\",\n              \"tag\": \"web-v0.42.0\",\n              \"revision\": \"4200420042004200420042004200420042004200\",\n              \"index\": \"sha256:4200420042004200420042004200420042004200420042004200420042004200\",\n              \"published_at\": \"2026-12-09T11:31:00Z\",\n              \"notes\": null\n            },\n            {\n              \"version\": \"0.43.0\",\n              \"tag\": \"web-v0.43.0\",\n              \"revision\": \"4300430043004300430043004300430043004300\",\n              \"index\": \"sha256:4300430043004300430043004300430043004300430043004300430043004300\",\n              \"published_at\": \"2026-12-09T12:31:00Z\",\n              \"notes\": {\n                \"last\": \"web-v0.42.0\",\n                \"commits\": [\n                  \"4301430143014301430143014301430143014301\",\n                  \"4302430243024302430243024302430243024302\"\n                ]\n              }\n            }\n          ]\n        }\n      ],\n      \"policy_records\": [\n        {\n          \"kind\": \"landing\",\n          \"branch\": \"main\",\n          \"revision\": \"7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e\",\n          \"policy\": \"sha256:7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c\",\n          \"digest\": \"sha256:8d8d8d8d8d8d8d8d8d8d8d8d8d8d8d8d8d8d8d8d8d8d8d8d8d8d8d8d8d8d8d8d\",\n          \"envelope\": \"eyJwYXlsb2FkX3R5cGUiOiJhcHBsaWNhdGlvbi92bmQuaW4tdG90bytqc29uIn0=\"\n        },\n        {\n          \"kind\": \"approval\",\n          \"branch\": \"main\",\n          \"revision\": \"7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e7e\",\n          \"policy\": \"sha256:7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c7c\",\n          \"digest\": \"sha256:9f9f9f9f9f9f9f9f9f9f9f9f9f9f9f9f9f9f9f9f9f9f9f9f9f9f9f9f9f9f9f9f\",\n          \"envelope\": \"eyJwYXlsb2FkX3R5cGUiOiJhcHBsaWNhdGlvbi92bmQuaW4tdG90bytqc29uIn0=\"\n        }\n      ]\n    },\n    { \"repository\": \"madswan/atlas\", \"channel\": \"edge\", \"components\": [], \"policy_records\": [] }\n  ]\n}\n",
        ),
        (
            "FollowReleasesRequest",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A host reads a followed repository's releases under its drive's follow.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"drive\", \"follow\", \"repository\"],\n  \"properties\": {\n    \"drive\": {\n      \"description\": \"The following drive's id.\",\n      \"$ref\": \"shared.schema.json#/$defs/drive\"\n    },\n    \"follow\": {\n      \"description\": \"The follow's id, as the following drive holds it.\",\n      \"$ref\": \"shared.schema.json#/$defs/follow\"\n    },\n    \"repository\": {\n      \"description\": \"The followed repository, owner/name, as timber's events name it, in any case.\",\n      \"$ref\": \"shared.schema.json#/$defs/repository\"\n    }\n  },\n  \"examples\": [\n    {\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"follow\": \"3f2b8c1d-5e6a-4b7c-9d8e-0f1a2b3c4d5e\",\n      \"repository\": \"madswan/atlas\"\n    }\n  ]\n}\n",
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
            "JoinAnswer",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The join the ledger holds for the entry: its number in the ledger's log and when it was written, alike for a first write and a second delivery.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"number\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"number\": {\n      \"description\": \"The event's number in the ledger's log.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"at\": {\n      \"description\": \"When the event was written, in RFC 3339.\",\n      \"type\": \"string\"\n    }\n  },\n  \"examples\": [\n    {\n      \"number\": 4,\n      \"at\": \"2026-12-14T15:05:00.000Z\"\n    }\n  ]\n}\n",
        ),
        (
            "JoinRequest",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A host carries the entry that joins its local trust domain to its Account, once it carried the domain's ledger whole: the fields of a `v3.LocalDomainJoined` but `at`, which the ledger writes.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"domain\",\n    \"size\",\n    \"head\",\n    \"member\",\n    \"signature\",\n    \"countersignature\"\n  ],\n  \"properties\": {\n    \"domain\": {\n      \"description\": \"The local domain, by its digest: the leaf of its ledger's first entry, a `v2.LocalDomainMade`, which is its owner's id.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"size\": {\n      \"description\": \"The number of the last entry of the domain's ledger: the head the join was signed at.\",\n      \"$ref\": \"shared.schema.json#/$defs/ledger_size\"\n    },\n    \"head\": {\n      \"description\": \"The digest of that entry, the leaf of the entry `size` numbers, at which the domain's ledger is frozen.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"member\": {\n      \"description\": \"The member the domain's owner maps to: a member whose role in the ledger attaches hosts, and who countersigned the join.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"signature\": {\n      \"description\": \"The join, signed by a key that stands for the domain's owner at its head: an `sshsig` in `timber-key` over the lines `timber-key/1`, `domain-joined`, the account's domain's digest, the local domain, `size`, `head` and `member`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"countersignature\": {\n      \"description\": \"The join, countersigned by a key that stands for the member in the account's ledger: an `sshsig` in `timber-key` over the lines `timber-key/1`, `member-joined`, the account's domain's digest, the local domain, `size`, `head` and `member`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    }\n  },\n  \"examples\": [\n    {\n      \"domain\": \"sha256:10814bfd875ee988a849931b6e4195e32f6731533141d1a309b899546e720959\",\n      \"size\": 1,\n      \"head\": \"sha256:10814bfd875ee988a849931b6e4195e32f6731533141d1a309b899546e720959\",\n      \"member\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgwK5P5D\\nlTcvqnaH3stugh1L8PqqIXuWM4nbNbFAbz0H8AAAAEc3NoOgAAAAp0aW1iZXIta2V5AAAA\\nAAAAAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQPltYL\\nefZypZyydFDEXCT+tzUQJ8tMCwz+XpatfM3VocVcYOi4s9Yn9uY2Q8gZRTjZ6Sf6w2nsM4\\nlNuEFKY0SwoBAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n      \"countersignature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAH8AAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEE6Pl2MPIyA8XLPG/Mzn7CXlCrsDUHx2yxezyF3iaVIqB32Y1Z\\na7vCNRYJ57nGZRmZLt5NB9wjjvwogWOOLCU8TAAAAARzc2g6AAAACnRpbWJlci1rZXkAAA\\nAAAAAABnNoYTUxMgAAAHkAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNv\\nbQAAAEoAAAAhAL3FgSguClwb/SK21Ay5VuZWFM/yfW1A2cg/BIgUXI/iAAAAIQCgcEZNf5\\njFhGNNADwJ5o8l2d005xRx3W5HP0cq4na1bgEAAAAB\\n-----END SSH SIGNATURE-----\\n\"\n    }\n  ]\n}\n",
        ),
        (
            "LocalLedgerAnswer",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The copy of the host's ledger the Account's ledger keeps after the page: its size and the digest of its last leaf, alike for a page written and one sent again.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"domain\",\n    \"size\",\n    \"head\"\n  ],\n  \"properties\": {\n    \"domain\": {\n      \"description\": \"The local domain, by its digest.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"size\": {\n      \"description\": \"The number of the last entry the copy holds.\",\n      \"$ref\": \"shared.schema.json#/$defs/ledger_size\"\n    },\n    \"head\": {\n      \"description\": \"The digest of that entry, the leaf of the entry `size` numbers.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    }\n  },\n  \"examples\": [\n    {\n      \"domain\": \"sha256:10814bfd875ee988a849931b6e4195e32f6731533141d1a309b899546e720959\",\n      \"size\": 1,\n      \"head\": \"sha256:10814bfd875ee988a849931b6e4195e32f6731533141d1a309b899546e720959\"\n    }\n  ]\n}\n",
        ),
        (
            "LocalLedgerRequest",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A host carries a page of its local trust domain's ledger to its Account's ledger, which keeps it whole beside its own log, from the domain's first entry, in the order of the host's ledger: the domain and from 1 to 256 of its entries.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"domain\",\n    \"entries\"\n  ],\n  \"properties\": {\n    \"domain\": {\n      \"description\": \"The local domain, by its digest: the leaf of its ledger's first entry, a `v2.LocalDomainMade`, which is its owner's id.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"entries\": {\n      \"description\": \"The page's entries, in the order of their numbers: each one after the last the Account's ledger keeps of the domain, or one it keeps already.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"maxItems\": 256,\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/local_entry\"\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"domain\": \"sha256:10814bfd875ee988a849931b6e4195e32f6731533141d1a309b899546e720959\",\n      \"entries\": [\n        {\n          \"number\": 1,\n          \"parent\": 0,\n          \"name\": \"v2.LocalDomainMade\",\n          \"args\": {\n            \"key\": \"sk-ssh-ed25519@openssh.com AAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAIMCuT+Q5U3L6p2h97LboIdS/D6qiF7ljOJ2zWxQG89B/AAAABHNzaDo=\",\n            \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgwK5P5D\\nlTcvqnaH3stugh1L8PqqIXuWM4nbNbFAbz0H8AAAAEc3NoOgAAAAp0aW1iZXIta2V5AAAA\\nAAAAAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQE2Y9r\\ngQDertNLOJzJLZghl9NP2+MuyOITAHKnPYepy5iH69ZnX5jtwyrV5bpARtLVHRtye6Pz9E\\nfuPd45QzrgQBAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\",\n            \"at\": \"2026-12-14T15:00:00Z\"\n          },\n          \"client\": \"timber-init\",\n          \"session\": \"local\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "MachineKeyAnswer",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The machine's key event the ledger holds for the entry: its number in the ledger's log and when it was written, alike for a first write and a second delivery.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"number\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"number\": {\n      \"description\": \"The event's number in the ledger's log.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"at\": {\n      \"description\": \"When the event was written, in RFC 3339.\",\n      \"type\": \"string\"\n    }\n  },\n  \"examples\": [\n    {\n      \"number\": 3,\n      \"at\": \"2026-12-13T10:00:00.000Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MachineKeyRequest",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A host carries an owner's signed entry that registers or revokes a machine's key in its Account's ledger: the entry's kind and the event's fields but `at`, which the ledger writes.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"entry\",\n    \"machine\",\n    \"key\",\n    \"size\",\n    \"head\",\n    \"by\",\n    \"signature\"\n  ],\n  \"properties\": {\n    \"entry\": {\n      \"description\": \"Whether the entry registers the machine's key or revokes it: `registered`, a `v2.MachineKeyRegistered`, or `revoked`, a `v2.MachineKeyRevoked`.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"registered\",\n        \"revoked\"\n      ]\n    },\n    \"machine\": {\n      \"description\": \"The machine whose key it is, by its name in its domain.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[a-z][a-z0-9-]{0,62}$\"\n    },\n    \"key\": {\n      \"description\": \"The machine's key in OpenSSH's form: an `ssh-ed25519` key, or an `ecdsa-sha2-nistp256` key in AWS KMS; of a revocation, the revoked key, as its registration names it.\",\n      \"type\": \"string\",\n      \"pattern\": \"^(ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI[A-Za-z0-9+/]{43}|ecdsa-sha2-nistp256 AAAAE2VjZHNhLXNoYTItbmlzdHAyNTYAAAAIbmlzdHAyNTYAAABBB[A-Za-z0-9+/]{85}[AEIMQUYcgkosw048]=)$\"\n    },\n    \"kms\": {\n      \"description\": \"The ARN of the key in AWS KMS, given for an `ecdsa-sha2-nistp256` key alone.\",\n      \"type\": \"string\",\n      \"pattern\": \"^arn:aws:kms:[a-z]{2}(-[a-z]+)+-[0-9]+:[0-9]{12}:key/([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}|mrk-[0-9a-f]{32})$\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the machine's previous key event, the leaf of its entry; absent from the machine's first registration, and required of a revocation.\",\n      \"type\": \"string\",\n      \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n    },\n    \"size\": {\n      \"description\": \"The number of the last entry of the ledger that the signer read: the head the entry was signed at.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"head\": {\n      \"description\": \"The digest of that entry, the leaf of the entry `size` numbers, so that an entry signed over a cut or another log shows.\",\n      \"type\": \"string\",\n      \"pattern\": \"^sha256:[0-9a-f]{64}$\"\n    },\n    \"by\": {\n      \"description\": \"The owner who signed it, its maker.\",\n      \"type\": \"string\",\n      \"pattern\": \"^(mbr-[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}|sha256:[0-9a-f]{64})$\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for the signer: an `sshsig` in `timber-key` over the lines `timber-key/1`, `machine-registered`, the domain's digest, the machine, the key, `kms` or an empty line, `previous` or an empty line, `size`, `head` and `by`; or, of a revocation, `timber-key/1`, `machine-revoked`, the domain's digest, the machine, the key, `previous`, `size`, `head` and `by`.\",\n      \"type\": \"string\",\n      \"maxLength\": 4096,\n      \"pattern\": \"^-----BEGIN SSH SIGNATURE-----\\n(?:[A-Za-z0-9+/=]{1,76}\\n)+-----END SSH SIGNATURE-----\\n?$\"\n    }\n  },\n  \"examples\": [\n    {\n      \"entry\": \"registered\",\n      \"machine\": \"deploy\",\n      \"key\": \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIJOaYse+GRobiK8Gxe8sltbtDNxteP9+c9+Qm1R24qps\",\n      \"size\": 12,\n      \"head\": \"sha256:ff176bb6f699145f6da33ae09637120764bfdb8098fd7c32cd290aa4ec1cfb35\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAH8AAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEbV9XxObRuuuaDXHKWnO0ekP1jWn7LrZZQWugyKxMnjybtnZ+\\nUMgH8qsQLVwi3XOcizBdxqmdAXcP0u0fOOkJ2gAAAARzc2g6AAAACnRpbWJlci1rZXkAAA\\nAAAAAABnNoYTUxMgAAAHcAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNv\\nbQAAAEgAAAAgeEnw+7xzDo7ym3mt1PE6Xt3+xg701RPTIIRXVlzo/igAAAAgEHCKbti4GD\\newXoUIBg9od/6Lyo15qaXeibMxUQq86wYBAAAAAQ==\\n-----END SSH SIGNATURE-----\\n\"\n    },\n    {\n      \"entry\": \"revoked\",\n      \"machine\": \"deploy\",\n      \"key\": \"ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIJOaYse+GRobiK8Gxe8sltbtDNxteP9+c9+Qm1R24qps\",\n      \"previous\": \"sha256:d46b820fcfe2c8e59156409ad636d3e21a10eb239a2aee2f6c12362e8b5bd9c2\",\n      \"size\": 15,\n      \"head\": \"sha256:e19f46d0a92076d2de64fce9a9217a2f90f186f0730d491eab14c6efdad53e49\",\n      \"by\": \"mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAH8AAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEbV9XxObRuuuaDXHKWnO0ekP1jWn7LrZZQWugyKxMnjybtnZ+\\nUMgH8qsQLVwi3XOcizBdxqmdAXcP0u0fOOkJ2gAAAARzc2g6AAAACnRpbWJlci1rZXkAAA\\nAAAAAABnNoYTUxMgAAAHgAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNv\\nbQAAAEkAAAAgVI8Ss1qVO9OF1yxvKZ0VenA68XrTZO3tJ4Srdl7aouYAAAAhAOoojXwfa4\\n4Buvnh8BLktpi65j8dbbZMVhOgMIvDrUoVAQAAAAE=\\n-----END SSH SIGNATURE-----\\n\"\n    }\n  ]\n}\n",
        ),
        (
            "MemberKeyAnswer",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"The member's key event the ledger holds for the entry: its number in the ledger's log and when it was written, alike for a first write and a second delivery.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"number\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"number\": {\n      \"description\": \"The event's number in the ledger's log.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"at\": {\n      \"description\": \"When the event was written, in RFC 3339.\",\n      \"type\": \"string\"\n    }\n  },\n  \"examples\": [\n    {\n      \"number\": 7,\n      \"at\": \"2026-12-12T10:15:00.000Z\"\n    }\n  ]\n}\n",
        ),
        (
            "MemberKeyRequest",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A host carries a member's signed entry that registers a later key of theirs, or revokes a key of a member, in its Account's ledger: the entry's kind and the event's fields but `at`, which the ledger writes. The host signs nothing of it.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"entry\",\n    \"member\",\n    \"key\",\n    \"previous\",\n    \"signature\"\n  ],\n  \"properties\": {\n    \"entry\": {\n      \"description\": \"Whether the entry registers the member's key or revokes it: `registered`, a `v1.MemberKeyRegistered`, which holds `possession` and no `by`; or `revoked`, a `v1.MemberKeyRevoked`, which holds `by` and no `credential` or `possession`.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"registered\",\n        \"revoked\"\n      ]\n    },\n    \"member\": {\n      \"description\": \"The member whose key it is: of a registration, who asked for it; of a revocation, whose key it revokes.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"key\": {\n      \"description\": \"Of a registration, the new key in OpenSSH's form, a security key's or a passkey's; of a revocation, the revoked key, as its registration names it.\",\n      \"$ref\": \"shared.schema.json#/$defs/member_key\"\n    },\n    \"credential\": {\n      \"description\": \"The passkey's credential id, where the key is a passkey; of a registration alone.\",\n      \"$ref\": \"shared.schema.json#/$defs/credential\"\n    },\n    \"previous\": {\n      \"description\": \"The digest of the member's previous key event, the leaf of its entry: the place in the member's chain the entry was signed for.\",\n      \"$ref\": \"shared.schema.json#/$defs/digest\"\n    },\n    \"signature\": {\n      \"description\": \"The entry, signed by a key that stands for its maker, the member of a registration or the revoker of a revocation: an `sshsig` in `timber-key` over the lines `timber-key/1`, `registered`, the domain's digest, the member, the key, the credential or an empty line, and `previous`; or, of a revocation, `timber-key/1`, `revoked`, the domain's digest, the member, the key, `previous` and `by`.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"possession\": {\n      \"description\": \"The new key's own signature, that its member holds it: an `sshsig` in `timber-key` over the lines `timber-key/1`, `holds`, the member and the key; of a registration alone.\",\n      \"$ref\": \"shared.schema.json#/$defs/sshsig\"\n    },\n    \"by\": {\n      \"description\": \"The member who revoked it, who asked for it: the member themselves, or a member who may revoke any member's key; of a revocation alone.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    }\n  },\n  \"examples\": [\n    {\n      \"entry\": \"registered\",\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"key\": \"sk-ecdsa-sha2-nistp256@openssh.com AAAAInNrLWVjZHNhLXNoYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAAAIbmlzdHAyNTYAAABBBFfwuf3kAe3Gg9xQyqlhaL2hNKTCpCM2C/K9ffb9bzx153WKFWZOU9p8ltmygN1LZ4kw0hkEG/KqagEjmsTZLC8AAAARYXBwLmJvb21kcml2ZS5kZXY=\",\n      \"credential\": \"AISX5i9At4vB3xYi5jRywA\",\n      \"previous\": \"sha256:de5a1025c2ae9387788335b8c757acab3b7d89ab6ffc65ae2ac97ef5586949f7\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEb70h9bG+mFiCcykUTyP3N7KwThtetyg4ifH1yWY+WzcwEs21\\nLnTilJFWZMIqR3F4ZUXM3qEII3otvuHimGIXqgAAABFhcHAuYm9vbWRyaXZlLmRldgAAAA\\np0aW1iZXIta2V5AAAAAAAAAAZzaGE1MTIAAAGMAAAAK3dlYmF1dGhuLXNrLWVjZHNhLXNo\\nYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAABIAAAAIDit18IKrStRA5410R5P5FbHAErNv3\\nAKBbvZhv2nCpazAAAAIE4/X/jZjVO9JYUpsVx6s3vYGPSpMEoPUzSzZOVZm0lVBQAAAAAA\\nAAAZaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldgAAAOd7InR5cGUiOiJ3ZWJhdXRobi5nZX\\nQiLCJjaGFsbGVuZ2UiOiJVMU5JVTBsSEFBQUFDblJwYldKbGNpMXJaWGtBQUFBQUFBQUFC\\nbk5vWVRVeE1nQUFBRUFBLU4yOUtCTlF5WnYwWC1XQm1OUkpiMGNmRERGR0MyajB3OWFiM2\\nozZkJCMWNKM0lBWDl2dDBWZlRUN2pyeWNLUlBHVmJJb0tKQnl1bEZVNmF6UTEwIiwib3Jp\\nZ2luIjoiaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldiIsImNyb3NzT3JpZ2luIjpmYWxzZX\\n0AAAAA\\n-----END SSH SIGNATURE-----\\n\",\n      \"possession\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAIwAAAAic2stZWNkc2Etc2hhMi1uaXN0cDI1NkBvcGVuc3NoLmNvbQ\\nAAAAhuaXN0cDI1NgAAAEEEV/C5/eQB7caD3FDKqWFovaE0pMKkIzYL8r199v1vPHXndYoV\\nZk5T2nyW2bKA3UtniTDSGQQb8qpqASOaxNksLwAAABFhcHAuYm9vbWRyaXZlLmRldgAAAA\\np0aW1iZXIta2V5AAAAAAAAAAZzaGE1MTIAAAGMAAAAK3dlYmF1dGhuLXNrLWVjZHNhLXNo\\nYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAABIAAAAIGR4s+O7JGr0Uqyk9I3rNj2szP9ECA\\nSXQv5lt1baub2YAAAAIFHJZYXkKSw3y9/P2ql4kazoeJQ+L0K/QTvhfyK0PURwBQAAAAAA\\nAAAZaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldgAAAOd7InR5cGUiOiJ3ZWJhdXRobi5nZX\\nQiLCJjaGFsbGVuZ2UiOiJVMU5JVTBsSEFBQUFDblJwYldKbGNpMXJaWGtBQUFBQUFBQUFC\\nbk5vWVRVeE1nQUFBRUFTZjM3LUFDSHlZanZvNEk2UWE1clpmR1FBNjhyaGdMWE0wSnM1ZG\\ntLczFTRzV6NEczaXFFY1pNY1lkbGpWTHlWY3ZZMk9mMXd6SENrWkprSFJLbkYzIiwib3Jp\\nZ2luIjoiaHR0cHM6Ly9hcHAuYm9vbWRyaXZlLmRldiIsImNyb3NzT3JpZ2luIjpmYWxzZX\\n0AAAAA\\n-----END SSH SIGNATURE-----\\n\"\n    },\n    {\n      \"entry\": \"revoked\",\n      \"member\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"key\": \"sk-ecdsa-sha2-nistp256@openssh.com AAAAInNrLWVjZHNhLXNoYTItbmlzdHAyNTZAb3BlbnNzaC5jb20AAAAIbmlzdHAyNTYAAABBBFfwuf3kAe3Gg9xQyqlhaL2hNKTCpCM2C/K9ffb9bzx153WKFWZOU9p8ltmygN1LZ4kw0hkEG/KqagEjmsTZLC8AAAARYXBwLmJvb21kcml2ZS5kZXY=\",\n      \"by\": \"mbr-6f1d2c3b-4a5e-4f60-8172-93a4b5c6d7e8\",\n      \"previous\": \"sha256:1d5f0fcd82cdb8b9bcaee06eeb5f5f5c533a1015659d512c42c4743acca14512\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgsKNf7s\\nbxz5g2wktE+gNpNZgO0UMPOiljGd63ce9i8EkAAAAEc3NoOgAAAAp0aW1iZXIta2V5AAAA\\nAAAAAAZzaGE1MTIAAABnAAAAGnNrLXNzaC1lZDI1NTE5QG9wZW5zc2guY29tAAAAQIJ1gO\\nUJszZr8pcRXFixX2mC6/MI4AK9mK7HKQECJ8kxzrByBKwfsok8WqHpL/D3/wmcG2TzV89f\\n/o/Hhm0osg4BAAAACA==\\n-----END SSH SIGNATURE-----\\n\"\n    }\n  ]\n}\n",
        ),
        (
            "Refusal",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A call refused, naming its check.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"refused\", \"words\"],\n  \"properties\": {\n    \"refused\": {\n      \"description\": \"The check that refused the call.\",\n      \"type\": \"string\",\n      \"enum\": [\n        \"body\",\n        \"code\",\n        \"signature\",\n        \"key\",\n        \"lapsed\",\n        \"taken\",\n        \"another-account\",\n        \"statement\",\n        \"store\",\n        \"unregistered\",\n        \"not-installed\",\n        \"forge-failed\",\n        \"token\",\n        \"removed\",\n        \"follow\",\n        \"repository\",\n        \"unreachable\",\n        \"behind\",\n        \"entry\",\n        \"drive\",\n        \"issuer\"\n      ]\n    },\n    \"words\": { \"description\": \"One sentence a person reads.\", \"type\": \"string\" }\n  },\n  \"examples\": [\n    { \"refused\": \"statement\", \"words\": \"The statement was not taken.\" },\n    {\n      \"refused\": \"unregistered\",\n      \"words\": \"No drive of the host's account registers the repository.\"\n    },\n    { \"refused\": \"token\", \"words\": \"The sync token was not taken.\" },\n    { \"refused\": \"removed\", \"words\": \"The host was removed.\" },\n    { \"refused\": \"follow\", \"words\": \"No follow of the drive stands by that id.\" },\n    {\n      \"refused\": \"repository\",\n      \"words\": \"The drive may not follow that repository, or no drive registers it.\"\n    },\n    { \"refused\": \"unreachable\", \"words\": \"GitHub did not answer; ask again.\" },\n    { \"refused\": \"behind\", \"words\": \"The followed drive's releases are not ready; ask again.\" },\n    { \"refused\": \"entry\", \"words\": \"only an owner changes a machine's key\" },\n    {\n      \"refused\": \"drive\",\n      \"words\": \"the host's account holds no drive by this id; ask for an identity of a drive of the host's account\"\n    },\n    { \"refused\": \"issuer\", \"words\": \"the cloud cannot sign an agent's identity now; ask again later\" }\n  ]\n}\n",
        ),
        (
            "SignInCodeAnswer",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A new sign-in code: the code the person confirms, the secret the machine trades for its attach code, the confirm page and its link with the code, when the code lapses, and how often to ask.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"code\", \"secret\", \"address\", \"link\", \"lapses_at\", \"interval\"],\n  \"properties\": {\n    \"code\": { \"$ref\": \"shared.schema.json#/$defs/sign_in_code\" },\n    \"secret\": { \"$ref\": \"shared.schema.json#/$defs/sign_in_secret\" },\n    \"address\": {\n      \"description\": \"The confirm page at the address the call reached, an absolute URL.\",\n      \"type\": \"string\",\n      \"pattern\": \"^https?://[^\\\\s/?#]+/confirm$\"\n    },\n    \"link\": {\n      \"description\": \"The confirm page with the code, an absolute URL, which the machine may open in the person's browser.\",\n      \"type\": \"string\",\n      \"pattern\": \"^https?://[^\\\\s/?#]+/confirm\\\\?code=[BCDFGHJKLMNPQRSTVWXZ]{4}-[BCDFGHJKLMNPQRSTVWXZ]{4}$\"\n    },\n    \"lapses_at\": { \"$ref\": \"shared.schema.json#/$defs/lapses_at\" },\n    \"interval\": {\n      \"description\": \"How many seconds the machine waits between its asks for the attach code.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 60\n    }\n  },\n  \"examples\": [\n    {\n      \"code\": \"WDJB-MJHT\",\n      \"secret\": \"EHGqGMuuhKO-l_RujelX7Y8G0-bqh8PfLLQwUzv62ew\",\n      \"address\": \"https://app.boomdrive.dev/confirm\",\n      \"link\": \"https://app.boomdrive.dev/confirm?code=WDJB-MJHT\",\n      \"lapses_at\": \"2026-12-18T10:10:00Z\",\n      \"interval\": 5\n    },\n    {\n      \"code\": \"KRTN-BXQZ\",\n      \"secret\": \"Bo4-JIRlOsFynyz6r5KRfKob8uw-uaG4gaxXzmeYu-8\",\n      \"address\": \"https://app.timber.dev/confirm\",\n      \"link\": \"https://app.timber.dev/confirm?code=KRTN-BXQZ\",\n      \"lapses_at\": \"2026-12-18T10:10:00Z\",\n      \"interval\": 5\n    }\n  ]\n}\n",
        ),
        (
            "SignInCodeRequest",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A machine that holds no credential yet asks for a sign-in code, by its name alone.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"machine\"],\n  \"properties\": {\n    \"machine\": {\n      \"description\": \"The name of the machine, which the confirm page shows the person.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 255\n    }\n  },\n  \"examples\": [{ \"machine\": \"studio\" }]\n}\n",
        ),
        (
            "SyncTokenAnswer",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A sync token for one store, and when it ends; for timber's store of a drive, the drive's registry too.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"token\", \"store\", \"expires_at\"],\n  \"properties\": {\n    \"token\": { \"description\": \"The sync token, a secret.\", \"type\": \"string\" },\n    \"store\": { \"description\": \"The store's id.\", \"type\": \"string\" },\n    \"expires_at\": { \"$ref\": \"shared.schema.json#/$defs/expires_at\" },\n    \"registry\": {\n      \"description\": \"The drive's registry, which timber publishes the drive's versions to, given for timber's store alone: null where the drive has none, and its host keeps its versions on its own disk.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"name\", \"path\", \"hosted\"],\n      \"properties\": {\n        \"name\": {\n          \"description\": \"The registry's name, its host and path, as the OCI distribution's names take it.\",\n          \"type\": \"string\"\n        },\n        \"path\": {\n          \"description\": \"The drive's path in the registry, its path name.\",\n          \"type\": \"string\"\n        },\n        \"hosted\": {\n          \"description\": \"Whether it is the hosted registry, which a host reaches with its key and a job with its forge token; another registry is reached with the caller's own credential.\",\n          \"type\": \"boolean\"\n        }\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"token\": \"bds1.abc\",\n      \"store\": \"test_7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"expires_at\": \"2026-12-01T10:15:00Z\"\n    },\n    {\n      \"token\": \"bds1.abc\",\n      \"store\": \"timber_7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"expires_at\": \"2026-12-01T10:15:00Z\",\n      \"registry\": { \"name\": \"registry.timber.dev/acme\", \"path\": \"shop\", \"hosted\": true }\n    },\n    {\n      \"token\": \"bdj1.abc\",\n      \"store\": \"timber_7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"expires_at\": \"2026-12-01T10:15:00Z\",\n      \"registry\": { \"name\": \"ghcr.io/acme-inc\", \"path\": \"shop\", \"hosted\": false }\n    },\n    {\n      \"token\": \"bds1.abc\",\n      \"store\": \"timber_7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"expires_at\": \"2026-12-01T10:15:00Z\",\n      \"registry\": null\n    },\n    {\n      \"token\": \"bds1.abc\",\n      \"store\": \"flume_7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"expires_at\": \"2026-12-01T10:15:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "SyncTokenRequest",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"description\": \"A tool asks for a sync token of one store.\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"store\"],\n  \"properties\": {\n    \"store\": { \"description\": \"The store's id.\", \"type\": \"string\" }\n  },\n  \"examples\": [{ \"store\": \"test_7c9e6679-7425-40de-944b-e07fc1f90ae7\" }]\n}\n",
        ),
    ],
};
