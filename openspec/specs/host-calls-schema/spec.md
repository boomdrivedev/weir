# host-calls-schema Specification

## Purpose
The bodies of a host's calls to the cloud's Worker as one public JSON Schema in weir's tree, a schema of calls with one folder for each version, which the cloud pins, and the Rust that weir's generator writes from it for the calls.

## Requirements

### Requirement: Each body holds the fields of its call and no other

Each body of version 7 SHALL be a closed object of exactly these fields, each required but a drive's `name` and `registry`: `AttachRequest` `key`, `machine` and `signature`; `AttachAnswer` `host`, `account` and `drives`, each drive `id`, `name` and `stores`; `SyncTokenRequest` `store`; `SyncTokenAnswer` `token`, `store`, `expires_at` and `registry`; `ForgeTokenRequest` `repository`; `ForgeTokenAnswer` `repository`, `token` and `expires_at`; `Refusal` `refused` and `words`.

#### Scenario: A field the version does not name
- **WHEN** weir's test holds `{"repository": "example/app", "drive": "d-1"}` to `ForgeTokenRequest`
- **THEN** the schema refuses it

#### Scenario: A drive with no name
- **WHEN** weir's test holds an `AttachAnswer` whose one drive has an `id`, its `stores` and no `name` to the schema
- **THEN** the schema takes it

#### Scenario: A drive with no stores
- **WHEN** weir's test holds an `AttachAnswer` whose one drive has an `id` and a `name` and no `stores` to the schema
- **THEN** the schema refuses it

#### Scenario: A sync token with no registry
- **WHEN** weir's test holds to `SyncTokenAnswer` an answer of `token`, `store` and `expires_at` alone, and one whose `registry` is null beside them
- **THEN** the schema takes each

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

### Requirement: Each body weir sends and reads passes its schema

Each body that weir sends SHALL pass its request's schema, and each answer that weir reads SHALL be one that its answer's schema takes. weir SHALL fail a call whose 200 answer the schema refuses.

#### Scenario: The bodies of the three calls
- **WHEN** weir's test captures the body of an attach, a sync token's ask and a forge token's ask
- **THEN** each passes `AttachRequest`, `SyncTokenRequest` and `ForgeTokenRequest`

#### Scenario: The body of an ask for uploads
- **WHEN** weir's test captures the body of an ask for the uploads of two files
- **THEN** it passes `FileUploadsRequest`

#### Scenario: An uploads answer of another form
- **WHEN** the Worker answers an ask for uploads with 200 and a body whose file lacks `held`
- **THEN** the call fails, naming the file uploads call

#### Scenario: The body of an ask for downloads
- **WHEN** weir's test captures the body of an ask for the downloads of two files
- **THEN** it passes `FileDownloadsRequest`

#### Scenario: A downloads answer of another form
- **WHEN** the Worker answers an ask for downloads with 200 and a body whose file lacks `held`
- **THEN** the call fails, naming the file downloads call

### Requirement: The calls' Rust is what weir's generator writes

The crate's Rust types of the calls SHALL be the files that weir's generator writes from the pinned copy's `calls/host`, committed in the crate, and weir's check SHALL find them alike.

#### Scenario: The committed Rust
- **WHEN** weir's check compares the Rust that the generator writes from `calls/host` of the pinned copy with the crate's committed files
- **THEN** it finds them alike

### Requirement: The file uploads call's bodies hold a store's files and their uploads

`FileUploadsRequest` SHALL be a closed object of exactly `store` and `files`, each file exactly `fingerprint` and `size`. `FileUploadsAnswer` SHALL be a closed object of exactly `store` and `files`, each file a closed object of `fingerprint`, `size` and `held`, each required, and of `url`, `headers` and `expires_at`, each optional. `headers` SHALL be a closed object of exactly `content-length` and `x-amz-checksum-sha256`, each required.

#### Scenario: A file not held
- **WHEN** weir's test holds to `FileUploadsAnswer` an answer of one file with `held` false, a `url`, the two headers and an `expires_at`
- **THEN** the schema takes it

#### Scenario: A file held
- **WHEN** weir's test holds to `FileUploadsAnswer` an answer of one file with its `fingerprint`, its `size` and `held` true alone
- **THEN** the schema takes it

#### Scenario: A header the version does not name
- **WHEN** weir's test holds to `FileUploadsAnswer` an answer whose file's `headers` holds `content-type` beside the two it names
- **THEN** the schema refuses it

### Requirement: A file is named by its fingerprint and its size

`fingerprint` SHALL be 64 lowercase hexadecimal characters, the SHA-256 of the file's bytes, and `size` an integer from 0 to 9007199254740991, each a definition of `shared.schema.json`. A file uploads request's `files` and a file downloads request's `files` SHALL each hold from 1 to 64 files.

#### Scenario: A fingerprint in upper case
- **WHEN** weir's test holds to `FileUploadsRequest` a request whose one file's fingerprint holds an upper-case letter
- **THEN** the schema refuses it

#### Scenario: A negative size
- **WHEN** weir's test holds to `FileUploadsRequest` a request whose one file's size is -1
- **THEN** the schema refuses it

#### Scenario: A size past what JavaScript holds
- **WHEN** weir's test holds to `FileUploadsRequest` a request whose one file's size is 9007199254740992, and one whose size is 9007199254740991
- **THEN** the schema refuses the first and takes the second

#### Scenario: Too many files
- **WHEN** weir's test holds to `FileUploadsRequest` a request of 65 files, and one of 64
- **THEN** the schema refuses the first and takes the second

#### Scenario: No file
- **WHEN** weir's test holds to `FileUploadsRequest` a request whose `files` is empty
- **THEN** the schema refuses it

#### Scenario: Download requests of another form
- **WHEN** weir's test holds to `FileDownloadsRequest` a request of no file, one of 65 files, one whose file's fingerprint holds an upper-case letter, one whose file's size is -1 and one whose file's size is 9007199254740992
- **THEN** the schema refuses each, and takes a request of 64 files

### Requirement: The file downloads call's bodies hold a store's files and their downloads

`FileDownloadsRequest` SHALL be a closed object of exactly `store` and `files`, each file exactly `fingerprint` and `size`. `FileDownloadsAnswer` SHALL be a closed object of exactly `store` and `files`, each file a closed object of `fingerprint`, `size` and `held`, each required, and of `url` and `expires_at`, each optional.

#### Scenario: A downloads answer of a held file
- **WHEN** weir's test holds to `FileDownloadsAnswer` an answer of one file with `held` true, a `url` and an `expires_at`
- **THEN** the schema takes it

#### Scenario: A downloads answer of a file not held
- **WHEN** weir's test holds to `FileDownloadsAnswer` an answer of one file with its `fingerprint`, its `size` and `held` false alone
- **THEN** the schema takes it

#### Scenario: A downloads answer with headers
- **WHEN** weir's test holds to `FileDownloadsAnswer` an answer whose held file holds `headers` beside its `url` and its `expires_at`
- **THEN** the schema refuses it

### Requirement: The calls' bodies are the published schema of calls that weir pins

The bodies of a host's calls SHALL be the schema of calls at `calls/host` of the copy of `boomdrivedev/schemas` that weir's shell pins by commit, whose folder the shell names in `WEIR_PUBLISHED_SCHEMAS`. It SHALL hold versions 1 to 7. Version 7 SHALL hold the bodies of the eight calls that weir makes and of five that it does not, the refusal, and its shared definitions. weir's check SHALL take it as a schema of calls.

#### Scenario: The schema read
- **WHEN** weir's test reads `calls/host` of the pinned copy as a schema of calls
- **THEN** weir takes it, with versions 1 to 7, version 7's twenty-seven bodies `AgentIdentityAnswer`, `AgentIdentityRequest`, `AttachAnswer`, `AttachCodeAnswer`, `AttachCodeRequest`, `AttachRequest`, `FileDownloadsAnswer`, `FileDownloadsRequest`, `FileUploadsAnswer`, `FileUploadsRequest`, `FollowReleasesAnswer`, `FollowReleasesRequest`, `ForgeTokenAnswer`, `ForgeTokenRequest`, `JoinAnswer`, `JoinRequest`, `LocalLedgerAnswer`, `LocalLedgerRequest`, `MachineKeyAnswer`, `MachineKeyRequest`, `MemberKeyAnswer`, `MemberKeyRequest`, `Refusal`, `SignInCodeAnswer`, `SignInCodeRequest`, `SyncTokenAnswer` and `SyncTokenRequest`, and its twenty shared definitions `channel`, `credential`, `digest`, `drive`, `envelope`, `expires_at`, `fingerprint`, `follow`, `lapses_at`, `ledger_size`, `local_entry`, `member`, `member_key`, `repository`, `revision`, `sign_in_code`, `sign_in_secret`, `size`, `sshsig` and `store`, each body's every example taken by its schema

### Requirement: weir's tree holds no schema of the calls

weir's tree SHALL hold no schema of a host's calls and no copy of its files: weir-attach's folder SHALL hold no schema's folder and no file `<Name>.schema.json`.

#### Scenario: The crate's folder
- **WHEN** weir's test reads every entry of weir-attach's folder
- **THEN** it finds no folder `schema` and no file whose name ends in `.schema.json`

### Requirement: weir-attach writes only a version that the pinned copy marks stable

Each version of the calls whose bodies weir-attach sends and reads, and under whose path it calls the Worker, SHALL be one that the pinned copy's `marks.json` of `calls/host` marks stable.

#### Scenario: The version written is stable
- **WHEN** weir's test reads the marks of `calls/host` in the pinned copy
- **THEN** the version that weir-attach writes, 7, is marked stable, and no version of the copy is newer

### Requirement: The follow's read's bodies hold a follow and a channel's releases

`FollowReleasesRequest` SHALL be a closed object of exactly `drive`, `follow` and `repository`. `FollowReleasesAnswer` one of exactly `repository`, `channel`, `components` and `policy_records`; a component exactly `component`, `head`, `moves` and `versions`; a head exactly `index` and `digest`; a move exactly `index`, `digest`, `predecessor` and `envelope`; a version exactly `version`, `tag`, `revision`, `index`, `published_at` and `notes`, its notes null or exactly `last` and `commits`.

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

#### Scenario: An answer with no policy records
- **WHEN** weir's test holds to `FollowReleasesAnswer` an answer that lacks `policy_records`
- **THEN** the schema refuses it, and takes the same answer whose `policy_records` is empty

### Requirement: The crate's test of tool names leaves out the generator's Rust

weir-attach's test of tool names SHALL read every file of the crate but those under `src/bodies`, which weir's generator writes from the pinned copy and which weir's check holds to the generator's output byte for byte. The words of those files, the examples of the published schema among them, are the cloud's.

#### Scenario: The crate's files read for tool names
- **WHEN** weir's test reads the crate's files for the names of the family's tools
- **THEN** it reads each file outside `src/bodies`, finds no tool named in them, and reads no file under `src/bodies`

### Requirement: The two sign-in calls' bodies hold a machine, a code and a secret

`SignInCodeRequest` SHALL be a closed object of exactly `machine`, `SignInCodeAnswer` of exactly `code`, `secret`, `address`, `link`, `lapses_at` and `interval`, `AttachCodeRequest` of exactly `secret`, and `AttachCodeAnswer` of exactly `code`, which may be null, and `lapses_at`, each field required. An attach code SHALL be `bda1.<account>.<id>.<secret>`, its secret 43 characters of base64url.

#### Scenario: The bodies of the two sign-in calls
- **WHEN** weir's test captures the body of an ask for a sign-in code and of an ask for its attach code
- **THEN** the first passes `SignInCodeRequest`, and the second `AttachCodeRequest`

#### Scenario: An attach code of another form
- **WHEN** weir's test holds to `AttachCodeAnswer` an answer whose `code` is `bda1.acct-1.code-1.short`, and one whose `code` is null
- **THEN** the schema refuses the first and takes the second
