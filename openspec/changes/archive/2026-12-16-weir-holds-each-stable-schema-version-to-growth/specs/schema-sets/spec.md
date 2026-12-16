# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: The set compare passes exactly where each stable version is kept`
- TO: `### Requirement: The set compare passes exactly where each stable version only grew`

## MODIFIED Requirements

### Requirement: The set compare holds each version of the stable set

The set compare SHALL hold a candidate set to a stable set: each version of each schema of the stable set SHALL be in the candidate, at the same schema's path, the same or only grown, as weir's stable check holds a carried version. It SHALL compare no version that the stable set does not hold, and no file that lies in no version.

#### Scenario: Stable versions kept, new versions and schemas added
- **WHEN** the stable set holds `stores/notes` versions 1 and 2, and the candidate holds both as the stable set held them, a `stores/notes/v3`, and a schema `stores/tasks`
- **THEN** the compare passes, and compares versions 1 and 2 of `stores/notes` alone

#### Scenario: A file beside the versions changed
- **WHEN** the candidate holds each stable version as the stable set held it, and its `stores/notes/marks.json` and `LICENSE` differ from the stable set's
- **THEN** the compare passes

#### Scenario: A stable event grown
- **WHEN** the candidate's `stores/notes/v1/NoteWritten.schema.json` holds what the stable set's held and a property `summary` more, which its `required` does not name
- **THEN** the compare passes, and gives `stores/notes` version 1 as grown by the property `summary` of `v1.NoteWritten`

### Requirement: Each change of a stable version is named

The set compare SHALL fail, as weir's stable check fails a carried version, on each file of a stable version that the candidate removed, on each file but an event's that it added, on each file that changed other than by growth, and once on each stable version that the candidate's schema no longer holds, a schema the candidate lacks holding none. Each difference SHALL name the schema, the version, the file as weir's stable check names a file of a version, and the stable set.

#### Scenario: An event changed
- **WHEN** the candidate's `stores/notes/v1/NoteWritten.schema.json` differs from the stable set's in its `required`
- **THEN** the compare fails, naming `stores/notes`, the event `v1.NoteWritten` as changed, and the stable set

#### Scenario: An event added to a stable version
- **WHEN** the candidate holds `stores/notes/v1/NoteArchived.schema.json`, and the stable set's `stores/notes/v1` holds no such file
- **THEN** the compare names no change, and gives `stores/notes` version 1 as grown by the event `v1.NoteArchived`

#### Scenario: A file that is no event's added to a stable version
- **WHEN** the candidate holds `stores/notes/v1/notes.txt`, and the stable set's `stores/notes/v1` holds no such file
- **THEN** the compare fails, naming `stores/notes`, the file `v1/notes.txt` as added, and the stable set

#### Scenario: A stable version dropped
- **WHEN** the stable set holds `stores/notes` versions 1 and 2, and the candidate holds `stores/notes/v2` alone, as the stable set held it
- **THEN** the compare fails once, naming `stores/notes` and version 1 as removed

#### Scenario: A stable schema dropped
- **WHEN** the stable set holds `calls/host` versions 1 and 2, and the candidate holds no `calls/host`
- **THEN** the compare fails twice, once for each of versions 1 and 2 of `calls/host`, each as removed

### Requirement: The set compare passes exactly where each stable version only grew

For every stable set and every candidate set, the set compare SHALL give no difference exactly where each version of each schema of the stable set only grew in the candidate, and SHALL give exactly the events, properties and shared definitions that each grew by.

#### Scenario: Any two sets
- **WHEN** weir's property test generates a stable set of schemas whose versions hold events, shared definitions and other files, and a candidate made from it by edits that each keep, grow, change, add or remove a file, a version or a schema, and runs the set compare over them
- **THEN** the compare gives no difference exactly where each version of each schema of the stable set only grew in the candidate, and gives exactly the events, properties and definitions that the edits added to those versions

### Requirement: A publish onto stable is checked on the tip it lands on

A publish onto `stable` SHALL run the set compare against the set at the tip it forms on, and the beta check, at each try. Where either fails, it SHALL be refused, naming each difference and each version not held, and the branch SHALL not move. A publish onto `beta` SHALL run neither.

#### Scenario: A stable version changed
- **WHEN** `stable`'s head holds `stores/notes/v1`, and a set whose `stores/notes/v1/NoteWritten.schema.json` differs in its `type` is published to `stable`
- **THEN** the publish is refused, naming `stores/notes` and `v1.NoteWritten` as changed, and `stable` stands where it was

#### Scenario: A stable version grown
- **WHEN** `stable`'s head holds `stores/notes/v1`, and a set whose `stores/notes/v1` holds a `NoteArchived.schema.json` more, as a commit of `beta` holds it, is published to `stable`
- **THEN** the publish lands

#### Scenario: A version that no beta set held
- **WHEN** a set holding `stores/notes/v3`, which no commit of `beta` holds, is published to `stable`
- **THEN** the publish is refused, naming `stores/notes` and version 3, and `stable` stands where it was

#### Scenario: A stable branch that moved
- **WHEN** the copy holds `stable` at A, another machine moves the remote's `stable` to B, which holds a `stores/notes/v2`, and a set whose `stores/notes/v2` differs from B's other than by growth is published to `stable`
- **THEN** the push from A is refused, the publish fetches `stable`, compares the set with B's, and is refused, naming `stores/notes` and version 2, and `stable` stands at B

#### Scenario: A beta version changes
- **WHEN** `beta`'s head holds `stores/notes/v2`, and a set whose `stores/notes/v2` differs is published to `beta`
- **THEN** the publish lands

## ADDED Requirements

### Requirement: The set compare gives what each stable version grew by

With its differences, the set compare SHALL give each growth of each version of each schema of the stable set, as weir's stable check gives a carried version's, each naming its schema. It SHALL give them in the order of the schemas' paths, then in the order the stable check gives a schema's growths.

#### Scenario: Two schemas grown
- **WHEN** the candidate's `stores/notes/v1` gained the event `NoteArchived`, and its `calls/host/v1` gained the shared definition `peer`, since the stable set
- **THEN** the compare passes, and gives the definition `peer` of `calls/host` version 1, then the event `v1.NoteArchived` of `stores/notes`
