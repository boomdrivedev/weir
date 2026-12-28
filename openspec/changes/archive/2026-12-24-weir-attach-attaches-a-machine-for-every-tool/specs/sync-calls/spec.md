# Spec Delta

## MODIFIED Requirements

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
