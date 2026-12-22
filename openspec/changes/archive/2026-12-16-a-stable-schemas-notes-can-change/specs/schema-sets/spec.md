# Spec Delta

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

#### Scenario: A stable event's notes changed
- **WHEN** the candidate's `stores/notes/v1/NoteWritten.schema.json` holds what the stable set's held but for its `description` and the `examples` of its property `text`
- **THEN** the compare passes, and gives no growth

### Requirement: The set compare passes exactly where each stable version only grew

For every stable set and every candidate set, the set compare SHALL give no difference exactly where each version of each schema of the stable set only grew in the candidate, and SHALL give exactly the events, properties and shared definitions that each grew by.

#### Scenario: Any two sets
- **WHEN** weir's property test generates a stable set of schemas whose versions hold events, shared definitions and other files, each event, definition and property with notes or none, and a candidate made from it by edits that each keep, grow, change, add or remove a file, a version or a schema, or change a note, and runs the set compare over them
- **THEN** the compare gives no difference exactly where each version of each schema of the stable set only grew in the candidate, and gives exactly the events, properties and definitions that the edits added to those versions
