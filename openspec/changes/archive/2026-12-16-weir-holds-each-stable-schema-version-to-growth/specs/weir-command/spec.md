# Spec Delta

## MODIFIED Requirements

### Requirement: weir schema check --stable holds each carried version to the stable release before

`weir schema check <schema> --stable <revision>` SHALL run the stable check over the schema's folder and the stable release at `<revision>` once weir reads and checks the schema, and write nothing. It SHALL exit 0 where each carried version is the same or only grew. Otherwise it SHALL write one line on standard error for each difference, naming the version, the event and `<revision>`, and exit 1. With `--rust` or `--typescript`, it SHALL run each check named and write every line.

#### Scenario: Carried versions as the stable release held them
- **WHEN** `weir schema check <schema> --stable v0.1.0` runs over a schema whose `v1` is as `v0.1.0` held it
- **THEN** it writes nothing and exits 0

#### Scenario: A carried event grown
- **WHEN** `v1/NoteWritten.schema.json` holds what it held at `v0.1.0` and a property more, which its `required` does not name, and `weir schema check <schema> --stable v0.1.0` runs
- **THEN** it writes nothing and exits 0

#### Scenario: A carried event changed
- **WHEN** `v1/NoteWritten.schema.json` differs from the file at `v0.1.0` in its `title`, and `weir schema check <schema> --stable v0.1.0` runs
- **THEN** it writes one line on standard error naming `v1.NoteWritten` and `v0.1.0`, and exits 1

#### Scenario: Both checks fail
- **WHEN** a byte of `<r>/v1.rs` is changed, `v1/NoteWritten.schema.json` differs from the file at `v0.1.0` in its `title`, and `weir schema check <schema> --rust <r> --stable v0.1.0` runs
- **THEN** it writes one line on standard error naming `v1.rs` and one naming `v1.NoteWritten` and `v0.1.0`, and exits 1

#### Scenario: A schema refused, with --stable
- **WHEN** `weir schema check <schema> --stable v0.1.0` runs over a schema whose one event names no permission
- **THEN** it writes one line on standard error naming the event's file and `/x-permission`, and exits 1

### Requirement: weir schema compare holds a folder's set to a stable set

`weir schema compare --stable <set> <folder>` SHALL run the set compare of the set in `<folder>` against the stable set that `<set>` names, and write nothing to either. Where each stable version is the same or only grew, it SHALL write on standard output one line naming the stable set and how many versions it compared, then one line for each growth, naming its schema, its version and what it grew by, and exit 0. Otherwise it SHALL write one line on standard error for each difference and exit 1.

#### Scenario: Each stable version kept
- **WHEN** `weir schema compare --stable <stable> <candidate>` runs over two folders, and `<candidate>` holds each version of `<stable>` as `<stable>` holds it, and a new version
- **THEN** it writes one line on standard output naming `<stable>` and the number of versions of `<stable>`, and exits 0

#### Scenario: A stable version grown
- **WHEN** `<candidate>` holds each version of `<stable>` as `<stable>` holds it, and a `stores/notes/v1/NoteArchived.schema.json` that `<stable>` does not hold, and `weir schema compare --stable <stable> <candidate>` runs
- **THEN** it writes on standard output the line naming `<stable>` and the number of its versions, then one line naming `stores/notes`, version 1 and the event `v1.NoteArchived`, writes nothing on standard error, and exits 0

#### Scenario: A stable event changed
- **WHEN** `<candidate>`'s `stores/notes/v1/NoteWritten.schema.json` differs from `<stable>`'s in its `type`, and `weir schema compare --stable <stable> <candidate>` runs
- **THEN** it writes one line on standard error naming `stores/notes`, `v1.NoteWritten` and `<stable>`, writes nothing on standard output, and exits 1

### Requirement: A refused publish names why and exits 1

Where a publish is refused or its write fails, `weir schema publish` SHALL write one line on standard error for each difference from the stable set, for each version that no beta set held, or naming why the set, the ask or the write was refused, and exit 1, the branch unmoved by it.

#### Scenario: A stable version changed
- **WHEN** the remote's `stable` holds `stores/notes/v1`, `<folder>` holds a `stores/notes/v1/NoteWritten.schema.json` whose `type` changed, and `weir schema publish` runs with `--branch stable`
- **THEN** it writes one line on standard error naming `stores/notes` and `v1.NoteWritten`, the remote's `stable` stands where it was, and the command exits 1

#### Scenario: A version that no beta set held
- **WHEN** `<folder>` holds `stores/notes/v3`, which no commit of the remote's `beta` holds, and `weir schema publish` runs with `--branch stable`
- **THEN** it writes one line on standard error naming `stores/notes` and version 3, the remote's `stable` stands where it was, and the command exits 1
