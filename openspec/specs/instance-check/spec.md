# instance-check Specification

## Purpose
The one checker of a value against its version: an event against the file of its version in a store's schema, or a body against its schema of calls, which the Rust that weir's generator writes calls at each end that reads or commits it.

## Requirements

### Requirement: A value is held to its version's file

The check SHALL take the files of a schema's versions, a name `v<N>.<Name>` and a JSON value. It SHALL pass the value where the JSON Schema of draft 2020-12 in the file of that name takes it, and refuse it where that JSON Schema refuses it, each limit of the file among what it holds.

#### Scenario: A value the file takes
- **WHEN** the check holds to `v1.NoteWritten` a value that its file takes
- **THEN** it passes

#### Scenario: A text past its length
- **WHEN** the check holds to `v1.NoteWritten` a value whose `title` is longer than the file's `maxLength`
- **THEN** it refuses the value, with one failure at `/title` of the keyword `maxLength`

### Requirement: A name of no file is refused

The check SHALL refuse a name that names no event or body of the files it takes, giving the name.

#### Scenario: A version the schema does not hold
- **WHEN** the check holds a value to `v9.NoteWritten`, and the files hold no version 9
- **THEN** it refuses the value, saying that the schema holds no `v9.NoteWritten`

### Requirement: A version's shared definitions are its own

The check SHALL resolve each reference of a file to `shared.schema.json` with the shared definitions of the file's own version, and SHALL fetch nothing, from a network or from a disk.

#### Scenario: A value past a shared definition's pattern
- **WHEN** `v1.NoteWritten`'s `id` refers to `shared.schema.json#/$defs/note_id`, and the check holds to it a value whose `id` fails `note_id`'s pattern
- **THEN** it refuses the value, with one failure at `/id` of the keyword `pattern`

#### Scenario: Two versions with one definition's name
- **WHEN** versions 1 and 2 each define `note_id` with another pattern, and the check holds to `v2.NoteWritten` an `id` that only version 1's pattern takes
- **THEN** it refuses the value, with one failure at `/id` of the keyword `pattern`

### Requirement: Each format is checked

The check SHALL hold each `format` that a file gives as draft 2020-12 defines it, and a `date-time` as a date-time of RFC 3339.

#### Scenario: A date that is no date
- **WHEN** `v1.NoteWritten`'s `written_at` gives `"format": "date-time"`, and the check holds to it a value whose `written_at` is `soon`
- **THEN** it refuses the value, with one failure at `/written_at` of the keyword `format`

### Requirement: A refusal names each place and its keyword alone

A refusal of a value SHALL give each failure as the JSON Pointer of its place in the value and the keyword that failed, ordered by place, each once. Its text and its debug form SHALL hold no part of the value's text, since a value may hold a token.

#### Scenario: Two failures
- **WHEN** the check holds to `v1.NoteWritten` a value whose `title` is too long and whose `written_at` is no date-time
- **THEN** it refuses the value with two failures, `/title` with `maxLength` and then `/written_at` with `format`

#### Scenario: The value's text kept out
- **WHEN** the check refuses a value whose too long `title` holds the words `bds1.secret`
- **THEN** neither the refusal's text nor its debug form holds `secret`

### Requirement: A file that does not build is a refusal, not a panic

Where a file of the version that a name names is not JSON, or does not build as JSON Schema, the check SHALL refuse the value, naming the name and saying that its schema does not build, and SHALL not panic.

#### Scenario: A file that is not JSON
- **WHEN** the check holds a value to `v1.NoteWritten`, and that file's text is not JSON
- **THEN** it refuses the value, naming `v1.NoteWritten` and saying that its schema does not build

### Requirement: A check is a function of its files, its name and its value

The check SHALL read nothing but the files, the name and the value that it is given, keep nothing between calls, and give the same answer for the same inputs.

#### Scenario: One value checked twice
- **WHEN** the check holds one refused value to `v1.NoteWritten` twice
- **THEN** it gives the same refusal both times
