# Spec Delta

## MODIFIED Requirements

### Requirement: Each event is a LiveStore event in Rust

Each event SHALL be a public struct named `<Name>` in its version's module, which derives LiveStore's `Event` under the event's name and serializes with serde. Its fields SHALL be the event's properties, each under its name in the schema. It SHALL ignore a field that the schema does not name, in the event and in each object beneath it.

#### Scenario: An event's definition
- **WHEN** weir's test builds the generated Rust of the event `v1.NoteWritten` with LiveStore's Rust client
- **THEN** it builds, and the struct `v1::NoteWritten` defines the event `v1.NoteWritten`

#### Scenario: An unknown field
- **WHEN** LiveStore's definition of `v1.NoteWritten` decodes an example of it that also holds a property its schema does not name, in the event, in its `author` and in its `body`
- **THEN** it reads the event, which writes itself as the example

### Requirement: An event is read only once it passes its check

`Event` SHALL read an event from a name and its arguments as JSON. It SHALL leave out each property of the arguments that the event's version lacks, at any depth, and hold the rest to the event's file. It SHALL refuse a name of no event, and arguments whose rest the event's check refuses, as the check refuses it, before it reads them into the event's type.

#### Scenario: An example read
- **WHEN** weir's test reads `v1.NoteWritten` with an example of its file
- **THEN** it gives the variant `NoteWritten`, whose arguments are the example

#### Scenario: A property that the version lacks
- **WHEN** weir's test reads each event of the test schema with each instance that the check refuses for a property that the event's version lacks, and for nothing else
- **THEN** it gives the event, whose arguments are the instance without that property

#### Scenario: A refused instance not read
- **WHEN** weir's test reads each event of the test schema with each instance that the test schema holds as refused for more than a property that its version lacks
- **THEN** it refuses the instance, with each failure that the check gives

#### Scenario: A name of no event
- **WHEN** weir's test reads `v1.NoteDeleted`
- **THEN** it refuses the name, saying that the schema holds no `v1.NoteDeleted`

### Requirement: An event's written form is its name and its arguments

`Event` SHALL write itself as a JSON object of exactly `name` and `args`, and SHALL read that form through its read, so a form whose arguments the read refuses is not read. It SHALL refuse a form that holds another field beside the two.

#### Scenario: Written and read back
- **WHEN** weir's test writes the `Event` of an example of `v1.NoteArchived` and reads the form back
- **THEN** it gives an equal `Event`

#### Scenario: A written form of refused arguments
- **WHEN** weir's test reads the form whose `name` is `v1.NoteArchived` and whose `args` the event's read refuses
- **THEN** it refuses the form

#### Scenario: A written form with a third field
- **WHEN** weir's test reads the form of an example of `v1.NoteArchived` with a field `by` beside `name` and `args`
- **THEN** it refuses the form
