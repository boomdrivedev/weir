## MODIFIED Requirements

### Requirement: Each body holds the fields of its call and no other

Each body of version 4 SHALL be a closed object of exactly these fields, each required but a drive's `name`: `AttachRequest` `key`, `machine` and `signature`; `AttachAnswer` `host`, `account` and `drives`, each drive `id`, `name` and `stores`; `SyncTokenRequest` `store`; `SyncTokenAnswer` `token`, `store` and `expires_at`; `ForgeTokenRequest` `repository`; `ForgeTokenAnswer` `repository`, `token` and `expires_at`; `Refusal` `refused` and `words`.

#### Scenario: A field the version does not name
- **WHEN** weir's test holds `{"repository": "example/app", "drive": "d-1"}` to `ForgeTokenRequest`
- **THEN** the schema refuses it

#### Scenario: A drive with no name
- **WHEN** weir's test holds an `AttachAnswer` whose one drive has an `id`, its `stores` and no `name` to the schema
- **THEN** the schema takes it

#### Scenario: A drive with no stores
- **WHEN** weir's test holds an `AttachAnswer` whose one drive has an `id` and a `name` and no `stores` to the schema
- **THEN** the schema refuses it

### Requirement: The bodies hold the limits that the Worker checks

`machine` SHALL be 1 to 255 characters. `repository` SHALL match `^[A-Za-z0-9._-]+/[A-Za-z0-9._-]+$`. Each of a drive's `stores` SHALL be a lowercase letter and then at most 31 lowercase letters and digits. `refused` SHALL be one of `body`, `code`, `signature`, `key`, `lapsed`, `taken`, `another-account`, `statement`, `store`, `unregistered`, `not-installed`, `forge-failed`, `token`, `removed`, `follow`, `repository`, `unreachable`, `behind`, `entry`, `drive` and `issuer`.

#### Scenario: An empty machine
- **WHEN** weir's test holds an `AttachRequest` whose `machine` is empty to the schema
- **THEN** the schema refuses it

#### Scenario: A refusal of no check
- **WHEN** weir's test holds a `Refusal` whose `refused` is `expired` to the schema
- **THEN** the schema refuses it

#### Scenario: The refusals of a token and of a removed host
- **WHEN** weir's test holds to the schema a `Refusal` whose `refused` is `token`, and one whose `refused` is `removed`
- **THEN** the schema takes each

#### Scenario: The refusals of a follow's read
- **WHEN** weir's test holds to the schema a `Refusal` whose `refused` is each of `follow`, `repository`, `unreachable` and `behind`
- **THEN** the schema takes each

#### Scenario: The refusals of a drive and of an issuer
- **WHEN** weir's test holds to the schema a `Refusal` whose `refused` is `drive`, and one whose `refused` is `issuer`
- **THEN** the schema takes each

#### Scenario: A store's name in upper case
- **WHEN** weir's test holds an `AttachAnswer` whose one drive's `stores` holds `Notes` to the schema
- **THEN** the schema refuses it

### Requirement: The calls' bodies are the published schema of calls that weir pins

The bodies of a host's calls SHALL be the schema of calls at `calls/host` of the copy of `boomdrivedev/schemas` that weir's shell pins by commit, whose folder the shell names in `WEIR_PUBLISHED_SCHEMAS`. It SHALL hold versions 1 to 4. Version 4 SHALL hold the bodies of the five calls, of the follow's read, of the machine key's call and of three calls weir does not make, the refusal, and fifteen shared definitions. weir's check SHALL take it as a schema of calls.

#### Scenario: The schema read
- **WHEN** weir's test reads `calls/host` of the pinned copy as a schema of calls
- **THEN** weir takes it, with versions 1, 2, 3 and 4, version 4's twenty-one bodies `AgentIdentityAnswer`, `AgentIdentityRequest`, `AttachAnswer`, `AttachRequest`, `FileDownloadsAnswer`, `FileDownloadsRequest`, `FileUploadsAnswer`, `FileUploadsRequest`, `FollowReleasesAnswer`, `FollowReleasesRequest`, `ForgeTokenAnswer`, `ForgeTokenRequest`, `JoinAnswer`, `JoinRequest`, `LocalLedgerAnswer`, `LocalLedgerRequest`, `MachineKeyAnswer`, `MachineKeyRequest`, `Refusal`, `SyncTokenAnswer` and `SyncTokenRequest`, and its fifteen shared definitions `channel`, `digest`, `drive`, `envelope`, `expires_at`, `fingerprint`, `follow`, `ledger_size`, `local_entry`, `member`, `repository`, `revision`, `size`, `sshsig` and `store`, each body's every example taken by its schema

### Requirement: weir-attach writes only a version that the pinned copy marks stable

Each version of the calls whose bodies weir-attach sends and reads, and under whose path it calls the Worker, SHALL be one that the pinned copy's `marks.json` of `calls/host` marks stable.

#### Scenario: The version written is stable
- **WHEN** weir's test reads the marks of `calls/host` in the pinned copy
- **THEN** the version that weir-attach writes, 4, is marked stable, and no version of the copy is newer
