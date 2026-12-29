# weir-command Specification

## Purpose
The `weir` command line: the caller that runs the built-in adapters and the import, holding no rule of its own (section 9; core.1).

## Requirements

### Requirement: The adapters run as a host runs any adapter

`weir capture folder <dir>` and `weir capture meeting <file>` SHALL take the arguments a host appends, `--raw-dir <dir>` and optionally `--cursor <c>`, print the adapter's lines to standard output, one JSON object a line, and exit 0 after the completion (C.1; core.34). The configuration file `CAPTURE_CONFIG` names SHALL not be needed.

#### Scenario: The folder drop through the command
- **WHEN** `weir capture folder <dir> --raw-dir <raw>` runs over a folder of two files
- **THEN** standard output holds two lines `read_line` reads as offers and a last line it reads as a completion listing two, and the command exits 0

#### Scenario: A host's take of the command's lines
- **WHEN** the lines of `weir capture folder` over a folder are taken by `take` with that raw place, the folder holding a file dropped twice under two names across two runs
- **THEN** the host writes one capture, its raw material the file's bytes (S14)

### Requirement: A run that cannot begin says why and prints no completion

A run that cannot begin, a missing `--raw-dir`, a folder or file that is not there, a folder whose name the key rule refuses, SHALL print no completion, say why in one line on standard error and exit non-zero, so a host records it incomplete (9; C.1).

#### Scenario: No raw place
- **WHEN** `weir capture meeting call.txt` runs with no `--raw-dir`
- **THEN** it prints nothing to standard output, one line to standard error naming `--raw-dir`, and exits non-zero

#### Scenario: A cursor handed back
- **WHEN** `weir capture folder <dir> --raw-dir <raw> --cursor c1` runs
- **THEN** it prints the same lines as with no cursor, and no cursor line

### Requirement: The import prints one import line per capture

`weir import signals <dir>` SHALL print one import line per capture `read_signals_folder` gives, in its order, and write no file (63; C.6). `--moves <file>` SHALL hand the reader that `moves.rec`, the drive branch's for a blueprints corpus, in place of the root's (C.6). A root, or a moves file named, it cannot read SHALL print nothing to standard output and exit non-zero, saying why.

#### Scenario: A body imported
- **WHEN** `weir import signals <root>` runs over a root with three whole captures
- **THEN** standard output holds three lines `read_import_line` reads, and the command exits 0

#### Scenario: A corpus imported with the drive branch's moves
- **WHEN** `weir import signals <blueprints root> --moves <branch tree>/moves.rec` runs, the branch's file moving one of the corpus's signals
- **THEN** the corpus's line carries that move, and the command exits 0

#### Scenario: A moves file that is not there
- **WHEN** `weir import signals <root> --moves <missing>` runs
- **THEN** it prints nothing to standard output, says why on standard error, and exits non-zero

#### Scenario: Run twice
- **WHEN** `weir import signals <root>` runs twice over one root
- **THEN** both runs print the same bytes (S8)

### Requirement: What the import could not carry is named on standard error

The import SHALL name on standard error, one line each, every capture it could not read whole and every move it did not carry, with why. It SHALL exit 0 when every capture was read whole, and non-zero after printing the rest when any was not; a move not carried SHALL not change the exit status (15).

#### Scenario: One capture not read
- **WHEN** one of four captures has a signal of no nature
- **THEN** three lines are printed, standard error names the fourth's folder, file and `kind`, and the command exits non-zero

#### Scenario: A move not carried
- **WHEN** a root's `moves.rec` moves a signal of no capture in it
- **THEN** standard error names that signal, and the command exits 0

### Requirement: The command names no tool

The command's own code SHALL name no tool of the family: what `weir import signals` says of crew's folders, its help among it, SHALL come from the reader of crew's folders (core.2). An unknown command or a missing argument SHALL print the usage on standard error and exit 2.

#### Scenario: An unknown command
- **WHEN** `weir capture nothing` runs
- **THEN** it prints the usage on standard error and exits 2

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

### Requirement: The schema commands take a schema of calls

`weir schema gen` and `weir schema check` SHALL take `--calls`, and with it read `<schema>` as a schema of calls and write or check what the generator writes from one, by the same options and exits as for a store's schema. Without `--calls`, they SHALL read `<schema>` as a store's schema.

#### Scenario: A schema of calls written
- **WHEN** `weir schema gen <schema> --calls --rust <r> --typescript <t>` runs over the test schema of calls
- **THEN** `<r>` and `<t>` hold, byte for byte, the Rust and the TypeScript of calls that weir's test expects, and the command exits 0

#### Scenario: A schema of calls checked
- **WHEN** `weir schema check <schema> --calls --rust <r>` runs over the folder that `weir schema gen` wrote from the same schema of calls
- **THEN** it writes nothing and exits 0

#### Scenario: A schema of calls read as a store's
- **WHEN** `weir schema gen <schema> --rust <r>` runs over the test schema of calls, with no `--calls`
- **THEN** it writes one line on standard error for each body's file, naming it and `/x-permission`, `<r>` is not made, and the command exits 1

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

### Requirement: A repository or a revision the stable check cannot read is named

Where the stable check cannot read the repository that holds the schema's folder, or the revision that `--stable` names, `weir schema check --stable` SHALL write one line on standard error naming the folder, the revision and why, and exit 2.

#### Scenario: A schema in no repository
- **WHEN** `weir schema check <schema> --stable v0.1.0` runs over a schema whose folder lies in no git repository
- **THEN** it writes one line on standard error naming the folder, and exits 2

#### Scenario: A revision the repository does not hold
- **WHEN** `weir schema check <schema> --stable v9.9.9` runs, and the repository that holds the schema's folder holds no `v9.9.9`
- **THEN** it writes one line on standard error naming the folder and `v9.9.9`, and exits 2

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

### Requirement: A refused publish names why and exits 1

Where a publish is refused or its write fails, `weir schema publish` SHALL write one line on standard error for each difference from the stable set, for each version that no beta set held, or naming why the set, the ask or the write was refused, and exit 1, the branch unmoved by it.

#### Scenario: A stable version changed
- **WHEN** the remote's `stable` holds `stores/notes/v1`, `<folder>` holds a `stores/notes/v1/NoteWritten.schema.json` whose `type` changed, and `weir schema publish` runs with `--branch stable`
- **THEN** it writes one line on standard error naming `stores/notes` and `v1.NoteWritten`, the remote's `stable` stands where it was, and the command exits 1

#### Scenario: A version that no beta set held
- **WHEN** `<folder>` holds `stores/notes/v3`, which no commit of the remote's `beta` holds, and `weir schema publish` runs with `--branch stable`
- **THEN** it writes one line on standard error naming `stores/notes` and version 3, the remote's `stable` stands where it was, and the command exits 1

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

### Requirement: The schema set commands' usage

`weir schema compare`, `weir schema publish` and `weir schema published` SHALL print the usage on standard error and exit 2 where an option they need or the folder is missing, an option they do not take is given, or the branch is neither `beta` nor `stable`, but with `--starts-over`, which takes any branch. A folder that cannot be read, and a fetch that fails, SHALL be named on standard error, and the command SHALL exit 2.

#### Scenario: Options missing or not taken
- **WHEN** `weir schema compare <candidate>` runs with no `--stable`, `weir schema published --repository boomdrivedev/schemas` runs with no `--branch`, and `weir schema published --repository boomdrivedev/schemas --branch main` runs
- **THEN** each prints the usage on standard error, calls no remote, and exits 2

#### Scenario: A remote that cannot be fetched
- **WHEN** `weir schema published --repository file://<missing> --branch beta` runs, where no repository is at `<missing>`
- **THEN** it writes one line on standard error naming the fetch and `file://<missing>`, and exits 2

### Requirement: weir schema publish --starts-over starts one store over

`weir schema publish --repository <repository> --branch <branch> --starts-over <store> --asked-by <who> <folder>` SHALL start `stores/<store>` over on the repository's `<branch>`, whichever it is, with its versions in `<folder>`. It SHALL say on standard output what goes, changes and comes, file by file, before it writes, then name the commit, and exit 0. It SHALL name each refusal on standard error and exit 1.

#### Scenario: A store started over
- **WHEN** the remote's `main` holds `stores/timber` versions 1 and 2 with a `marks.json`, `<folder>` holds another `stores/timber/v1` alone, and the command runs with `--branch main --starts-over timber`
- **THEN** `main` holds one new commit that drops version 2, changes version 1, marks it beta and adds a line to `started-over.md`, and no other file of the set changes

#### Scenario: A store that is not named would change
- **WHEN** `<folder>` also holds a `stores/notes/v1/NoteWritten.schema.json` that differs from the published one
- **THEN** it names that file on standard error, `main` stands where it was, and the command exits 1

#### Scenario: A branch whose set holds no marks
- **WHEN** the remote's `beta` holds `stores/timber` versions 1 and 2 and no `marks.json`, and the command runs with `--branch beta --starts-over timber`
- **THEN** `beta` holds one new commit that drops version 2, changes version 1 and adds a line to `started-over.md`, the set holds no `marks.json`, and no other branch moves

### Requirement: weir schema compare --starts-over is the dry run

`weir schema compare --stable <set> --starts-over <store> <folder>` SHALL write what `weir schema publish --starts-over` says of the same set, store and folder before it writes, with the same refusals and exits, and write nothing to either. Its `<set>` SHALL be a folder where one stands there, and else `<repository>@<branch>`, the head of that branch, whichever it is.

#### Scenario: The dry run and the write
- **WHEN** the dry run against `<repository>@<branch>` and then the publish onto `<branch>` run on one day over the same folder
- **THEN** the dry run leaves `<branch>` where it was, and the publish writes the same lines, then the line that names its commit

### Requirement: A repository's file passes a store over for one pin

`weir schema compare --stable <set> --starts-over-file <file> --pin <revision> <folder>` SHALL run the set compare, but SHALL NOT compare a store that `<file>` says starts over from the pin `<revision>`, where `<folder>` holds a version of it, and SHALL say so. A store whose entry names another pin SHALL be held as any other, and a line SHALL say that the entry can go.

#### Scenario: The pin the store starts over from
- **WHEN** `<file>` names `timber` and the pin P, `<folder>`'s `stores/timber` changed other than by growth, and the command runs with `--pin P`
- **THEN** it writes that `stores/timber` starts over, holds every other schema to growth, and exits 0

#### Scenario: The pin has moved
- **WHEN** the same command runs with `--pin Q`
- **THEN** it names each change of `stores/timber` on standard error, and exits 1

#### Scenario: The store went
- **WHEN** `<folder>` holds no version of `stores/timber`, and the command runs with `--pin P`
- **THEN** it names each version that went on standard error, and exits 1

### Requirement: The file of stores that start over has one form

The file that `--starts-over-file` names SHALL be TOML of `[[starts-over]]` tables alone, each of exactly `store`, a store's name, and `pin`, a commit's whole id. A file of another form, and a `--pin` that is no commit's whole id, SHALL be named on standard error, and the command SHALL exit 2.

#### Scenario: A pin that is a branch's name
- **WHEN** an entry of the file holds `pin = "main"`
- **THEN** the command names the file and `main` on standard error, and exits 2

### Requirement: Each run leaves no copy behind

Each run of `weir schema compare`, `weir schema publish` and `weir schema published` that reads a branch SHALL make its copy in a new folder under the system's temporary folder, and SHALL remove that folder before it ends, however it ends.

#### Scenario: A publish leaves its temporary folder as it found it
- **WHEN** `weir schema publish` runs with `TMPDIR` naming an empty folder, once landing a set and once refused
- **THEN** the folder is empty after each run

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

### Requirement: The command copies a host's attachments into weir's folder

`weir attachments copy --from <folder>` SHALL copy the attachments of `<folder>`, an absolute path, into weir's folder, formed from the command's own `XDG_CONFIG_HOME` and `HOME`. It SHALL print one line for each file, naming the file and whether it was copied, stands already or was not copied and why, and no byte of a key. It SHALL exit 0 where each file was copied or stands, 1 where any was not or the copy could not begin, and 2 for a usage error.

#### Scenario: A host's attachments copied by the command
- **WHEN** the command copies a folder that holds the files of `acct-1` and `acct-2`, with a store that holds the key of each
- **THEN** it prints a line for each, naming the file in weir's folder as copied, and exits 0

#### Scenario: One file not copied
- **WHEN** the store holds the key of `acct-2` alone
- **THEN** the command prints that `acct-1`'s file was not copied and why, copies the other, and exits 1

#### Scenario: A usage error
- **WHEN** the command runs with no `--from`, and with `--from accounts`
- **THEN** it prints its usage on standard error, copies nothing and exits 2

### Requirement: The built-in adapters run the same whatever trigger they are handed

`weir capture folder` and `weir capture meeting` SHALL read no `CAPTURE_TRIGGER`: a run that is handed one SHALL print the lines, and exit with the code, of a run that is not.

#### Scenario: The folder drop handed the number of a trigger
- **WHEN** `weir capture folder <dir> --raw-dir <raw>` runs over one folder with `CAPTURE_TRIGGER` as `4190`, and again without it
- **THEN** both print the same lines and exit 0

### Requirement: weir names its installed version, its tree and its build

`weir --version` and `weir -V` SHALL print one line, `weir <version>, tree <id>, built by <compiler> for <target>`, and exit 0. `<version>` SHALL be the one that `weir.version` gives in the folder of the executable, read as weir runs and through every link; where none is given the line SHALL be `weir tree <id>, built by <compiler> for <target>`. `<id>` SHALL be the build's tree id, or `unknown`, as the spec `git-tree` gives it from `WEIR_TREE`. The binary itself SHALL hold no version.

#### Scenario: The version line
- **WHEN** `weir --version` runs with no `weir.version` beside it
- **THEN** it prints `weir tree <id>, built by rustc <release> for <target>` and a newline, exits 0, and the line holds no `0.0.0`

#### Scenario: An installed weir
- **WHEN** the file `weir.version` beside the executable holds `0.31.0-bolt.reads-its-store.2` and a newline, and weir is run through a link in another folder
- **THEN** the line begins `weir 0.31.0-bolt.reads-its-store.2, tree <id>, built by `

#### Scenario: A file that gives no version
- **WHEN** `weir.version` is empty, holds `v0.31.0`, holds a version with build metadata, or holds two lines
- **THEN** the line begins `weir tree <id>, built by `

#### Scenario: The short flag
- **WHEN** `weir -V` runs
- **THEN** it prints the line that `weir --version` prints

### Requirement: The weir program alone holds its build's id

The package `weir` SHALL hold the program alone: it takes its tree id and its build from its build script, and hands them as values to the library that holds the command line. No other package of the workspace SHALL depend on `weir-git-tree`, so a commit compiles no library again. A test of the library SHALL give it an id of the test's own.

#### Scenario: Who takes the crate
- **WHEN** the manifest of each crate of the workspace is read
- **THEN** `crates/weir` alone names `weir-git-tree`, as a build dependency

#### Scenario: The library given an id
- **WHEN** the library's version line is asked for with the tree id `4b825dc642cb6eb9a060e54bf8d69288fbee4904` and the build `rustc 0.0.0 for a-test`
- **THEN** it gives `weir tree 4b825dc642cb6eb9a060e54bf8d69288fbee4904, built by rustc 0.0.0 for a-test`
