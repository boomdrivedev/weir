# Spec Delta

## ADDED Requirements

### Requirement: weir schema gen writes a store's code

`weir schema gen <schema> --rust <dir> --typescript <dir>` SHALL write what the generator writes from the store's schema at `<schema>`: the Rust into the folder that `--rust` names, and the TypeScript into the folder that `--typescript` names, making each folder where it is missing. Either option MAY be left out, and the command SHALL write only what its options name. It SHALL exit 0 once it has written.

#### Scenario: Both sides written
- **WHEN** `weir schema gen <schema> --rust <r> --typescript <t>` runs over the test schema
- **THEN** `<r>` and `<t>` hold, byte for byte, the Rust and the TypeScript that weir's test expects, and the command exits 0

#### Scenario: The Rust alone
- **WHEN** `weir schema gen <schema> --rust <r>` runs, with no `node` on its `PATH`
- **THEN** `<r>` holds the expected Rust, no TypeScript is written, and the command exits 0

### Requirement: weir schema check runs the generator's check

`weir schema check <schema> --rust <dir> --typescript <dir>` SHALL run the generator's check against each folder that its options name, and write nothing. It SHALL exit 0 where each folder holds what the generator would write. Otherwise it SHALL write one line on standard error for each file that differs, is missing or names no version, and exit 1.

#### Scenario: A committed folder that matches
- **WHEN** `weir schema check <schema> --rust <r> --typescript <t>` runs over folders that `weir schema gen` wrote from the same schema
- **THEN** it writes nothing and exits 0

#### Scenario: A committed file that differs
- **WHEN** a byte of `<t>/v1.ts` is changed, and `weir schema check <schema> --typescript <t>` runs
- **THEN** it writes one line on standard error naming `v1.ts`, and exits 1

### Requirement: A schema refused is written nowhere

Where weir refuses the schema, `weir schema gen` and `weir schema check` SHALL write one line on standard error for each refusal, naming its file and its place, write no file, and exit 1.

#### Scenario: A schema with no permission
- **WHEN** `weir schema gen <schema> --rust <r>` runs over a schema whose one event names no permission
- **THEN** it writes one line on standard error naming the event's file and `/x-permission`, `<r>` is not made, and the command exits 1

### Requirement: The TypeScript needs Node and says so

The TypeScript SHALL be written by a run of the `node` that the command finds on its `PATH`. Where it finds none, or where that run fails, `weir schema gen` and `weir schema check` with `--typescript` SHALL write one line on standard error naming `node` and why, write no file, and exit 1. The Rust SHALL need nothing outside weir.

#### Scenario: No Node
- **WHEN** `weir schema gen <schema> --typescript <t>` runs with no `node` on its `PATH`
- **THEN** it writes one line on standard error naming `node`, `<t>` is not made, and the command exits 1

### Requirement: The schema commands' usage

`weir schema gen` and `weir schema check` with no schema, with neither `--rust` nor `--typescript`, or with an option that they do not take, SHALL print the usage on standard error and exit 2. A schema's folder that cannot be read SHALL be named on standard error, and the command SHALL exit 2.

#### Scenario: No output named
- **WHEN** `weir schema gen <schema>` runs with neither `--rust` nor `--typescript`
- **THEN** it prints the usage on standard error and exits 2

#### Scenario: A schema's folder that is not there
- **WHEN** `weir schema check missing --rust <r>` runs where no folder `missing` is
- **THEN** it writes one line on standard error naming `missing`, and exits 2
