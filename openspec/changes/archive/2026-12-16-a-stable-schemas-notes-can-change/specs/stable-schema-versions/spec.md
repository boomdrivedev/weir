# Spec Delta

## ADDED Requirements

### Requirement: A schema's notes can change

Before it compares an event's file or a version's shared definitions, the check SHALL take each `description`, `examples` and `$comment` out of the file's schema and out of each schema beneath it: each property's and definition's, the schema of `additionalProperties` and of `items`, and each variant of `oneOf`. It SHALL take no property or definition out by its name, and no other keyword.

#### Scenario: A description changed
- **WHEN** `v1/NoteWritten.schema.json` holds what it held at `v0.1.0`, the stable release before, but for its `description`
- **THEN** the check passes, and gives no growth of version 1

#### Scenario: A property's example and comment changed
- **WHEN** `v1/NoteWritten.schema.json` holds what it held at `v0.1.0` but for the `examples` and the `$comment` of its property `text`
- **THEN** the check passes, and gives no growth of version 1

#### Scenario: A shared definition's description changed
- **WHEN** `v1/shared.schema.json` holds what it held at `v0.1.0` but for the description of its definition `text`
- **THEN** the check passes, and gives no growth of version 1

#### Scenario: A note beneath a property's values, items and variants changed
- **WHEN** the property `labels` of `v1/NoteWritten.schema.json` holds what it held at `v0.1.0` but for a `description` and a `$comment` of the variants of the `oneOf` of the `items` of its `additionalProperties`
- **THEN** the check passes, and gives no growth of version 1

#### Scenario: A property named as a note removed
- **WHEN** `v1/NoteWritten.schema.json` held a property `description` at `v0.1.0`, and holds none now
- **THEN** the check fails, naming the event `v1.NoteWritten` as changed, and `v0.1.0`

#### Scenario: A title changed
- **WHEN** `v1/NoteWritten.schema.json` holds what it held at `v0.1.0` and a `title` more
- **THEN** the check fails, naming the event `v1.NoteWritten` as changed, and `v0.1.0`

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
- **WHEN** `v1/shared.schema.json` differs from the file at `v0.1.0`, the stable release before, in the `type` of its definition `text`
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
- **WHEN** weir's property test generates a stable release's folder of events, shared definitions and other files, each event, definition and property with notes or none, and a schema's folder made from it by edits that each keep, grow, change, add or remove a file or a version, or change a note, and runs the check over them
- **THEN** the check gives no difference exactly where each version of the stable release's folder only grew in the schema's folder, and gives exactly the events, properties and definitions that the edits added to those versions

### Requirement: A file grows by properties that no event requires and by shared definitions

Two files that hold the same JSON value, their notes taken out, SHALL be the same. An event's file SHALL grow where both hold JSON objects, each member but `properties` is the same in both, and the later file's `properties` holds each property of the earlier's, the same, and others that its `required` does not name. A `shared.schema.json` SHALL grow likewise by the definitions of its `$defs`, and one the stable release did not hold, whose `$defs` is an object, SHALL grow by each of them.

#### Scenario: A property that no event requires added
- **WHEN** `v1/NoteWritten.schema.json` holds what it held at `v0.1.0`, the stable release before, and a property `summary` more, which its `required` does not name
- **THEN** the check passes, and gives version 1 as grown by the property `summary` of `v1.NoteWritten`

#### Scenario: A property that the event requires added
- **WHEN** `v1/NoteWritten.schema.json` holds what it held at `v0.1.0`, and a property `summary` more, which its `required` names
- **THEN** the check fails, naming the event `v1.NoteWritten` as changed, and `v0.1.0`

#### Scenario: A description changed beside a property added
- **WHEN** `v1/NoteWritten.schema.json` holds a property `summary` more, which its `required` does not name, and a `description` other than the one it held at `v0.1.0`
- **THEN** the check passes, and gives version 1 as grown by the property `summary` of `v1.NoteWritten`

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
