# host-drives Specification

## Purpose
Every drive that a host keeps, read from the host's `host.toml` files: the host's own file, which lists each drive that no account holds and names the default drive, each account's file under `accounts/`, and the one list of the host's drives that weir gives every tool.

## Requirements

### Requirement: The host's own host.toml names its format, its default drive and its drives

The host's own `host.toml` SHALL be TOML that holds `format = "weir-host-drives/1"`, `default_drive` where the host names one, and one `[[drives]]` table for each drive that no account holds, each with `id` and, where given, `name` and `repositories`, each repository `<owner>/<name>`. Each other top-level key SHALL be a tool's own, which weir SHALL give its caller as written.

#### Scenario: Two drives and a default
- **WHEN** weir reads a host's own `host.toml` that holds the format, `default_drive = "0193-c2"`, the drive `0193-c2` named `work` with the repositories `example/notes` and `example/site`, and the drive `0193-f9` with no name and no repositories
- **THEN** it answers the default `0193-c2` and the two drives in that order, `work` with its two repositories and `0193-f9` with no name and none

#### Scenario: A file of its format alone
- **WHEN** weir reads a host's own `host.toml` that holds only `format = "weir-host-drives/1"`
- **THEN** it answers no default drive and no drive

#### Scenario: A tool's own key
- **WHEN** weir reads a host's own `host.toml` that holds, beside its own keys, a table `workspaces` with `vscode = true`
- **THEN** it answers the file's drives, with the table `workspaces` as a tool's own

### Requirement: weir reads the host's own host.toml whole and refuses a file it cannot read

weir SHALL refuse a host's own `host.toml` that is not TOML, lacks `format` or names another, gives a key a value of another type, holds in a drive a key other than `id`, `name` and `repositories`, gives a drive or `default_drive` an id that is not letters, digits, `-` and `_`, gives a repository that is not `<owner>/<name>`, or gives one id to two drives. Each refusal SHALL name the file and the key, and weir SHALL give every refusal at once.

#### Scenario: A file with no format
- **WHEN** weir reads a host's own `host.toml` that holds `default_drive = "0193-c2"` and no `format`
- **THEN** it refuses the file, naming the file and `format`

#### Scenario: A key of an account's file in a drive
- **WHEN** weir reads a host's own `host.toml` whose drive holds `stores = ["notes"]` beside `id`
- **THEN** it refuses the file, naming the file and `drives[0].stores`

#### Scenario: One id for two drives
- **WHEN** weir reads a host's own `host.toml` whose two drives each have the id `0193-c2`
- **THEN** it refuses the file, naming the file and `drives[1].id`

#### Scenario: Three refusals at once
- **WHEN** weir reads a host's own `host.toml` whose `default_drive` is `a/b`, and whose one drive has no `id` and the repository `notes`
- **THEN** it refuses the file with three refusals, naming `default_drive`, `drives[0].id` and `drives[0].repositories`

### Requirement: weir reads the host's drives at the folder its caller gives

weir SHALL read the host's drives only from the folder that its caller gives: the host's own `host.toml` at the folder's top, and each account's `host.toml` at `accounts/<account>/host.toml` of it. It SHALL read no environment variable, setting or machine's name to find them. A file that is not there SHALL give no drive and no error.

#### Scenario: An empty folder
- **WHEN** weir lists the drives of an empty folder
- **THEN** it answers no drive, no default drive and no file that does not read

#### Scenario: An account's folder with no host.toml
- **WHEN** weir lists the drives of a folder whose `accounts/acct-1/` holds no `host.toml`
- **THEN** it answers no drive and no file that does not read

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

### Requirement: An account's drive keeps the repositories registered to it

weir SHALL read the repositories of a drive of an account's `host.toml` from the file's `registered_repositories` table, under the drive's id: an array of `<owner>/<name>`, or a table of each `<owner>/<name>` to its record, whose `was` array gives the repository's earlier names. A drive with no entry there, or an entry of another form, SHALL keep no repository.

#### Scenario: The repositories as an array
- **WHEN** an account's `host.toml` names the drive `d1` and its `registered_repositories` gives `d1` the array `["example/notes"]`
- **THEN** weir lists `d1` with the repository `example/notes` and no earlier name

#### Scenario: The repositories with their earlier names
- **WHEN** an account's `host.toml` names the drive `d1` and its `registered_repositories` gives `d1` the table `"example/notes" = { id = 1, was = ["other/notes"] }`
- **THEN** weir lists `d1` with the repository `example/notes`, whose earlier name is `other/notes`

#### Scenario: A drive whose repositories were never sent
- **WHEN** an account's `host.toml` names the drive `d1` and holds no `registered_repositories`
- **THEN** weir lists `d1` with no repository

### Requirement: A host.toml that does not read is given beside the list

Where a `host.toml` of the folder does not read, weir SHALL list the drives of each file that reads, and SHALL give each file that does not read beside the list, with its refusals, in the order the files were read. Where the folder's `accounts` cannot be listed, weir SHALL refuse, naming it.

#### Scenario: An account's file of a later format
- **WHEN** `accounts/acct-1/host.toml` names the format `weir-attachment/2`, and `accounts/acct-2/host.toml` names the drive `d2`
- **THEN** weir lists `d2`, and gives the file of `acct-1` as one that does not read, naming its `format`

#### Scenario: The host's own file that does not read
- **WHEN** the host's own `host.toml` names the format `weir-host-drives/2`
- **THEN** weir lists no drive of it, names no default drive, and gives it as a file that does not read, naming its `format`

#### Scenario: An accounts folder that is a file
- **WHEN** the folder holds a file named `accounts`
- **THEN** weir refuses, naming `accounts`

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
