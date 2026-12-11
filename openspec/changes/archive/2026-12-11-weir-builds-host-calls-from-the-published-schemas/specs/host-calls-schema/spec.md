# Spec Delta

## ADDED Requirements

### Requirement: The calls' bodies are the published schema of calls that weir pins

The bodies of a host's calls SHALL be the schema of calls at `calls/host` of the copy of `boomdrivedev/schemas` that weir's shell pins by commit, whose folder the shell names in `WEIR_PUBLISHED_SCHEMAS`. Its version 1 SHALL hold the bodies of the five calls and the refusal, and four shared definitions. weir's check SHALL take it as a schema of calls.

#### Scenario: The schema read
- **WHEN** weir's test reads `calls/host` of the pinned copy as a schema of calls
- **THEN** weir takes it, with version 1 and its eleven bodies `AttachAnswer`, `AttachRequest`, `FileDownloadsAnswer`, `FileDownloadsRequest`, `FileUploadsAnswer`, `FileUploadsRequest`, `ForgeTokenAnswer`, `ForgeTokenRequest`, `Refusal`, `SyncTokenAnswer` and `SyncTokenRequest`, and its four shared definitions `expires_at`, `fingerprint`, `repository` and `size`

### Requirement: weir's tree holds no schema of the calls

weir's tree SHALL hold no schema of a host's calls and no copy of its files: weir-attach's folder SHALL hold no schema's folder and no file `<Name>.schema.json`.

#### Scenario: The crate's folder
- **WHEN** weir's test reads every entry of weir-attach's folder
- **THEN** it finds no folder `schema` and no file whose name ends in `.schema.json`

### Requirement: weir-attach writes only a version that the pinned copy marks stable

Each version of the calls whose bodies weir-attach sends and reads, and under whose path it calls the Worker, SHALL be one that the pinned copy's `marks.json` of `calls/host` marks stable.

#### Scenario: The version written is stable
- **WHEN** weir's test reads the marks of `calls/host` in the pinned copy
- **THEN** the version that weir-attach writes, 1, is marked stable

## MODIFIED Requirements

### Requirement: The calls' Rust is what weir's generator writes

The crate's Rust types of the calls SHALL be the files that weir's generator writes from the pinned copy's `calls/host`, committed in the crate, and weir's check SHALL find them alike.

#### Scenario: The committed Rust
- **WHEN** weir's check compares the Rust that the generator writes from `calls/host` of the pinned copy with the crate's committed files
- **THEN** it finds them alike

## REMOVED Requirements

### Requirement: The calls' bodies are a schema of calls in weir's tree

**Reason**: The cloud defines a host's calls and publishes them at `calls/host` of `boomdrivedev/schemas`, and weir builds from the copy that it pins (`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@585de421af60`). weir keeps no schema of its own.

**Migration**: Read the calls' bodies from `calls/host` of the folder that `WEIR_PUBLISHED_SCHEMAS` names in weir's shell, as the requirement "The calls' bodies are the published schema of calls that weir pins" gives. A new version of the calls is a change of the cloud first, and then a move of weir's pin.
