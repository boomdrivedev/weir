# Spec Delta

## ADDED Requirements

### Requirement: A stable event's mark never changes

An event's file of a carried version that holds `x-skippable` where the file at the stable release before holds none, or holds none where that file holds it, SHALL be a file changed other than by growth, whatever else it holds. An event's file that the stable release before did not hold SHALL pass with the mark or without it.

#### Scenario: A mark put on
- **WHEN** `v1/NoteWritten.schema.json` holds what it held at `v0.1.0`, the stable release before, and `"x-skippable": true` more
- **THEN** the check fails, naming the event `v1.NoteWritten` as changed, and `v0.1.0`

#### Scenario: A mark taken off
- **WHEN** `v1/NoteWritten.schema.json` held `"x-skippable": true` at `v0.1.0`, and holds all else that it held and no `x-skippable`
- **THEN** the check fails, naming the event `v1.NoteWritten` as changed, and `v0.1.0`

#### Scenario: A mark put on beside a property added
- **WHEN** `v1/NoteWritten.schema.json` holds what it held at `v0.1.0`, a property `summary` more, which its `required` does not name, and `"x-skippable": true` more
- **THEN** the check fails, naming the event `v1.NoteWritten` as changed, and gives no growth of version 1

#### Scenario: A marked event grown
- **WHEN** `v1/NoteWritten.schema.json` held `"x-skippable": true` at `v0.1.0`, and holds what it held and a property `summary` more, which its `required` does not name
- **THEN** the check passes, and gives version 1 as grown by the property `summary` of `v1.NoteWritten`

#### Scenario: A marked event added
- **WHEN** `v1/NoteArchived.schema.json`, which holds `"x-skippable": true`, is in the schema's folder, and `v0.1.0` holds no such file
- **THEN** the check passes, and gives version 1 as grown by the event `v1.NoteArchived`

## MODIFIED Requirements

### Requirement: The check passes exactly where each carried version only grew

For every stable release's folder and every schema's folder, the check SHALL give no difference exactly where each version that the stable release's folder holds only grew in the schema's folder, and SHALL give exactly the events, properties and shared definitions that each grew by.

#### Scenario: Any two folders
- **WHEN** weir's property test generates a stable release's folder of events, shared definitions and other files, each event, definition and property with notes or none, and each event marked skippable or not, and a schema's folder made from it by edits that each keep, grow, change, add or remove a file or a version, change a note, or put a mark on an event or take it off, and runs the check over them
- **THEN** the check gives no difference exactly where each version of the stable release's folder only grew in the schema's folder, and gives exactly the events, properties and definitions that the edits added to those versions
