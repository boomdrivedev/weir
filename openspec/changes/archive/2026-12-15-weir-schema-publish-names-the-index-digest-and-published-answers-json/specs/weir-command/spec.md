# Spec Delta

## MODIFIED Requirements

### Requirement: weir schema publish commits a folder's set onto a branch

`weir schema publish --repository <repository> --branch <branch> --version <version> --index <digest> --asked-by <who> <folder>` SHALL read the set in `<folder>`, fetch `<branch>`, and `beta` too where `<branch>` is `stable`, into a temporary copy in one call to the remote, and publish the set onto `<branch>` as `<version>` from the index `<digest>`. It SHALL write one line on standard output naming the commit and the version, or that the branch already holds the set, and exit 0.

#### Scenario: A set published to beta
- **WHEN** `weir schema publish --repository file://<remote> --branch beta --version v1.9.0 --index sha256:ab12 --asked-by "a test" <folder>` runs
- **THEN** the remote's `beta` holds a new commit whose tree holds exactly `<folder>`'s files and whose message's first line is `publish the schema set of v1.9.0 from the index sha256:ab12`, the line on standard output names that commit and `v1.9.0`, and the command exits 0

#### Scenario: The same set published again
- **WHEN** the same command runs a second time
- **THEN** the remote's `beta` stands where the first run left it, the line on standard output says that `beta` already holds `v1.9.0`, and the command exits 0

#### Scenario: The digest under its old option
- **WHEN** `weir schema publish` runs with `--digest sha256:ab12` in place of `--index sha256:ab12`
- **THEN** it prints the usage on standard error, calls no remote, and exits 2

### Requirement: weir schema published names the version a branch's head holds

Without `--json`, `weir schema published --repository <repository> --branch <branch>` SHALL fetch `<branch>` into a temporary copy in one call to the remote, write on standard output the version that its head's commit names, on one line, and exit 0. Where the remote holds no such branch, it SHALL write nothing and exit 0. Where the head's commit is no publish's, it SHALL name the commit on standard error and exit 1.

#### Scenario: The version a branch holds
- **WHEN** the remote's `beta` head is the commit that published a set as `v1.9.0`, and `weir schema published --repository file://<remote> --branch beta` runs
- **THEN** it writes `v1.9.0` and a line break on standard output, and exits 0

#### Scenario: A branch the remote lacks
- **WHEN** the remote holds no `stable`, and `weir schema published --repository file://<remote> --branch stable` runs
- **THEN** it writes nothing on standard output, and exits 0

#### Scenario: A head that no publish made
- **WHEN** the remote's `beta` head is a commit whose message's first line is `add the license`
- **THEN** it writes one line on standard error naming that commit, and exits 1

## ADDED Requirements

### Requirement: weir schema published --json answers with the head's index digest and its time

With `--json`, `weir schema published` SHALL fetch `<branch>` as it does without, and write on standard output one JSON object on one line, holding `version`, `index`, `commit` and `at`: the version and the index digest that the head's commit names, the commit, and the commit's time in RFC 3339 in UTC. It SHALL exit 0. Where the remote holds no such branch, each of the four SHALL be null.

#### Scenario: The answer of a branch
- **WHEN** the remote's `beta` head is the commit C that published a set as `v1.9.0` from the index `sha256:ab12`, made at `2026-12-15T10:00:00Z`, and `weir schema published --repository file://<remote> --branch beta --json` runs
- **THEN** it writes one line on standard output, a JSON object whose `version` is `v1.9.0`, `index` is `sha256:ab12`, `commit` is C and `at` is `2026-12-15T10:00:00Z`, writes nothing on standard error, and exits 0

#### Scenario: The answer for a branch the remote lacks
- **WHEN** the remote holds no `stable`, and `weir schema published --repository file://<remote> --branch stable --json` runs
- **THEN** it writes one line on standard output, a JSON object whose `version`, `index`, `commit` and `at` are each null, and exits 0

### Requirement: weir schema published --json writes no answer for a head that no publish made

With `--json`, where the head's commit is no publish's, `weir schema published` SHALL write nothing on standard output, name the commit on standard error, and exit 1.

#### Scenario: The answer for a head that no publish made
- **WHEN** the remote's `beta` head is a commit whose message's first line is `add the license`, and `weir schema published --repository file://<remote> --branch beta --json` runs
- **THEN** it writes nothing on standard output, one line on standard error naming that commit, and exits 1
