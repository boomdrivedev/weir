# Spec Delta

## ADDED Requirements

### Requirement: weir schema compare holds a folder's set to a stable set

`weir schema compare --stable <set> <folder>` SHALL run the set compare of the set in `<folder>` against the stable set that `<set>` names, and write nothing to either. Where no stable version differs, it SHALL write one line on standard output naming the stable set and how many versions it compared, and exit 0. Otherwise it SHALL write one line on standard error for each difference and exit 1.

#### Scenario: Each stable version kept
- **WHEN** `weir schema compare --stable <stable> <candidate>` runs over two folders, and `<candidate>` holds each version of `<stable>` as `<stable>` holds it, and a new version
- **THEN** it writes one line on standard output naming `<stable>` and the number of versions of `<stable>`, and exits 0

#### Scenario: A stable event changed
- **WHEN** `<candidate>`'s `stores/notes/v1/NoteWritten.schema.json` differs from `<stable>`'s, and `weir schema compare --stable <stable> <candidate>` runs
- **THEN** it writes one line on standard error naming `stores/notes`, `v1.NoteWritten` and `<stable>`, and exits 1

### Requirement: The stable set is a folder or a branch's head

A `<set>` that ends with `@beta` or `@stable` SHALL name that branch of the repository written before the `@`. weir SHALL fetch that branch into a temporary copy in one call to the remote, and compare with the set at its head, naming the stable set by the repository, the branch and the head's commit. Any other `<set>` SHALL name a folder that holds a published set.

#### Scenario: The head of a remote's stable branch
- **WHEN** a bare repository at `file://<remote>` holds `stable` at A, and `weir schema compare --stable file://<remote>@stable <candidate>` runs over a candidate that keeps each version of A's set
- **THEN** the line on standard output names `stable` and A, and the command exits 0

#### Scenario: A remote with no stable branch
- **WHEN** the bare repository at `file://<remote>` holds no `stable` branch, and `weir schema compare --stable file://<remote>@stable <candidate>` runs
- **THEN** the line on standard output says that it compared no version, and the command exits 0

### Requirement: A repository is GitHub's or a git address

A repository written `<owner>/<name>`, each part of letters, digits, `.`, `_` and `-` and neither `.` nor `..`, SHALL be GitHub's, at `https://github.com/<owner>/<name>.git`. A repository that holds `://` SHALL be that git address as written. weir SHALL refuse any other repository, and an address that holds a password, naming it without the password, and exit 2.

#### Scenario: GitHub's repository
- **WHEN** a schema command is given the repository `boomdrivedev/schemas`
- **THEN** it reaches `https://github.com/boomdrivedev/schemas.git`

#### Scenario: Repositories refused
- **WHEN** a schema command is given each of the repositories `schemas`, `a/b/c`, `../schemas` and `https://user:secret@example.invalid/schemas.git`
- **THEN** it refuses each with one line on standard error naming it, never `secret`, calls no remote, and exits 2

### Requirement: weir schema publish commits a folder's set onto a branch

`weir schema publish --repository <repository> --branch <branch> --version <version> --digest <digest> --asked-by <who> <folder>` SHALL read the set in `<folder>`, fetch `<branch>`, and `beta` too where `<branch>` is `stable`, into a temporary copy in one call to the remote, and publish the set onto `<branch>`. It SHALL write one line on standard output naming the commit and the version, or that the branch already holds the set, and exit 0.

#### Scenario: A set published to beta
- **WHEN** `weir schema publish --repository file://<remote> --branch beta --version v1.9.0 --digest sha256:ab12 --asked-by "a test" <folder>` runs
- **THEN** the remote's `beta` holds a new commit whose tree holds exactly `<folder>`'s files, the line on standard output names that commit and `v1.9.0`, and the command exits 0

#### Scenario: The same set published again
- **WHEN** the same command runs a second time
- **THEN** the remote's `beta` stands where the first run left it, the line on standard output says that `beta` already holds `v1.9.0`, and the command exits 0

### Requirement: A refused publish names why and exits 1

Where a publish is refused or its write fails, `weir schema publish` SHALL write one line on standard error for each difference from the stable set, for each version that no beta set held, or naming why the set, the ask or the write was refused, and exit 1, the branch unmoved by it.

#### Scenario: A stable version changed
- **WHEN** the remote's `stable` holds `stores/notes/v1`, `<folder>` holds a changed `stores/notes/v1/NoteWritten.schema.json`, and `weir schema publish` runs with `--branch stable`
- **THEN** it writes one line on standard error naming `stores/notes` and `v1.NoteWritten`, the remote's `stable` stands where it was, and the command exits 1

#### Scenario: A version that no beta set held
- **WHEN** `<folder>` holds `stores/notes/v3`, which no commit of the remote's `beta` holds, and `weir schema publish` runs with `--branch stable`
- **THEN** it writes one line on standard error naming `stores/notes` and version 3, the remote's `stable` stands where it was, and the command exits 1

### Requirement: weir schema published names the version a branch's head holds

`weir schema published --repository <repository> --branch <branch>` SHALL fetch `<branch>` into a temporary copy in one call to the remote, write on standard output the version that its head's commit names, on one line, and exit 0. Where the remote holds no such branch, it SHALL write nothing and exit 0. Where the head's commit is no publish's, it SHALL name the commit on standard error and exit 1.

#### Scenario: The version a branch holds
- **WHEN** the remote's `beta` head is the commit that published a set as `v1.9.0`, and `weir schema published --repository file://<remote> --branch beta` runs
- **THEN** it writes `v1.9.0` and a line break on standard output, and exits 0

#### Scenario: A branch the remote lacks
- **WHEN** the remote holds no `stable`, and `weir schema published --repository file://<remote> --branch stable` runs
- **THEN** it writes nothing on standard output, and exits 0

#### Scenario: A head that no publish made
- **WHEN** the remote's `beta` head is a commit whose message's first line is `add the license`
- **THEN** it writes one line on standard error naming that commit, and exits 1

### Requirement: The schema set commands' usage

`weir schema compare`, `weir schema publish` and `weir schema published` SHALL print the usage on standard error and exit 2 where an option they need or the folder is missing, an option they do not take is given, or the branch is neither `beta` nor `stable`. A folder that cannot be read, and a fetch that fails, SHALL be named on standard error, and the command SHALL exit 2.

#### Scenario: Options missing or not taken
- **WHEN** `weir schema compare <candidate>` runs with no `--stable`, `weir schema published --repository boomdrivedev/schemas` runs with no `--branch`, and `weir schema published --repository boomdrivedev/schemas --branch main` runs
- **THEN** each prints the usage on standard error, calls no remote, and exits 2

#### Scenario: A remote that cannot be fetched
- **WHEN** `weir schema published --repository file://<missing> --branch beta` runs, where no repository is at `<missing>`
- **THEN** it writes one line on standard error naming the fetch and `file://<missing>`, and exits 2

### Requirement: Each run leaves no copy behind

Each run of `weir schema compare`, `weir schema publish` and `weir schema published` that reads a branch SHALL make its copy in a new folder under the system's temporary folder, and SHALL remove that folder before it ends, however it ends.

#### Scenario: A publish leaves its temporary folder as it found it
- **WHEN** `weir schema publish` runs with `TMPDIR` naming an empty folder, once landing a set and once refused
- **THEN** the folder is empty after each run
