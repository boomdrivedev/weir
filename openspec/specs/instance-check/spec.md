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

### Requirement: The check refuses a property that the file lacks

The check SHALL refuse a value where an object of it holds a property that the file's object of that place does not name and gives no schema for, as a failure at the object of the keyword `additionalProperties`. The refusal SHALL not hold the property's name or its value.

#### Scenario: A property that the file lacks, checked
- **WHEN** the check holds to `v1.NoteWritten` a value that its file takes but for a property `colour` that the file lacks
- **THEN** it refuses the value, with one failure at the value itself of the keyword `additionalProperties`

### Requirement: A read leaves out each property that the file lacks

The read SHALL take the files, a name and a value as the check does. It SHALL leave out of the value each property that the file's closed object of that place does not name, at any depth: in an object, in the items of a list, in the values of a map, through a reference to a shared definition, and in the object of a union whose fixed text the value holds. It SHALL keep each key of a map, and SHALL change nothing else of the value.

#### Scenario: A property of the event
- **WHEN** the read reads `v1.NoteWritten` with a value that its file takes and a property `colour` that the file lacks
- **THEN** it gives the value without `colour`

#### Scenario: A property inside a list, a map, a shared definition and a union
- **WHEN** the read reads a value that its file takes, with a property that the file lacks in an object of a list, in an object that a map holds, in an object that a shared definition describes and in an object of a union
- **THEN** it gives the value without the four properties, and with each key of the map

#### Scenario: Any properties that the file lacks
- **WHEN** any properties that the file lacks are put into any of the closed objects of a value that the file takes
- **THEN** the read gives the value as it was before they were put in

### Requirement: A read holds the rest to the file

The read SHALL give what remains of the value only where the check takes it, and SHALL otherwise refuse the value with the check's refusal of what remains. It SHALL refuse a name of no file, and a file that does not build, as the check does.

#### Scenario: The rest refused
- **WHEN** the read reads `v1.NoteWritten` with a property `colour` that the file lacks and a `title` longer than the file's `maxLength`
- **THEN** it refuses the value, with one failure at `/title` of the keyword `maxLength`

#### Scenario: A union's object that the file does not name
- **WHEN** the read reads a value whose union holds an object with a tag that the file does not name
- **THEN** it refuses the value as the check refuses it, at the union's place

#### Scenario: A read of a name of no file
- **WHEN** the read reads a value as `v9.NoteWritten`, and the files hold no version 9
- **THEN** it refuses the value, saying that the schema holds no `v9.NoteWritten`

### Requirement: No refusal repeats a key that holds a secret

Where a failure's place in the value has a key that holds a secret or a path of the computer, the check, the read and the writer's check SHALL give the place of the object that has the key.

#### Scenario: A value beside a key that is a secret
- **WHEN** a map `labels` of the value has a token as a key, with a value of the wrong kind
- **THEN** each of the three refuses the value with one failure at `/labels`, and the refusal does not hold the token

### Requirement: A writer's check names each property that the file lacks

The writer's check SHALL take the files, a name and a value as the check does. Where a closed object of the value, at any depth that the read walks, holds a property that the file does not name, it SHALL refuse the value with the JSON Pointer of each such property, in order. Where a property's name itself holds a secret or a path of the computer, it SHALL give the object's place instead. Otherwise it SHALL answer as the check does.

#### Scenario: Properties at two depths
- **WHEN** the writer's check holds a value with a property `colour` that the file lacks, and one `size` that the file lacks inside the second object of a list `links`
- **THEN** it refuses the value with the places `/colour` and `/links/1/size`

#### Scenario: A name that is a secret
- **WHEN** the value holds a property that the file lacks, whose name is a token
- **THEN** the refusal gives the place of the object that holds it, and neither its text nor its debug form holds the token

#### Scenario: Any properties put in
- **WHEN** a property test puts properties that the file lacks into any closed objects of a value that the file takes
- **THEN** the writer's check names each of their places and no other, and the read gives the value without them

#### Scenario: A value past a limit
- **WHEN** the writer's check holds a value with no such property, whose `title` is longer than the file's `maxLength`
- **THEN** it refuses the value as the check does, with one failure at `/title` of the keyword `maxLength`

### Requirement: A built checker is a value that its caller holds

weir SHALL give the checker of a name `v<N>.<Name>`, built from the files of a schema's versions, as a value that holds any number of values to that name's file and builds nothing more. It SHALL refuse to build one for a name of no file, and for a file that does not build, as the check refuses them. weir-instance SHALL keep no checker that it gave.

#### Scenario: One checker, many values
- **WHEN** a caller builds the checker of `v1.NoteWritten`, lets the texts of the files go, and holds to it a value that the file takes, one that it refuses and the first again
- **THEN** it passes the first, refuses the second and passes the third

#### Scenario: A checker of no file
- **WHEN** a caller asks for the checker of `v9.NoteWritten`, and the files hold no version 9
- **THEN** it is refused, saying that the schema holds no `v9.NoteWritten`

#### Scenario: A checker of a file that is not JSON
- **WHEN** a caller asks for the checker of `v1.NoteWritten`, and that file's text is not JSON
- **THEN** it is refused, naming `v1.NoteWritten` and saying that its schema does not build

### Requirement: A built checker answers as the calls for one value do

A checker SHALL check a value, read a value and hold a writer's value. For the same files, name and value, each of the three SHALL give the answer of the check, the read and the writer's check, and a refusal with the same words.

#### Scenario: The same words both ways
- **WHEN** weir's test holds to `v1.NoteWritten` a value past a limit, one with a property that the file lacks, one with both and one with a token as a key, each by a built checker and by the calls for one value, in each of the three ways
- **THEN** each pair of answers is equal, and so is the text of each pair of refusals

#### Scenario: Any value
- **WHEN** a property test changes any places of a value that the file takes, and holds it both ways, in each of the three ways
- **THEN** each pair of answers is equal
