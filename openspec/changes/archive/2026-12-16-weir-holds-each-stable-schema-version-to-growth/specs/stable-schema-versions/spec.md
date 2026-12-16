# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Each carried version keeps the stable release's folder`
- TO: `### Requirement: Each carried version only grows since the stable release`

- FROM: `### Requirement: The check passes exactly where each carried version is as the stable release held it`
- TO: `### Requirement: The check passes exactly where each carried version only grew`

## MODIFIED Requirements

### Requirement: Each carried version only grows since the stable release

The check SHALL compare each file under each carried version's folder with the file at the same path at the stable release before. A file SHALL pass where it is the same or grew, and an event's file that the stable release did not hold SHALL pass. The check SHALL fail on each other file added, on each file removed, on each file changed other than by growth, and once on a carried version that the schema's folder no longer holds.

#### Scenario: Alike
- **WHEN** `v1` holds, file for file and byte for byte, what it held at `v0.1.0`, the stable release before
- **THEN** the check passes

#### Scenario: An event added
- **WHEN** `v1/NoteArchived.schema.json` is in the schema's folder, and `v0.1.0`, the stable release before, holds no such file
- **THEN** the check passes, and gives version 1 as grown by the event `v1.NoteArchived`

#### Scenario: An event changed
- **WHEN** `v1/NoteWritten.schema.json` differs from the file at `v0.1.0`, the stable release before, in its `required`
- **THEN** the check fails, naming the event `v1.NoteWritten` as changed, and `v0.1.0`

#### Scenario: An event removed
- **WHEN** `v0.1.0`, the stable release before, holds `v1/NoteArchived.schema.json`, and the schema's folder holds no such file
- **THEN** the check fails, naming version 1, the event `v1.NoteArchived` as removed, and `v0.1.0`

#### Scenario: The shared definitions changed
- **WHEN** `v1/shared.schema.json` differs from the file at `v0.1.0`, the stable release before, in the description of its definition `text`
- **THEN** the check fails, naming version 1, its shared definitions as changed, and `v0.1.0`

#### Scenario: A file that is no event's added
- **WHEN** `v1/notes.txt` is in the schema's folder, and `v0.1.0`, the stable release before, holds no such file
- **THEN** the check fails, naming version 1, the file `v1/notes.txt` as added, and `v0.1.0`

#### Scenario: A carried version removed
- **WHEN** `v0.1.0`, the stable release before, holds `v1`, and the schema's folder holds no `v1`
- **THEN** the check fails once for version 1, naming it as removed and `v0.1.0`

### Requirement: The check passes exactly where each carried version only grew

For every stable release's folder and every schema's folder, the check SHALL give no difference exactly where each version that the stable release's folder holds only grew in the schema's folder, and SHALL give exactly the events, properties and shared definitions that each grew by.

#### Scenario: Any two folders
- **WHEN** weir's property test generates a stable release's folder of events, shared definitions and other files, and a schema's folder made from it by edits that each keep, grow, change, add or remove a file or a version, and runs the check over them
- **THEN** the check gives no difference exactly where each version of the stable release's folder only grew in the schema's folder, and gives exactly the events, properties and definitions that the edits added to those versions

### Requirement: Each difference names its file in the terms of the schema

Each difference SHALL name an event's file by the event's name, `v<N>.<Name>`, the file `shared.schema.json` as its version's shared definitions, and any other file by its path in its version's folder. Each SHALL name the stable release before as its caller gave it. The check SHALL give its differences in the order of their versions' numbers, then of their files' names.

#### Scenario: Differences in order
- **WHEN** `v2/NoteWritten.schema.json`, `v1/shared.schema.json` and `v1/notes.txt` each differ, other than by growth, from the files at `v0.3.0`, the stable release before, which holds `v1` and `v2`
- **THEN** the check gives three differences, in order: the shared definitions of version 1, `v1/notes.txt`, and the event `v2.NoteWritten`, each naming `v0.3.0`

## ADDED Requirements

### Requirement: A file grows by properties that no event requires and by shared definitions

Two files that hold the same JSON value SHALL be the same. An event's file SHALL grow where both hold JSON objects, each member but `properties` is the same in both, and the later file's `properties` holds each property of the earlier's, the same, and others that its `required` does not name. A `shared.schema.json` SHALL grow likewise by the definitions of its `$defs`, and one the stable release did not hold, whose `$defs` is an object, SHALL grow by each of them.

#### Scenario: A property that no event requires added
- **WHEN** `v1/NoteWritten.schema.json` holds what it held at `v0.1.0`, the stable release before, and a property `summary` more, which its `required` does not name
- **THEN** the check passes, and gives version 1 as grown by the property `summary` of `v1.NoteWritten`

#### Scenario: A property that the event requires added
- **WHEN** `v1/NoteWritten.schema.json` holds what it held at `v0.1.0`, and a property `summary` more, which its `required` names
- **THEN** the check fails, naming the event `v1.NoteWritten` as changed, and `v0.1.0`

#### Scenario: A description changed beside a property added
- **WHEN** `v1/NoteWritten.schema.json` holds a property `summary` more, which its `required` does not name, and a `description` other than the one it held at `v0.1.0`
- **THEN** the check fails, naming the event `v1.NoteWritten` as changed, and `v0.1.0`

#### Scenario: A shared definition added
- **WHEN** `v1/shared.schema.json` holds each definition it held at `v0.1.0`, the same, and a definition `tag` more
- **THEN** the check passes, and gives version 1 as grown by the shared definition `tag`

#### Scenario: Shared definitions added to a version that had none
- **WHEN** `v0.1.0` holds no `v1/shared.schema.json`, and the schema's folder holds one whose `$defs` holds `tag`
- **THEN** the check passes, and gives version 1 as grown by the shared definition `tag`

#### Scenario: The same JSON in other bytes
- **WHEN** `v1/NoteWritten.schema.json` holds the JSON value it held at `v0.1.0`, written with other spaces and its members in another order
- **THEN** the check passes, and gives no growth of version 1

#### Scenario: A file that is no JSON object
- **WHEN** `v1/NoteWritten.schema.json` differs from the file at `v0.1.0`, and either of the two is not a JSON object
- **THEN** the check fails, naming the event `v1.NoteWritten` as changed, and `v0.1.0`

### Requirement: The check gives what each carried version grew by

With its differences, the check SHALL give each growth of each carried version, whether or not it fails: each event's file added, each property added to an event, and each shared definition added, each naming its version. It SHALL give them in the order of their versions' numbers, then of their files as it orders its differences, then of the properties' or the definitions' names.

#### Scenario: Growths in order
- **WHEN** since `v0.1.0`, `v1` gained the shared definition `tag`, the event `NoteArchived` and the property `summary` of `NoteWritten`, and `v2` gained the property `labels` of `NoteWritten`
- **THEN** the check passes, and gives, in order, version 1's definition `tag`, the event `v1.NoteArchived`, the property `summary` of `v1.NoteWritten`, and the property `labels` of `v2.NoteWritten`

#### Scenario: A growth beside a difference
- **WHEN** since `v0.1.0`, `v1` gained the event `NoteArchived`, and `v1/NoteWritten.schema.json` changed other than by growth
- **THEN** the check fails, naming the event `v1.NoteWritten` as changed, and gives version 1 as grown by the event `v1.NoteArchived`
