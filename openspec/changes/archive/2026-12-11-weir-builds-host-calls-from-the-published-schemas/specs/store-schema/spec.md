# Spec Delta

## MODIFIED Requirements

### Requirement: A store's schema is a folder of version folders

A store's schema SHALL be one folder whose entries are each a folder named `v<N>`, where `<N>` is a whole number from 1, written with no leading zero. Each such folder holds one version. The folder MAY hold one more entry, the file `marks.json`, which marks each version of a published schema. weir SHALL refuse any other entry of the schema's folder, naming it, and SHALL refuse a schema's folder that holds no version.

#### Scenario: Two versions
- **WHEN** weir reads a schema whose folder holds `v1` and `v2`, each a valid version
- **THEN** it reads two versions, 1 and 2, in that order

#### Scenario: Two versions and their marks
- **WHEN** weir reads a schema whose folder holds `v1` and `v2`, each a valid version, and a `marks.json` that marks each
- **THEN** it reads two versions, 1 and 2, in that order

#### Scenario: An entry that is no version
- **WHEN** weir reads a schema whose folder holds `v1` and a file `notes.txt`
- **THEN** it refuses the schema, naming `notes.txt`

#### Scenario: Marks in a folder
- **WHEN** weir reads a schema whose folder holds `v1` and a folder `marks.json`
- **THEN** it refuses the schema, naming `marks.json`

#### Scenario: A version with a leading zero
- **WHEN** weir reads a schema whose folder holds `v01`
- **THEN** it refuses the schema, naming `v01`

#### Scenario: No version
- **WHEN** weir reads a schema whose folder is empty
- **THEN** it refuses the schema, saying that it holds no version

#### Scenario: Marks and no version
- **WHEN** weir reads a schema whose folder holds a `marks.json` of `[]` alone
- **THEN** it refuses the schema, saying that it holds no version
