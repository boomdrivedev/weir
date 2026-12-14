# tool-drive Specification

## Purpose
Which drive a tool takes, the same way for every tool of the family: the drive it names, else its variable's, else the drive that keeps the repository it runs in, else the host's default drive, each read against the list of the host's drives, and each refusal.

## Requirements

### Requirement: A tool's drive is its named drive, else its variable's, else its repository's, else the default

weir SHALL take a tool's drive from what the tool gives: the drive it names, else its variable's value, else the drive that keeps the repository that the tool runs in, else the host's default drive. weir SHALL pass over an empty value as one not given. It SHALL answer the drive's id, which of the four gave it, and the drive's entry in the list of the host's drives, where it has one.

#### Scenario: Each of the four
- **WHEN** the host lists `d1`, `d2`, `d3` keeping `example/notes`, and the default `d4`, and a tool gives in turn the name `d1` with the variable `d2` and the repository `example/notes`, the variable `d2` with the repository, the repository alone, and nothing
- **THEN** weir takes `d1` as named, `d2` as the variable's, `d3` as the repository's and `d4` as the default, each with its entry

#### Scenario: An empty name
- **WHEN** the host lists `d2` and a tool gives an empty name and the variable `d2`
- **THEN** weir takes `d2` as the variable's

#### Scenario: The first one given, for every ask
- **WHEN** a tool gives any of a name, a variable and a repository, each a drive or a repository that the host lists, or empty, on a host whose default drive it lists
- **THEN** weir takes the drive of the first one given and not empty, in the order name, variable, repository, else the default

### Requirement: A drive is named by its id or by its name

weir SHALL take a drive that the tool names, or that its variable names, as the listed drive of that id, else the one listed drive of that name. weir SHALL refuse a name that two listed drives hold, naming the name and each drive's id. Where no listed drive has that id or that name, weir SHALL take the text as the id of a drive that the host does not list, with no entry, where it is letters, digits, `-` and `_`, and SHALL refuse it otherwise, naming it.

#### Scenario: A drive named by its name
- **WHEN** the host lists the drive `0193-c2` named `work`, and a tool names `work`
- **THEN** weir takes `0193-c2` as named, with its entry

#### Scenario: An id before a name
- **WHEN** the host lists the drive `work` with no name and the drive `0193-c2` named `work`, and a tool names `work`
- **THEN** weir takes the drive `work`

#### Scenario: One name for two drives
- **WHEN** the host lists `d1` and `d2`, each named `work`, and a tool names `work`
- **THEN** weir refuses, naming `work`, `d1` and `d2`

#### Scenario: An id that the host does not list
- **WHEN** the host lists no drive, and a tool names `7c9e6679-7425-40de-944b-e07fc1f90ae7`
- **THEN** weir takes `7c9e6679-7425-40de-944b-e07fc1f90ae7` as named, with no entry

#### Scenario: A name that is no drive's id
- **WHEN** the host lists no drive named `my work`, and a tool names `my work`
- **THEN** weir refuses, naming `my work`

### Requirement: A repository's drive is the one listed drive that keeps it

The drive that keeps a repository SHALL be the listed drive whose repositories hold its `<owner>/<name>`, or one of their earlier names, in any case. Where two listed drives keep it, weir SHALL refuse, naming the repository and each drive's id. Where no listed drive keeps it, weir SHALL take the host's default drive.

#### Scenario: A repository by an earlier name
- **WHEN** the host lists `d1`, whose repository `example/notes` was `other/notes`, and a tool runs in `Other/Notes`
- **THEN** weir takes `d1` as the repository's

#### Scenario: A repository that two drives keep
- **WHEN** the host lists `d1` and `d2`, each keeping `example/notes`, and a tool runs in `example/notes`
- **THEN** weir refuses, naming `example/notes`, `d1` and `d2`

#### Scenario: A repository that no drive keeps
- **WHEN** the host lists `d1` keeping `example/notes` and the default `d2`, and a tool runs in `example/site`
- **THEN** weir takes `d2` as the default

### Requirement: The default drive is the listed drive that the host's own file names

The host's default drive SHALL be the listed drive whose id the host's own `host.toml` gives as `default_drive`, in whichever file the drive is listed. Where the host's own file is missing, gives no `default_drive`, or gives one that no file lists, weir SHALL refuse to take the default, naming the host's own file.

#### Scenario: A default that has joined an account
- **WHEN** the host's own `host.toml` names the default `d1`, `accounts/acct-1/host.toml` names `d1`, and a tool gives nothing
- **THEN** weir takes `d1` as the default, with the file of `acct-1`

#### Scenario: A host with no default
- **WHEN** the host's own `host.toml` names no default, and a tool gives nothing
- **THEN** weir refuses, naming the host's own `host.toml`

#### Scenario: A default that no file lists
- **WHEN** the host's own `host.toml` names the default `d9` and lists no drive `d9`, no account's file names `d9`, and a tool gives nothing
- **THEN** weir refuses, naming `d9` and the host's own `host.toml`

### Requirement: A host.toml that does not read refuses a drive it could hold

Where a `host.toml` of the host does not read, weir SHALL refuse to take a drive that it finds in no file that reads, naming each file that does not read and its refusals: a named drive or a variable's that no file that reads lists, a repository that none keeps, and the default. A drive that a file that reads lists SHALL be taken whatever another file holds.

#### Scenario: A named drive beside a file that does not read
- **WHEN** `accounts/acct-1/host.toml` names the format `weir-attachment/2`, and a tool names `d1`, which no file that reads lists
- **THEN** weir refuses, naming the file of `acct-1` and its `format`

#### Scenario: A listed drive beside a file that does not read
- **WHEN** `accounts/acct-1/host.toml` names the format `weir-attachment/2`, `accounts/acct-2/host.toml` names `d2`, and a tool names `d2`
- **THEN** weir takes `d2` as named, with the file of `acct-2`

#### Scenario: A repository beside a file that does not read
- **WHEN** `accounts/acct-1/host.toml` names the format `weir-attachment/2`, the host's own `host.toml` names the default `d2` and lists it, and a tool runs in `example/notes`, which no file that reads keeps
- **THEN** weir refuses, naming the file of `acct-1` and its `format`
