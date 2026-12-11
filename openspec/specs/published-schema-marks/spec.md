# published-schema-marks Specification

## Purpose
The marks of a published schema as weir reads them: the file `marks.json` beside a schema's version folders, which marks each version beta or stable, its form, each way weir refuses it, and each version's mark that weir gives.

## Requirements

### Requirement: A published schema marks each of its versions

Where a schema's folder holds `marks.json`, weir SHALL read it as a JSON array with one entry for each version folder, in ascending order of version. Each entry SHALL be an object of exactly `version`, the version's number, and `mark`, `beta` or `stable`. weir SHALL give each version the mark that its entry names.

#### Scenario: The marks read
- **WHEN** weir reads a schema whose folder holds `v1`, `v2` and a `marks.json` of `[{"version": 1, "mark": "stable"}, {"version": 2, "mark": "beta"}]`
- **THEN** it takes the schema, and gives version 1 the mark stable and version 2 the mark beta

### Requirement: A schema with no marks gives no mark

Where a schema's folder holds no `marks.json`, weir SHALL read the schema as it reads one with marks, and give no version a mark.

#### Scenario: No marks
- **WHEN** weir reads a schema whose folder holds `v1` alone
- **THEN** it takes the schema, and gives version 1 no mark

### Requirement: Marks that break the form are refused

weir SHALL refuse a `marks.json` that is not JSON, is no array, holds an entry that is not an object of exactly `version` and `mark`, a version that is no whole number from 1, a mark other than `beta` and `stable`, two entries out of order or of one version, or an entry of a version with no folder. It SHALL refuse a version folder that no entry marks. Each refusal SHALL name `marks.json` and the place.

#### Scenario: Marks that are not JSON
- **WHEN** weir reads a schema whose folder holds `v1` and a `marks.json` of `[{"version": 1,`
- **THEN** it refuses the schema, naming `marks.json` and its root

#### Scenario: Marks that are no array
- **WHEN** weir reads a schema whose folder holds `v1` and a `marks.json` of `{"version": 1, "mark": "stable"}`
- **THEN** it refuses the schema, naming `marks.json` and its root

#### Scenario: An entry with a field beside its mark
- **WHEN** weir reads a schema whose folder holds `v1` and a `marks.json` of `[{"version": 1, "mark": "stable", "at": "2026-12-11"}]`
- **THEN** it refuses the schema, naming `marks.json` and `/0`

#### Scenario: A version that is no whole number
- **WHEN** weir reads a schema whose folder holds `v1` and a `marks.json` whose one entry's `version` is `0`, `1.5` or `"1"`
- **THEN** it refuses each, naming `marks.json` and `/0/version`

#### Scenario: A mark that is neither beta nor stable
- **WHEN** weir reads a schema whose folder holds `v1` and a `marks.json` of `[{"version": 1, "mark": "alpha"}]`
- **THEN** it refuses the schema, naming `marks.json` and `/0/mark`

#### Scenario: Marks out of order
- **WHEN** weir reads a schema whose folder holds `v1` and `v2` and a `marks.json` that marks version 2 before version 1
- **THEN** it refuses the schema, naming `marks.json` and `/1/version`

#### Scenario: One version marked twice
- **WHEN** weir reads a schema whose folder holds `v1` and a `marks.json` that marks version 1 beta and then stable
- **THEN** it refuses the schema, naming `marks.json` and `/1/version`

#### Scenario: A mark of a version with no folder
- **WHEN** weir reads a schema whose folder holds `v1` and a `marks.json` that marks versions 1 and 2
- **THEN** it refuses the schema, naming `marks.json`, `/1/version` and version 2

#### Scenario: A version that no entry marks
- **WHEN** weir reads a schema whose folder holds `v1` and `v2` and a `marks.json` that marks version 1 alone
- **THEN** it refuses the schema, naming `marks.json`, its root and version 2

### Requirement: The marks are checked with the schema whole

weir SHALL check `marks.json` with every other file of the schema, give its refusals with theirs at once, and generate nothing from a schema whose marks it refuses.

#### Scenario: A refused mark beside a refused event
- **WHEN** weir reads a store's schema whose `marks.json` marks a version with no folder, and whose one event's file names no permission
- **THEN** it refuses the schema once, naming both `marks.json` and the event's file

### Requirement: A mark changes nothing that the generator writes

What the generator writes from a schema, and what its check compares, SHALL be the same from the schema's folder with `marks.json` as without it, and the same whatever mark each version has.

#### Scenario: One schema, three sets of marks
- **WHEN** the generator writes the Rust of the test schema, and the documents that its TypeScript emitter reads, from a folder with no `marks.json`, one that marks each version beta and one that marks each version stable
- **THEN** each file is the same, byte for byte, from all three
