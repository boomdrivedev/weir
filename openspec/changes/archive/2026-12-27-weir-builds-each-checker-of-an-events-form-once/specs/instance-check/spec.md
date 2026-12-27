# Spec Delta

## ADDED Requirements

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
