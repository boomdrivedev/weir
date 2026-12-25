# Spec Delta

## ADDED Requirements

### Requirement: No refusal repeats a key that holds a secret

Where a failure's place in the value has a key that holds a secret or a path of the computer, the check, the read and the writer's check SHALL give the place of the object that has the key.

#### Scenario: A value beside a key that is a secret
- **WHEN** a map `labels` of the value has a token as a key, with a value of the wrong kind
- **THEN** each of the three refuses the value with one failure at `/labels`, and the refusal does not hold the token

### Requirement: A writer's check names each property that the file lacks

The writer's check SHALL take the files, a name and a value as the check does. Where a closed object of the value, at any depth that the read walks, holds a property that the file does not name, it SHALL refuse the value with the JSON Pointer of each such property, in order. Where a property's name itself holds a secret or a path of the computer, it SHALL give the object's place instead. Otherwise it SHALL answer as the check does.

#### Scenario: Properties at two depths
- **WHEN** the writer's check holds a value with a property `colour` that the file lacks, and one `size` that the file lacks inside the second object of a list `lines`
- **THEN** it refuses the value with the places `/colour` and `/lines/1/size`

#### Scenario: A name that is a secret
- **WHEN** the value holds a property that the file lacks, whose name is a token
- **THEN** the refusal gives the place of the object that holds it, and neither its text nor its debug form holds the token

#### Scenario: Any properties put in
- **WHEN** a property test puts properties that the file lacks into any closed objects of a value that the file takes
- **THEN** the writer's check names each of their places and no other, and the read gives the value without them

#### Scenario: A value past a limit
- **WHEN** the writer's check holds a value with no such property, whose `title` is longer than the file's `maxLength`
- **THEN** it refuses the value as the check does, with one failure at `/title` of the keyword `maxLength`
