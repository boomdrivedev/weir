# sync-calls Specification

## Purpose
A host's calls at the cloud's sync door and its head key: the snapshot ask on a store's sync token, the change of what the host says of itself to a store and the read of the hosts connected to it, the read of the cloud's tree-head keys over the connection that the host syncs by, the words of the cloud's heads that the caller gives, and the bodies of `calls/sync` that weir's generator writes.

## Requirements

### Requirement: The caller gives the words of the cloud's heads

weir SHALL take from its caller the domain of each signed head's origin and the word of the head key's address, both words of the cloud's that name the family's distribution. It SHALL refuse, before any call, a domain that is empty or holds `/`, `+`, a space or a control character, and a word that is not lowercase letters, digits and `-`, starting with a letter, naming the word and none of a credential.

#### Scenario: The words of the tests
- **WHEN** a caller gives the domain `example.dev` and the word `example`
- **THEN** weir takes both

#### Scenario: A word of no form
- **WHEN** a caller gives the domain `example.dev/x`, or the word `Example`
- **THEN** weir refuses it before any call, naming the domain or the word

### Requirement: The head keys are read at the cloud's origin

weir SHALL read the cloud's tree-head keys with `GET <origin>/.well-known/<word>/tree-head-key`, at the cloud's origin that the host syncs with, and SHALL send no credential with it. A 200 answer whose type is `text/plain` and whose body is one line or several, each the base64 of the byte 1 and an Ed25519 public key of 32 bytes, with or without the last newline, SHALL give those keys in their order: the current key first, each earlier one after it. A key written twice SHALL keep its first place.

#### Scenario: The key served
- **WHEN** the fake cloud answers the key's address 200, `text/plain`, with the line `AX8jjWR1nVV/kJTZiZ+he/POZnBVf/C63yeHFy4zT9Pi` and its newline
- **THEN** weir gives the key of that line, and the one request reached `/.well-known/example/tree-head-key` with no `Authorization`

#### Scenario: Two keys served
- **WHEN** the fake cloud answers the key's address 200, `text/plain`, with the lines of two keys
- **THEN** weir gives both keys, the first as the current one

### Requirement: A key that does not read fails its read

weir SHALL fail the keys' read, naming why, where the answer is 200 and its type is not `text/plain`, or a line of its body is not the base64 of the byte 1 and an Ed25519 public key of 32 bytes. For such a line it SHALL give no key of the answer, and name the line by its number. An answer of another status but 429, 502, 503 and 504 SHALL end the read at once, naming the status.

#### Scenario: A key served as JSON
- **WHEN** the fake cloud answers the key's address 200 with `application/json`
- **THEN** the read fails, naming the type

#### Scenario: A key of 31 bytes
- **WHEN** the fake cloud answers the key's address 200, `text/plain`, with the base64 of the byte 1 and 31 bytes
- **THEN** the read fails, naming the key's length

#### Scenario: A line that does not read
- **WHEN** the fake cloud answers the key's address 200, `text/plain`, with a key's line and then `no key`
- **THEN** the read fails, naming line 2, and gives no key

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

### Requirement: A host's facts are spelled as the calls spell them

weir SHALL give a host's facts, the hosts connected to a store and the cloud's refusal of facts as types of its own, whose JSON is that of `HostFacts`, `ConnectedHostsAnswer` and `Refusal` of the calls `sync`. The types are written by hand, and weir's check SHALL hold them to the examples of the three forms.

#### Scenario: The examples of the forms
- **WHEN** weir reads each example of the three forms and writes it back
- **THEN** each is the same JSON, `6` cores as `6` and `0.5` as `0.5`

### Requirement: A caller measures its host's facts

weir SHALL give its caller the number of bytes of a host's facts that the cloud takes, 2,048, and the facts' JSON to measure. It SHALL pass the facts on as its caller gives them, however long, the one entry `*` for every repository of the drive among them.

#### Scenario: Facts for every repository
- **WHEN** a caller gives facts whose repositories that take no push are the one entry `*`
- **THEN** their JSON holds that one entry, and nothing in its place

### Requirement: A connect's header carries a host's facts

weir SHALL form the header of a connect that carries a host's facts: its name the first word of the calls' labels, which the caller gives, and `-host-facts`, its value the facts' JSON, percent-encoded.

#### Scenario: Facts with a space and a letter outside ASCII
- **WHEN** a caller with the word `example` forms the header of facts whose host is `a b+é`
- **THEN** the header is `example-host-facts`, and its value starts with `%7B%22host%22%3A%22a%20b%2B%C3%A9%22`

### Requirement: A change of a host's facts is one call of one try

weir SHALL change a host's facts with `POST <origin>/sync/hosts?storeId=<id>`, the facts whole as its JSON body, on the store's sync token that its caller holds, and SHALL read 204 as taken. It SHALL make one try, since the caller alone knows whether the facts are still the newest. A 400 with a refusal SHALL fail the call with the check that refused and the cloud's words.

#### Scenario: Facts that the cloud takes
- **WHEN** a caller changes its facts and the fake cloud answers 204
- **THEN** the call passes, and the cloud received one POST with the facts and `Authorization: Bearer <token>`

#### Scenario: Facts that the cloud refuses
- **WHEN** the fake cloud answers 400 with `refused` as `host` and its words
- **THEN** the call fails with `host` and the same words

#### Scenario: A busy cloud
- **WHEN** the fake cloud answers the change 503
- **THEN** the call fails as one that a later try may pass, and one request reached the cloud

### Requirement: The hosts connected to a store are asked on its sync token

weir SHALL ask the hosts connected to a store with `GET <origin>/sync/hosts?storeId=<id>` on the store's sync token, and SHALL give each host's facts and when the cloud last saw it. The ask tries again as the snapshot ask does. It SHALL fail where the answer names another store.

#### Scenario: Two hosts connected
- **WHEN** the fake cloud answers with the hosts `deneb` and `vega`
- **THEN** weir gives both, each with its facts and its `last_seen_at`

### Requirement: The sync calls' Rust is what weir's generator writes

The bodies of the snapshot ask SHALL be the Rust that weir's generator writes from `calls/sync` of the pinned copy of the published schemas, committed in weir-attach, and weir's check SHALL find them alike. The version that weir reads SHALL be one that the copy's marks call stable.

#### Scenario: The committed Rust of the sync calls
- **WHEN** weir's check compares the Rust that the generator writes from `calls/sync` of the pinned copy with the committed files
- **THEN** it finds no difference

#### Scenario: The sync calls' version is stable
- **WHEN** weir's test reads the marks of `calls/sync` in the pinned copy
- **THEN** version 1, which weir reads, is marked stable, and no version of the copy is newer
