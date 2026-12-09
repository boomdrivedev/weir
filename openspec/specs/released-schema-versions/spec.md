# released-schema-versions Specification

## Purpose
The check that each tool's gate runs over its store's schema: it holds each version that a release of the tool carries to the folder that the first release to carry it had, and names each difference by its version, its event and its release.

## Requirements

### Requirement: A release is a tag named for its version

The check SHALL read as a release each tag of the repository named `v<major>.<minor>.<patch>`, where each of the three is a whole number written with no leading zero. It SHALL order the releases by major, then minor, then patch, as numbers. It SHALL read no other tag as a release.

#### Scenario: Releases ordered by their numbers
- **WHEN** the repository holds the tags `v0.9.0`, `v0.40.0` and `v0.10.0`
- **THEN** the check reads three releases, in the order `v0.9.0`, `v0.10.0`, `v0.40.0`

#### Scenario: Tags that are no release
- **WHEN** the repository holds the tags `v1.0.0-rc.1`, `v01.2.0`, `v1.2` and `release-1`
- **THEN** the check reads no release

### Requirement: A version's first release is the first that holds its folder

A version's first release SHALL be the first release, in the releases' order, whose tree holds the version's folder, `v<N>`, in the schema's folder, at the path the schema's folder has in the repository now. The check SHALL compare no version that no release holds.

#### Scenario: A version first carried by a later release
- **WHEN** the release `v0.1.0` holds `v1` alone, and `v0.3.0` holds `v1` and `v2`
- **THEN** the check compares `v1` with its folder at `v0.1.0`, and `v2` with its folder at `v0.3.0`

#### Scenario: A version that no release carries
- **WHEN** the schema's folder holds `v3`, no release holds `v3`, and `v3` changes
- **THEN** the check passes, and names no first release of version 3

### Requirement: Each released version keeps its first release's folder

The check SHALL compare, byte for byte, each file under each released version's folder with the file at the same path under that folder at the version's first release. It SHALL fail on each file added, removed or changed, and on a released version whose folder the schema's folder no longer holds. It SHALL pass where each released version's folder holds what it held at its first release.

#### Scenario: Alike
- **WHEN** `v1` holds, file for file and byte for byte, what it held at `v0.1.0`, its first release
- **THEN** the check passes

#### Scenario: An event changed
- **WHEN** `v1/NoteWritten.schema.json` differs from the file at `v0.1.0`, the first release that holds `v1`
- **THEN** the check fails, naming version 1, the event `v1.NoteWritten` as changed, and `v0.1.0`

#### Scenario: An event added
- **WHEN** `v1/NoteArchived.schema.json` is in the schema's folder, and `v0.1.0`, the first release that holds `v1`, holds no such file
- **THEN** the check fails, naming version 1, the event `v1.NoteArchived` as added, and `v0.1.0`

#### Scenario: An event removed
- **WHEN** `v0.1.0`, the first release that holds `v1`, holds `v1/NoteArchived.schema.json`, and the schema's folder holds no such file
- **THEN** the check fails, naming version 1, the event `v1.NoteArchived` as removed, and `v0.1.0`

#### Scenario: The shared definitions changed
- **WHEN** `v1/shared.schema.json` differs from the file at `v0.1.0`, the first release that holds `v1`
- **THEN** the check fails, naming version 1, its shared definitions as changed, and `v0.1.0`

#### Scenario: A released version removed
- **WHEN** `v0.1.0` holds `v1`, and the schema's folder holds no `v1`
- **THEN** the check fails once for version 1, naming it as removed and `v0.1.0`

### Requirement: A later release does not move a version's line

The check SHALL hold a version to its first release alone, whatever a later release holds. A version that a later release changed SHALL pass once the schema's folder holds it as its first release held it, and SHALL fail while it holds the later release's folder.

#### Scenario: A later release's change, returned
- **WHEN** `v0.1.0` holds `v1`, `v0.2.0` holds `v1` with `NoteWritten.schema.json` changed, and the schema's folder holds `v1` as `v0.1.0` held it
- **THEN** the check passes

#### Scenario: A later release's change, kept
- **WHEN** `v0.1.0` holds `v1`, `v0.2.0` holds `v1` with `NoteWritten.schema.json` changed, and the schema's folder holds `v1` as `v0.2.0` held it
- **THEN** the check fails, naming the event `v1.NoteWritten` as changed and `v0.1.0`

### Requirement: The check passes exactly where each released version is as its first release held it

For every set of releases and every schema's folder, the check SHALL give no difference exactly where each version that a release holds is, in the schema's folder, as the first release that holds it held it.

#### Scenario: Any history
- **WHEN** weir's property test generates releases, each holding some versions of some files, and a schema's folder, and runs the check over them
- **THEN** the check gives no difference exactly where each version that a release holds is in the folder as the first release that holds it held it

### Requirement: Each difference names its file in the terms of the schema

Each difference SHALL name an event's file by the event's name, `v<N>.<Name>`, the file `shared.schema.json` as its version's shared definitions, and any other file by its path in its version's folder. The check SHALL give its differences in the order of their versions' numbers, then of their files' names.

#### Scenario: Differences in order
- **WHEN** `v2/NoteWritten.schema.json` is added after `v0.3.0`, the first release that holds `v2`, and `v1/shared.schema.json` and `v1/notes.txt` change after `v0.1.0`, the first release that holds `v1`
- **THEN** the check gives three differences, in order: the shared definitions of version 1, `v1/notes.txt`, and the event `v2.NoteWritten`

### Requirement: The check gives each released version with its first release

With its differences, the check SHALL give each version that a release holds, with the tag of its first release, in the order of the versions' numbers, so that its caller can say what it held the schema's folder to.

#### Scenario: The versions compared
- **WHEN** `v0.1.0` holds `v1`, `v0.3.0` holds `v1` and `v2`, and the schema's folder holds `v1`, `v2` and `v3`
- **THEN** the check gives version 1 with `v0.1.0` and version 2 with `v0.3.0`, and no first release of version 3

### Requirement: The check reads the repository that holds the schema's folder

The check SHALL read the releases of the git repository that holds the schema's folder, at the path the folder has in that repository, whatever git's environment names as the repository, its work tree or its index. It SHALL read only that local repository, reach no network and write nothing.

#### Scenario: A schema's folder below the repository's root
- **WHEN** the schema's folder is `crates/notes/schema` in a repository whose release `v0.1.0` holds `crates/notes/schema/v1`
- **THEN** the check compares `v1` with its folder at `v0.1.0`

#### Scenario: A release commit off the main branch
- **WHEN** the tag `v0.1.0` names a commit that no branch holds
- **THEN** the check reads `v0.1.0` as a release, with the tree of that commit

#### Scenario: An annotated tag
- **WHEN** the release `v0.1.0` is an annotated tag
- **THEN** the check reads `v0.1.0` as it reads a tag that is not annotated, with the tree of the commit it names

#### Scenario: git's environment names another repository
- **WHEN** the check runs with `GIT_DIR` and `GIT_INDEX_FILE` naming another repository's
- **THEN** it reads the releases of the repository that holds the schema's folder

### Requirement: A folder in no repository is named

The check SHALL fail, naming the schema's folder and why, where the folder lies in no git repository, where `git` cannot be run, or where git cannot read a release's tree. It SHALL give no difference then.

#### Scenario: A folder in no repository
- **WHEN** the check runs over a schema's folder that lies in no git repository
- **THEN** it fails, naming the folder, and gives no difference
