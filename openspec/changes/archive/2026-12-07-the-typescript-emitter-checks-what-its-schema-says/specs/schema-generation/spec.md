# Spec Delta

## ADDED Requirements

### Requirement: The TypeScript checks each date-time

Each text whose `format` is `date-time` SHALL carry a check in the TypeScript that reads it as each end's check of an event reads it with its formats checked: RFC 3339's form, a day that its month holds, and a second of 60 only at 23:59 in UTC.

#### Scenario: The date-times read alike
- **WHEN** weir's tests put each text of the test schema's table of date-times in `written_at` of an example of `v1.NoteWritten`, and hold it to the event's JSON Schema with its formats checked and to its Effect Schema
- **THEN** both take each text that the table takes, and both refuse each text that it refuses

### Requirement: The emitter refuses what its TypeScript cannot check alike

The TypeScript emitter SHALL refuse a version that gives a `format` other than `date-time`, naming the field and the format, and a version with an integer whose `maximum` is missing or past 9007199254740991, naming the field. It names a field by its event's, its body's or its shared definition's name and its JSON Pointer, and writes no file.

#### Scenario: A format the emitter does not check
- **WHEN** the emitter writes the test schema with `{"type": "string", "format": "email"}` at `/properties/author/properties/email` of `v1.NoteWritten`
- **THEN** it fails, naming `v1.NoteWritten`, `/properties/author/properties/email` and `email`

#### Scenario: An integer with no maximum, in the emitter
- **WHEN** the emitter writes the test schema with `{"type": "integer", "minimum": 0}` at `/properties/words` of `v1.NoteWritten`, or with a shared definition `count` of `{"type": "integer"}`
- **THEN** it fails, naming `v1.NoteWritten` and `/properties/words`, or the shared definition `count`

#### Scenario: An integer past what JavaScript holds, in the emitter
- **WHEN** the emitter writes the test schema with `{"type": ["integer", "null"], "maximum": 9007199254740992}` at `/properties/words` of `v1.NoteWritten`
- **THEN** it fails, naming `v1.NoteWritten` and `/properties/words`

## MODIFIED Requirements

### Requirement: The Effect Schema reads what the JSON Schema reads

Each event's Effect Schema SHALL decode each instance that the event's JSON Schema accepts with its formats checked, and refuse each instance that it refuses, for the shapes and the limits that a store's schema may use.

#### Scenario: The test schema's instances
- **WHEN** weir's tests hold each example instance of the test schema, and each instance it holds as refused, a text that is no date-time and an integer past 9007199254740991 among them, to its event's JSON Schema with its formats checked, and decode each with its event's Effect Schema
- **THEN** each example passes both, and each refused instance is refused by both
