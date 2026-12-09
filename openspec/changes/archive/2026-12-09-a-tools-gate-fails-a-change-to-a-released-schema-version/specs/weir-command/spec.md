# Spec Delta

## ADDED Requirements

### Requirement: weir schema check --released holds each released version to its first release

`weir schema check <schema> --released` SHALL run the released check over the schema's folder once weir reads and checks the schema, and write nothing. It SHALL exit 0 where no released version differs. Otherwise it SHALL write one line on standard error for each difference, naming the version, the event and the release, and exit 1. With `--rust` or `--typescript`, it SHALL run each check named and write every line.

#### Scenario: Released versions as their first releases held them
- **WHEN** `weir schema check <schema> --released` runs over a schema whose `v1` is as `v0.1.0`, its first release, held it
- **THEN** it writes nothing and exits 0

#### Scenario: A released event changed
- **WHEN** `v1/NoteWritten.schema.json` differs from the file at `v0.1.0`, the first release that holds `v1`, and `weir schema check <schema> --released` runs
- **THEN** it writes one line on standard error naming version 1, `v1.NoteWritten` and `v0.1.0`, and exits 1

#### Scenario: Both checks fail
- **WHEN** a byte of `<r>/v1.rs` is changed, `v1/NoteWritten.schema.json` differs from the file at `v0.1.0`, and `weir schema check <schema> --rust <r> --released` runs
- **THEN** it writes one line on standard error naming `v1.rs` and one naming `v1.NoteWritten` and `v0.1.0`, and exits 1

#### Scenario: A schema refused, with --released
- **WHEN** `weir schema check <schema> --released` runs over a schema whose one event names no permission
- **THEN** it writes one line on standard error naming the event's file and `/x-permission`, and exits 1

### Requirement: A schema's folder in no repository is named

Where the released check cannot read the repository that holds the schema's folder, `weir schema check --released` SHALL write one line on standard error naming the folder and why, and exit 2.

#### Scenario: A schema in no repository
- **WHEN** `weir schema check <schema> --released` runs over a schema whose folder lies in no git repository
- **THEN** it writes one line on standard error naming the folder, and exits 2

## MODIFIED Requirements

### Requirement: The schema commands' usage

`weir schema gen` with no schema, with neither `--rust` nor `--typescript`, or with an option that it does not take, `--released` among them, SHALL print the usage on standard error and exit 2. `weir schema check` with no schema, with none of `--rust`, `--typescript` and `--released`, or with an option that it does not take, SHALL print the usage on standard error and exit 2. A schema's folder that cannot be read SHALL be named on standard error, and the command SHALL exit 2.

#### Scenario: No output named
- **WHEN** `weir schema gen <schema>` runs with neither `--rust` nor `--typescript`
- **THEN** it prints the usage on standard error and exits 2

#### Scenario: No check named
- **WHEN** `weir schema check <schema>` runs with none of `--rust`, `--typescript` and `--released`
- **THEN** it prints the usage on standard error and exits 2

#### Scenario: The released check asked of gen
- **WHEN** `weir schema gen <schema> --rust <r> --released` runs
- **THEN** it prints the usage on standard error, `<r>` is not made, and the command exits 2

#### Scenario: A schema's folder that is not there
- **WHEN** `weir schema check missing --rust <r>` runs where no folder `missing` is
- **THEN** it writes one line on standard error naming `missing`, and exits 2
