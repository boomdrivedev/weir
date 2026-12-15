# Spec Delta

## MODIFIED Requirements

### Requirement: Each body holds the fields of its call and no other

Each body of version 3 SHALL be a closed object of exactly these fields, each required but a drive's `name`: `AttachRequest` `key`, `machine` and `signature`; `AttachAnswer` `host`, `account` and `drives`, each drive `id`, `name` and `stores`; `SyncTokenRequest` `store`; `SyncTokenAnswer` `token`, `store` and `expires_at`; `ForgeTokenRequest` `repository`; `ForgeTokenAnswer` `repository`, `token` and `expires_at`; `Refusal` `refused` and `words`.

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

`machine` SHALL be 1 to 255 characters. `repository` SHALL match `^[A-Za-z0-9._-]+/[A-Za-z0-9._-]+$`. Each of a drive's `stores` SHALL be a lowercase letter and then at most 31 lowercase letters and digits. `refused` SHALL be one of `body`, `code`, `signature`, `key`, `lapsed`, `taken`, `another-account`, `statement`, `store`, `unregistered`, `not-installed`, `forge-failed`, `token`, `removed`, `follow`, `repository`, `unreachable`, `behind` and `entry`.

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

#### Scenario: A store's name in upper case
- **WHEN** weir's test holds an `AttachAnswer` whose one drive's `stores` holds `Notes` to the schema
- **THEN** the schema refuses it

### Requirement: The calls' bodies are the published schema of calls that weir pins

The bodies of a host's calls SHALL be the schema of calls at `calls/host` of the copy of `boomdrivedev/schemas` that weir's shell pins by commit, whose folder the shell names in `WEIR_PUBLISHED_SCHEMAS`. It SHALL hold versions 1, 2 and 3. Version 3 SHALL hold the bodies of the five calls, of the follow's read and of the machine key's call, and the refusal, and eleven shared definitions. weir's check SHALL take it as a schema of calls.

#### Scenario: The schema read
- **WHEN** weir's test reads `calls/host` of the pinned copy as a schema of calls
- **THEN** weir takes it, with versions 1, 2 and 3, version 3's fifteen bodies `AttachAnswer`, `AttachRequest`, `FileDownloadsAnswer`, `FileDownloadsRequest`, `FileUploadsAnswer`, `FileUploadsRequest`, `FollowReleasesAnswer`, `FollowReleasesRequest`, `ForgeTokenAnswer`, `ForgeTokenRequest`, `MachineKeyAnswer`, `MachineKeyRequest`, `Refusal`, `SyncTokenAnswer` and `SyncTokenRequest`, and its eleven shared definitions `channel`, `digest`, `drive`, `envelope`, `expires_at`, `fingerprint`, `follow`, `repository`, `revision`, `size` and `store`, each body's every example taken by its schema

### Requirement: weir-attach writes only a version that the pinned copy marks stable

Each version of the calls whose bodies weir-attach sends and reads, and under whose path it calls the Worker, SHALL be one that the pinned copy's `marks.json` of `calls/host` marks stable.

#### Scenario: The version written is stable
- **WHEN** weir's test reads the marks of `calls/host` in the pinned copy
- **THEN** the version that weir-attach writes, 3, is marked stable

## ADDED Requirements

### Requirement: The follow's read's bodies hold a follow and a channel's releases

`FollowReleasesRequest` SHALL be a closed object of exactly `drive`, `follow` and `repository`. `FollowReleasesAnswer` SHALL be a closed object of exactly `repository`, `channel` and `components`; each component exactly `component`, `head`, `moves` and `versions`; a head exactly `index` and `digest`; a move exactly `index`, `digest`, `predecessor` and `envelope`; a version exactly `version`, `tag`, `revision`, `index`, `published_at` and `notes`, its notes null or exactly `last` and `commits`.

#### Scenario: A move with no predecessor
- **WHEN** weir's test holds to `FollowReleasesAnswer` an answer whose one component's one move has `predecessor` null
- **THEN** the schema takes it

#### Scenario: A version with no notes field
- **WHEN** weir's test holds to `FollowReleasesAnswer` an answer whose one version lacks `notes`
- **THEN** the schema refuses it, and takes the same answer whose version's `notes` is null

#### Scenario: A follow's id in upper case
- **WHEN** weir's test holds to `FollowReleasesRequest` a request whose `follow` is `3F2B8C1D-5E6A-4B7C-9D8E-0F1A2B3C4D5E`
- **THEN** the schema refuses it, and takes the request whose `follow` is `3f2b8c1d-5e6a-4b7c-9d8e-0f1a2b3c4d5e`

#### Scenario: A digest of another form
- **WHEN** weir's test holds to `FollowReleasesAnswer` an answer whose head's `digest` is 64 hexadecimal digits with no `sha256:`
- **THEN** the schema refuses it

#### Scenario: The body of a follow's read
- **WHEN** weir's test captures the body of a follow's read
- **THEN** it passes `FollowReleasesRequest`

### Requirement: The crate's test of tool names leaves out the generator's Rust

weir-attach's test of tool names SHALL read every file of the crate but those under `src/bodies`, which weir's generator writes from the pinned copy and which weir's check holds to the generator's output byte for byte. The words of those files, the examples of the published schema among them, are the cloud's.

#### Scenario: The crate's files read for tool names
- **WHEN** weir's test reads the crate's files for the names of the family's tools
- **THEN** it reads each file outside `src/bodies`, finds no tool named in them, and reads no file under `src/bodies`
