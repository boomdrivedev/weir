# Spec Delta

## ADDED Requirements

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
