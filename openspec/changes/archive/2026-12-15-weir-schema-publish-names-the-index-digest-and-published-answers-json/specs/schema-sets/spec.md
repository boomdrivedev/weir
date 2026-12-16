# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A branch's head names its version and digest`
- TO: `### Requirement: A branch's head names its version, its index digest and its time`

## MODIFIED Requirements

### Requirement: A publish is one commit whose tree is the set

A publish SHALL commit a set onto the `beta` or the `stable` branch of a remote as one write of the shared-branch protocol: one commit whose one parent is the tip it was formed on, none where the branch has no tip, and whose tree holds exactly the set's files. Its message's first line SHALL be `publish the schema set of <version> from the index <digest>`, the version and the digest of the version's index each as given, and it SHALL name who asked.

#### Scenario: A set replaces the set before
- **WHEN** `beta`'s head holds `stores/notes/v1` and `stores/old/v1`, and a set holding `stores/notes/v1` and `stores/notes/v2` is published to `beta` as `v1.9.0` from the index `sha256:ab12`
- **THEN** `beta`'s new head's parent is the old head, its tree holds exactly the set's files, with no `stores/old`, and its message's first line is `publish the schema set of v1.9.0 from the index sha256:ab12`

#### Scenario: The first set of a branch
- **WHEN** the remote holds no `beta` branch, and a set is published to `beta`
- **THEN** the remote's `beta` is one commit with no parent, whose tree holds exactly the set's files

### Requirement: A set the branch already holds is written nothing

A publish SHALL write nothing, and leave the branch where it stands, where the tip it forms on is a commit that names the same version and the same index digest, and whose tree holds exactly the set's files.

#### Scenario: The same set again
- **WHEN** `beta`'s head is the commit that published a set as `v1.9.0` from the index `sha256:ab12`, and the same set is published to `beta` as `v1.9.0` from the index `sha256:ab12`
- **THEN** no commit is made, and the publish says that `beta` already holds it

#### Scenario: The same files as another version
- **WHEN** `beta`'s head published a set as `v1.8.3`, and a set of the same files is published to `beta` as `v1.9.0`
- **THEN** a commit lands on `beta` with the same tree, naming `v1.9.0`

### Requirement: A set or an ask that cannot be published is refused

A publish SHALL be refused, naming why and before it reads the branch, where the set holds no version, a file of the set is not UTF-8 text, the version or the index digest is empty, holds a space or a line break, or begins with `-`, or who asked is empty or more than one line.

#### Scenario: A set that holds no version
- **WHEN** a set holding `LICENSE` alone is published to `beta`
- **THEN** the publish is refused, saying that the set holds no version, and the remote is not called

#### Scenario: A version that holds a space
- **WHEN** a set is published as `v1.9.0 rc`
- **THEN** the publish is refused, naming the version, and the remote is not called

#### Scenario: An index digest that begins with a dash
- **WHEN** a set is published from the index `-sha256:ab12`
- **THEN** the publish is refused, naming the index digest, and the remote is not called

### Requirement: A branch's head names its version, its index digest and its time

weir SHALL read, from the commit at a branch's tip in the copy and with no call to the remote, the version and the index digest that its message's first line names, the commit, and the commit's time. A branch the copy does not hold SHALL name none. A tip whose message's first line is no publish's SHALL fail the read, naming the commit.

#### Scenario: After a publish
- **WHEN** `beta`'s head is the commit C that published a set as `v1.9.0` from the index `sha256:ab12`, made at `2026-12-15T10:00:00Z`
- **THEN** the read gives `v1.9.0`, `sha256:ab12`, C and `2026-12-15T10:00:00Z`

#### Scenario: No branch
- **WHEN** the copy holds no `stable` branch
- **THEN** the read gives no version

#### Scenario: A commit that no publish made
- **WHEN** `beta`'s head is a commit whose message's first line is `add the license`
- **THEN** the read fails, naming the commit

#### Scenario: A commit that names an archive
- **WHEN** `beta`'s head is a commit whose message's first line is `publish the schema set of v1.9.0 from the archive sha256:ab12`
- **THEN** the read fails, naming the commit
