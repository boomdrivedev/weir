# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: The calls' bodies are a schema of calls in weir's tree

The bodies of a host's calls SHALL be the schema of calls at `crates/weir-attach/schema`. Its version 1 SHALL hold `AttachRequest`, `AttachAnswer`, `SyncTokenRequest`, `SyncTokenAnswer`, `ForgeTokenRequest`, `ForgeTokenAnswer`, `FileUploadsRequest`, `FileUploadsAnswer`, `FileDownloadsRequest`, `FileDownloadsAnswer` and `Refusal`, and in `shared.schema.json` the definitions `repository`, `expires_at`, `fingerprint` and `size`. weir's check SHALL take it as a schema of calls.

#### Scenario: The schema read
- **WHEN** weir's test reads `crates/weir-attach/schema` as a schema of calls
- **THEN** weir takes it, with version 1, its eleven bodies and its four shared definitions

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
