# sync-calls Specification

## Purpose
A host's calls at the cloud's sync door and its head key: the snapshot ask on a store's sync token, the read of the cloud's tree-head key over the connection that the host syncs by, the words of the cloud's heads that the caller gives, and the bodies of `calls/sync` that weir's generator writes.

## Requirements

### Requirement: The caller gives the words of the cloud's heads

weir SHALL take from its caller the domain of each signed head's origin and the word of the head key's address, both words of the cloud's that name the family's distribution. It SHALL refuse, before any call, a domain that is empty or holds `/`, `+`, a space or a control character, and a word that is not lowercase letters, digits and `-`, starting with a letter, naming the word and none of a credential.

#### Scenario: The words of the tests
- **WHEN** a caller gives the domain `example.dev` and the word `example`
- **THEN** weir takes both

#### Scenario: A word of no form
- **WHEN** a caller gives the domain `example.dev/x`, or the word `Example`
- **THEN** weir refuses it before any call, naming the domain or the word

### Requirement: The head key is read at the cloud's origin

weir SHALL read the cloud's tree-head key with `GET <origin>/.well-known/<word>/tree-head-key`, at the cloud's origin that the host syncs with, and SHALL send no credential with it. A 200 answer whose type is `text/plain` and whose body is one line, the base64 of the byte 1 and an Ed25519 public key of 32 bytes, with or without its newline, SHALL give that key.

#### Scenario: The key served
- **WHEN** the fake cloud answers the key's address 200, `text/plain`, with the line `AX8jjWR1nVV/kJTZiZ+he/POZnBVf/C63yeHFy4zT9Pi` and its newline
- **THEN** weir gives the key of that line, and the one request reached `/.well-known/example/tree-head-key` with no `Authorization`

### Requirement: A key that does not read fails its read

weir SHALL fail the key's read, naming why, where the answer is 200 and its type is not `text/plain`, its body holds more than one line, or its line is not the base64 of the byte 1 and 32 bytes. An answer of another status but 429, 502, 503 and 504 SHALL end the read at once, naming the status.

#### Scenario: A key served as JSON
- **WHEN** the fake cloud answers the key's address 200 with `application/json`
- **THEN** the read fails, naming the type

#### Scenario: A key of 31 bytes
- **WHEN** the fake cloud answers the key's address 200, `text/plain`, with the base64 of the byte 1 and 31 bytes
- **THEN** the read fails, naming the key's length

#### Scenario: No key at the address
- **WHEN** the fake cloud answers the key's address 404
- **THEN** the read fails at once, naming 404, and one request reached it

### Requirement: A store's snapshot is asked on its sync token

weir SHALL ask a store's snapshot with `GET <origin>/sync/snapshot?storeId=<id>`, the store's id that the sync token names, with `Authorization: Bearer <token>`, the sync token that its caller holds, and no statement.

#### Scenario: An ask for the ledger's snapshot
- **WHEN** a caller holding the sync token `bds1.abc` of the store `ledger_acct-1` asks its snapshot
- **THEN** the fake cloud receives one GET at `/sync/snapshot` with the query `storeId=ledger_acct-1` and `Authorization: Bearer bds1.abc`

### Requirement: A snapshot's answer is read against its schema

weir SHALL read a 200 answer to the snapshot ask as `calls/sync` version 1's `SnapshotAnswer`: the store's newest snapshot, with its event, its checkpoint, its bytes' SHA-256 and size and its tables, or none. It SHALL leave out each property that the pinned file lacks, at any depth, and hold the rest to the file. It SHALL fail the ask, naming it, where the rest fails its schema or names another store.

#### Scenario: A snapshot answered
- **WHEN** the fake cloud answers the ledger's ask 200 with a snapshot at event 2 whose checkpoint is a head at size 2
- **THEN** weir gives the snapshot of `ledger_acct-1` at event 2 with that checkpoint

#### Scenario: No snapshot answered
- **WHEN** the fake cloud answers the ledger's ask 200 with `snapshot` null
- **THEN** weir gives that the store keeps no snapshot

#### Scenario: A snapshot of another store
- **WHEN** the fake cloud answers the ledger's ask with the snapshot of `ledger_acct-2`
- **THEN** the ask fails, naming the snapshot ask and both stores

#### Scenario: A snapshot not of its schema
- **WHEN** the fake cloud answers the ledger's ask with a snapshot whose `sha256` is not 64 lowercase hex digits
- **THEN** the ask fails, naming `SnapshotAnswer`'s schema

#### Scenario: A snapshot with a property that the pinned version lacks
- **WHEN** the fake cloud answers the ledger's ask 200 with a snapshot at event 2, and the answer and its snapshot each hold a property `colour` that the version lacks
- **THEN** weir gives the snapshot of `ledger_acct-1` at event 2

### Requirement: The snapshot ask and the key's read try again under the token calls' policy

The snapshot ask and the key's read SHALL try again as the sync token call does, under the same policy, the same bound on its waits and the same reading of `Retry-After`, each try of the ask sending the same sync token. Any other status SHALL end the ask at once, naming it, and each try SHALL run to the family's limit and end at its caller's halt.

#### Scenario: A busy cloud asked a snapshot
- **WHEN** the fake cloud answers the snapshot ask 503, then 200 with no snapshot
- **THEN** the ask gives no snapshot, and two requests reached it, each with the same `Authorization`

#### Scenario: A snapshot ask refused
- **WHEN** the fake cloud answers the snapshot ask 401
- **THEN** the ask fails at once, naming 401, and one request reached it

#### Scenario: A halted ask
- **WHEN** a caller asks a snapshot, or reads the key, with its halt set
- **THEN** no connection reaches the fake cloud, and the call fails with `weir-bounded`'s words for a halted call

### Requirement: No word of a snapshot ask holds its token

No error and no debug form of a snapshot ask or of its answer SHALL hold its sync token.

#### Scenario: A refused ask's words
- **WHEN** a snapshot ask on the sync token `bds1.secret` is answered 401
- **THEN** the error's text and debug form hold no part of `bds1.secret`

### Requirement: The sync calls' Rust is what weir's generator writes

The bodies of the snapshot ask SHALL be the Rust that weir's generator writes from `calls/sync` of the pinned copy of the published schemas, committed in weir-attach, and weir's check SHALL find them alike. The version that weir reads SHALL be one that the copy's marks call stable.

#### Scenario: The committed Rust of the sync calls
- **WHEN** weir's check compares the Rust that the generator writes from `calls/sync` of the pinned copy with the committed files
- **THEN** it finds no difference

#### Scenario: The sync calls' version is stable
- **WHEN** weir's test reads the marks of `calls/sync` in the pinned copy
- **THEN** version 1, which weir reads, is marked stable, and no version of the copy is newer
