# Spec Delta

## ADDED Requirements

### Requirement: The two sign-in calls' bodies hold a machine, a code and a secret

`SignInCodeRequest` SHALL be a closed object of exactly `machine`, `SignInCodeAnswer` of exactly `code`, `secret`, `address`, `link`, `lapses_at` and `interval`, `AttachCodeRequest` of exactly `secret`, and `AttachCodeAnswer` of exactly `code`, which may be null, and `lapses_at`, each field required. An attach code SHALL be `bda1.<account>.<id>.<secret>`, its secret 43 characters of base64url.

#### Scenario: The bodies of the two sign-in calls
- **WHEN** weir's test captures the body of an ask for a sign-in code and of an ask for its attach code
- **THEN** the first passes `SignInCodeRequest`, and the second `AttachCodeRequest`

#### Scenario: An attach code of another form
- **WHEN** weir's test holds to `AttachCodeAnswer` an answer whose `code` is `bda1.acct-1.code-1.short`, and one whose `code` is null
- **THEN** the schema refuses the first and takes the second

## MODIFIED Requirements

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

### Requirement: The calls' bodies are the published schema of calls that weir pins

The bodies of a host's calls SHALL be the schema of calls at `calls/host` of the copy of `boomdrivedev/schemas` that weir's shell pins by commit, whose folder the shell names in `WEIR_PUBLISHED_SCHEMAS`. It SHALL hold versions 1 to 7. Version 7 SHALL hold the bodies of the eight calls that weir makes and of five that it does not, the refusal, and its shared definitions. weir's check SHALL take it as a schema of calls.

#### Scenario: The schema read
- **WHEN** weir's test reads `calls/host` of the pinned copy as a schema of calls
- **THEN** weir takes it, with versions 1 to 7, version 7's twenty-seven bodies `AgentIdentityAnswer`, `AgentIdentityRequest`, `AttachAnswer`, `AttachCodeAnswer`, `AttachCodeRequest`, `AttachRequest`, `FileDownloadsAnswer`, `FileDownloadsRequest`, `FileUploadsAnswer`, `FileUploadsRequest`, `FollowReleasesAnswer`, `FollowReleasesRequest`, `ForgeTokenAnswer`, `ForgeTokenRequest`, `JoinAnswer`, `JoinRequest`, `LocalLedgerAnswer`, `LocalLedgerRequest`, `MachineKeyAnswer`, `MachineKeyRequest`, `MemberKeyAnswer`, `MemberKeyRequest`, `Refusal`, `SignInCodeAnswer`, `SignInCodeRequest`, `SyncTokenAnswer` and `SyncTokenRequest`, and its twenty shared definitions `channel`, `credential`, `digest`, `drive`, `envelope`, `expires_at`, `fingerprint`, `follow`, `lapses_at`, `ledger_size`, `local_entry`, `member`, `member_key`, `repository`, `revision`, `sign_in_code`, `sign_in_secret`, `size`, `sshsig` and `store`, each body's every example taken by its schema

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
