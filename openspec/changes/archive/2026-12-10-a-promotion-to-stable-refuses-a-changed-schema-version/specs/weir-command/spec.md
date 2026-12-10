# Spec Delta

## ADDED Requirements

### Requirement: weir schema check --stable holds each carried version to the stable release before

`weir schema check <schema> --stable <revision>` SHALL run the stable check over the schema's folder and the stable release at `<revision>` once weir reads and checks the schema, and write nothing. It SHALL exit 0 where no carried version differs. Otherwise it SHALL write one line on standard error for each difference, naming the version, the event and `<revision>`, and exit 1. With `--rust` or `--typescript`, it SHALL run each check named and write every line.

#### Scenario: Carried versions as the stable release held them
- **WHEN** `weir schema check <schema> --stable v0.1.0` runs over a schema whose `v1` is as `v0.1.0` held it
- **THEN** it writes nothing and exits 0

#### Scenario: A carried event changed
- **WHEN** `v1/NoteWritten.schema.json` differs from the file at `v0.1.0`, and `weir schema check <schema> --stable v0.1.0` runs
- **THEN** it writes one line on standard error naming `v1.NoteWritten` and `v0.1.0`, and exits 1

#### Scenario: Both checks fail
- **WHEN** a byte of `<r>/v1.rs` is changed, `v1/NoteWritten.schema.json` differs from the file at `v0.1.0`, and `weir schema check <schema> --rust <r> --stable v0.1.0` runs
- **THEN** it writes one line on standard error naming `v1.rs` and one naming `v1.NoteWritten` and `v0.1.0`, and exits 1

#### Scenario: A schema refused, with --stable
- **WHEN** `weir schema check <schema> --stable v0.1.0` runs over a schema whose one event names no permission
- **THEN** it writes one line on standard error naming the event's file and `/x-permission`, and exits 1

### Requirement: A repository or a revision the stable check cannot read is named

Where the stable check cannot read the repository that holds the schema's folder, or the revision that `--stable` names, `weir schema check --stable` SHALL write one line on standard error naming the folder, the revision and why, and exit 2.

#### Scenario: A schema in no repository
- **WHEN** `weir schema check <schema> --stable v0.1.0` runs over a schema whose folder lies in no git repository
- **THEN** it writes one line on standard error naming the folder, and exits 2

#### Scenario: A revision the repository does not hold
- **WHEN** `weir schema check <schema> --stable v9.9.9` runs, and the repository that holds the schema's folder holds no `v9.9.9`
- **THEN** it writes one line on standard error naming the folder and `v9.9.9`, and exits 2

## MODIFIED Requirements

### Requirement: The schema commands' usage

`weir schema gen` with no schema, with neither `--rust` nor `--typescript`, or with an option it does not take, `--stable` among them, SHALL print the usage on standard error and exit 2. `weir schema check` with no schema, with none of `--rust`, `--typescript` and `--stable`, with `--stable` and no revision, or with an option it does not take, SHALL print the usage on standard error and exit 2. A schema's folder that cannot be read SHALL be named on standard error, and the command SHALL exit 2.

#### Scenario: No output named
- **WHEN** `weir schema gen <schema>` runs with neither `--rust` nor `--typescript`
- **THEN** it prints the usage on standard error and exits 2

#### Scenario: No check named
- **WHEN** `weir schema check <schema>` runs with none of `--rust`, `--typescript` and `--stable`
- **THEN** it prints the usage on standard error and exits 2

#### Scenario: The stable check asked of gen
- **WHEN** `weir schema gen <schema> --rust <r> --stable v0.1.0` runs
- **THEN** it prints the usage on standard error, `<r>` is not made, and the command exits 2

#### Scenario: The stable check with no revision
- **WHEN** `weir schema check <schema> --stable` runs with nothing after `--stable`
- **THEN** it prints the usage on standard error and exits 2

#### Scenario: A schema's folder that is not there
- **WHEN** `weir schema check missing --rust <r>` runs where no folder `missing` is
- **THEN** it writes one line on standard error naming `missing`, and exits 2
