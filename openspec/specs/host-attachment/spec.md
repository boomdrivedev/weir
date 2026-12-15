# host-attachment Specification

## Purpose
`host.toml`, a host's attachment to the cloud: the file that names the attached host, its account, the cloud's origin and the drives it serves, beside each tool's own keys, how weir reads it at the path its caller gives, and when weir writes it.

## Requirements

### Requirement: weir reads host.toml at the path its caller gives

weir SHALL read an attachment only from the path its caller gives, and SHALL read no environment variable, setting or machine's name to find it. Where no file is at the path, weir SHALL answer that the host is not attached, and that answer SHALL be no error. Where a file is there, weir SHALL answer the attachment it holds.

#### Scenario: No file
- **WHEN** weir reads the attachment at a path where no file is
- **THEN** it answers that the host is not attached

#### Scenario: A file weir wrote
- **WHEN** weir reads the attachment at a path where it wrote one
- **THEN** it answers the attachment it wrote, the drives in the order written

### Requirement: weir reads host.toml whole and refuses a file it cannot read

weir SHALL refuse a `host.toml` that is not TOML, lacks one of its own keys, gives one of them a value of another type, holds in a drive a key other than `id`, `name` and `stores`, gives `stores` that is not an array of text, names a `format` other than `weir-attachment/1`, or gives a `host_id` that is not `hst-` and 32 lowercase hex digits. Each refusal SHALL name the file and the key, and weir SHALL give every refusal of the file at once.

#### Scenario: A key in a drive that weir does not name
- **WHEN** weir reads a `host.toml` whose drive holds `repositories = []` beside `id`
- **THEN** it refuses the file, naming the file and `repositories`

#### Scenario: Stores that are not an array of text
- **WHEN** weir reads a `host.toml` whose drive holds `stores = "notes"` beside `id`
- **THEN** it refuses the file, naming the file and `drives[0].stores`

#### Scenario: A later format
- **WHEN** weir reads a `host.toml` whose `format` is `weir-attachment/2`
- **THEN** it refuses the file, naming the file and `format`

#### Scenario: Two refusals at once
- **WHEN** weir reads a `host.toml` with no `account_id` and a `host_id` of `host-1`
- **THEN** it refuses the file with two refusals, one naming `account_id` and one naming `host_id`

### Requirement: A tool's own keys in host.toml are kept as given

Each top-level key of `host.toml` other than `format`, `host_id`, `account_id`, `cloud_origin` and `drives` SHALL be a tool's own. weir SHALL give each such key and its value to its caller as written, and SHALL write each one that its caller gives after its own keys, so a tool's ask in the file lasts through an attach.

#### Scenario: A tool's ask read
- **WHEN** weir reads a `host.toml` that holds, after its own keys, a table `workspaces` with `vscode = true`
- **THEN** it answers the attachment, with the table `workspaces` as a tool's own

#### Scenario: A tool's ask written again
- **WHEN** weir writes an attachment whose caller gives the table `workspaces` with `vscode = true` as a tool's own
- **THEN** the file holds weir's keys and drives, then `workspaces` with `vscode = true`, and reads back as the same attachment

### Requirement: The cloud's origin is an origin, and plain HTTP is for this machine alone

`cloud_origin` SHALL be an origin: its scheme, its host in lowercase and its port where it is not the scheme's own, with no path, query or fragment. Its scheme SHALL be `https`, or `http` where its host is `localhost`, `127.0.0.1` or `[::1]`. weir SHALL refuse another origin, on reading and on writing, naming it.

#### Scenario: An origin of this machine over HTTP
- **WHEN** weir reads a `host.toml` whose `cloud_origin` is `http://localhost:8787`
- **THEN** it reads the origin as given

#### Scenario: Another machine over HTTP
- **WHEN** weir reads a `host.toml` whose `cloud_origin` is `http://cloud.example`
- **THEN** it refuses the file, naming `cloud_origin`

#### Scenario: An address with a path
- **WHEN** weir is given the cloud's address `https://Cloud.Example/console/` for an attach
- **THEN** the attachment's origin is `https://cloud.example`

### Requirement: weir writes host.toml only where it is missing or the attach wrote it

weir SHALL write an attachment only where no file is at the path, or the file there begins with the attach's line. It SHALL refuse to write over any other file, naming it, and SHALL leave that file as it was. Before an attach sends its code, weir SHALL answer whether it could write the file, and write nothing.

#### Scenario: A file a person wrote
- **WHEN** weir is asked to write an attachment over a `host.toml` that does not begin with the attach's line
- **THEN** it refuses, naming the file, and the file's bytes are as they were

#### Scenario: A file the attach wrote
- **WHEN** weir is asked to write an attachment over a `host.toml` that it wrote before
- **THEN** it writes the new attachment

#### Scenario: The check before an attach
- **WHEN** weir is asked whether it could write the attachment at a path whose file a person wrote
- **THEN** it answers no, naming the file, and writes nothing

### Requirement: A reader never sees a part of host.toml

weir SHALL write `host.toml` whole: it SHALL write a temporary file in the same folder and move it onto the path, so that a reader finds the file before the write or the file after it, and never a part. It SHALL leave no temporary file behind, whether the write succeeds or fails.

#### Scenario: The folder after a write
- **WHEN** weir writes an attachment into an empty folder
- **THEN** the folder holds `host.toml` alone

### Requirement: A drive holds the stores that its table lists

A drive of `host.toml` SHALL hold each store that its `stores` names, and no other. A drive whose table gives no `stores`, and a drive whose `stores` is empty, SHALL hold no store.

#### Scenario: A drive that names its stores
- **WHEN** a drive of `host.toml` gives `stores = ["notes"]`
- **THEN** it holds the store `notes`, and does not hold the store `files`

#### Scenario: A drive that names no stores
- **WHEN** a drive of `host.toml` gives no `stores`
- **THEN** it reads as a drive whose stores are empty, and holds neither the store `notes` nor the store `files`

#### Scenario: A drive whose stores are empty
- **WHEN** a drive of `host.toml` gives `stores = []`
- **THEN** it holds no store

### Requirement: host.toml names the host, its account, the cloud, its drives and their stores

`host.toml` SHALL be TOML that holds, in this order, `format = "weir-attachment/1"`, `host_id`, `account_id`, `cloud_origin` and one `[[drives]]` table for each drive, each with `id`, `name` where given, and `stores`, the names of the stores that the cloud keeps for the drive, empty where it keeps none. It SHALL hold no key, token, code or other secret. The file that weir writes SHALL begin with the line `# Written by the host's attach: attach again to change it.`

#### Scenario: The file of an attached host
- **WHEN** weir writes the attachment of the host `hst-21fe31dfa154a261626bf854046fd227`, its account `acct-1`, the cloud `https://cloud.example` and the drives `atlas` and `boreas`, each with its id
- **THEN** the file begins with the attach's line, then `format`, `host_id`, `account_id` and `cloud_origin` with those values, then two `[[drives]]` tables in that order, and, with no tool's key given, holds no other key

#### Scenario: A drive with no name
- **WHEN** weir writes an attachment whose one drive has an id, no name and no store
- **THEN** its `[[drives]]` table holds `id` and `stores = []` alone

#### Scenario: A drive with its stores
- **WHEN** weir writes an attachment whose one drive has an id, the name `atlas` and the stores `notes` and `files`
- **THEN** its `[[drives]]` table holds `id`, `name` and `stores = ["notes", "files"]`, and reads back as the same attachment

#### Scenario: The attach writes each drive's stores
- **WHEN** weir writes the attachment that an attach answers from the cloud's answer, which gives the drive `atlas` the stores `notes` and `files` and the drive `boreas` no store
- **THEN** the `[[drives]]` table of `atlas` holds `stores = ["notes", "files"]`, and the table of `boreas` holds `stores = []`
