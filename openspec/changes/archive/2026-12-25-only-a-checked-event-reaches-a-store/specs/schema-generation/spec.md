# Spec Delta

## ADDED Requirements

### Requirement: A writer makes an event only from fields that its version has

`Event` SHALL give a writer a way to make an event from a name and its arguments as JSON that leaves nothing out. It SHALL refuse arguments that hold a property that the event's version lacks, at any depth, naming the event and the place of each such property, and SHALL then refuse what the event's check refuses. Its refusal SHALL hold no value. The read that leaves such a property out SHALL stay as it is.

#### Scenario: A misspelt field
- **WHEN** weir's test makes `v1.NoteWritten` from an example of its file with a property `titel` beside the others
- **THEN** it refuses the arguments, naming `v1.NoteWritten` and the field `/titel`

#### Scenario: An example made
- **WHEN** weir's test makes each event of the test schema from an example of its file
- **THEN** it gives the event, whose arguments are the example

#### Scenario: The read beside it
- **WHEN** weir's test reads the arguments with the property `titel` that the writer's way refused
- **THEN** the read gives the event without the property
