## MODIFIED Requirements

### Requirement: weir lists every drive that the host keeps, each once

weir SHALL list each drive of each account's `host.toml` that reads, the accounts in the order of their folders' names and each file's drives in its order, then each drive of the host's own `host.toml`, in its order. Each drive's id SHALL be listed once, at its first. Each drive SHALL carry its name and its repositories, and a drive of an account's file SHALL carry that file, its account and its stores, none where its table gives none.

#### Scenario: Two accounts and the host's own drives
- **WHEN** `accounts/acct-2/host.toml` names the drive `d2` with no `stores`, `accounts/acct-1/host.toml` names `d1` with `stores = ["notes"]`, and the host's own `host.toml` lists `d3` and names it the default
- **THEN** weir lists `d1` with the file of `acct-1`, its account and the store `notes`, then `d2` with the file of `acct-2`, its account and no store, then `d3` with no account, and the default `d3`

#### Scenario: A drive that has joined an account
- **WHEN** `accounts/acct-1/host.toml` names the drive `d1`, and the host's own `host.toml` lists `d1` too
- **THEN** weir lists `d1` once, with the file of `acct-1` and its account

#### Scenario: Two accounts that name one drive
- **WHEN** `accounts/acct-1/host.toml` and `accounts/acct-2/host.toml` each name the drive `d1`
- **THEN** weir lists `d1` once, with the file of `acct-1`

## ADDED Requirements

### Requirement: A listed drive syncs only the stores that its account's file lists

weir SHALL answer that a store of a listed drive syncs only where an account's `host.toml` names the drive and lists the store among the drive's stores. A drive of the host's own `host.toml` alone SHALL sync no store, and no drive SHALL sync the store `ledger`, whose copy follows the account and not a drive.

#### Scenario: A drive that lists its stores
- **WHEN** `accounts/acct-1/host.toml` names `d1` with `stores = ["notes"]`
- **THEN** weir answers that `d1` syncs `notes` and does not sync `files`

#### Scenario: A drive that lists no stores
- **WHEN** `accounts/acct-1/host.toml` names `d1` with no `stores`
- **THEN** weir answers that `d1` syncs neither `notes` nor `files`

#### Scenario: A drive of the host's own file
- **WHEN** the host's own `host.toml` lists `d3`, and no account's file names it
- **THEN** weir answers that `d3` syncs neither `notes` nor `files`

#### Scenario: A drive that lists the ledger
- **WHEN** `accounts/acct-1/host.toml` names `d1` with `stores = ["ledger", "notes"]`
- **THEN** weir answers that `d1` syncs `notes` and does not sync `ledger`
