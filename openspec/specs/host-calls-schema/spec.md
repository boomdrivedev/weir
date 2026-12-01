# host-calls-schema Specification

## Purpose
The bodies of a host's calls to the cloud's Worker as one public JSON Schema in weir's tree, a schema of calls with one folder for each version, which the cloud pins, and the Rust that weir's generator writes from it for the calls.

## Requirements

### Requirement: The calls' bodies are a schema of calls in weir's tree

The bodies of a host's calls SHALL be the schema of calls at `crates/weir-attach/schema`. Its version 1 SHALL hold `AttachRequest`, `AttachAnswer`, `SyncTokenRequest`, `SyncTokenAnswer`, `ForgeTokenRequest`, `ForgeTokenAnswer` and `Refusal`, and in `shared.schema.json` the definitions `repository` and `expires_at`. weir's check SHALL take it as a schema of calls.

#### Scenario: The schema read
- **WHEN** weir's test reads `crates/weir-attach/schema` as a schema of calls
- **THEN** weir takes it, with version 1 and its seven bodies

### Requirement: Each body holds the fields of its call and no other

Each body SHALL be a closed object of exactly these fields, each required but a drive's `name`: `AttachRequest` `key`, `machine` and `signature`; `AttachAnswer` `host`, `account` and `drives`, each drive `id` and `name`; `SyncTokenRequest` `store`; `SyncTokenAnswer` `token`, `store` and `expires_at`; `ForgeTokenRequest` `repository`; `ForgeTokenAnswer` `repository`, `token` and `expires_at`; `Refusal` `refused` and `words`.

#### Scenario: A field the version does not name
- **WHEN** weir's test holds `{"repository": "example/app", "drive": "d-1"}` to `ForgeTokenRequest`
- **THEN** the schema refuses it

#### Scenario: A drive with no name
- **WHEN** weir's test holds an `AttachAnswer` whose one drive has an `id` and no `name` to the schema
- **THEN** the schema takes it

### Requirement: The bodies hold the limits that the Worker checks

`machine` SHALL be 1 to 255 characters. `repository` SHALL match `^[A-Za-z0-9._-]+/[A-Za-z0-9._-]+$`. `refused` SHALL be one of `body`, `code`, `signature`, `key`, `lapsed`, `taken`, `another-account`, `statement`, `store`, `unregistered`, `not-installed` and `forge-failed`.

#### Scenario: An empty machine
- **WHEN** weir's test holds an `AttachRequest` whose `machine` is empty to the schema
- **THEN** the schema refuses it

#### Scenario: A refusal of no check
- **WHEN** weir's test holds a `Refusal` whose `refused` is `expired` to the schema
- **THEN** the schema refuses it

### Requirement: Each body weir sends and reads passes its schema

Each body that weir sends SHALL pass its request's schema, and each answer that weir reads SHALL be one that its answer's schema takes. weir SHALL fail a call whose 200 answer the schema refuses.

#### Scenario: The bodies of the three calls
- **WHEN** weir's test captures the body of an attach, a sync token's ask and a forge token's ask
- **THEN** each passes `AttachRequest`, `SyncTokenRequest` and `ForgeTokenRequest`

### Requirement: The calls' Rust is what weir's generator writes

The crate's Rust types of the calls SHALL be the files that weir's generator writes from the schema of calls, committed in the crate, and weir's check SHALL find them alike.

#### Scenario: The committed Rust
- **WHEN** weir's check compares the Rust that the generator writes from `crates/weir-attach/schema` with the crate's committed files
- **THEN** it finds them alike
