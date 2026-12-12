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

### Requirement: weir names its revision and its build, never a version

`weir --version` and `weir -V` SHALL print one line, `weir revision <revision>, built by <compiler> for <target>`, exit 0, and name no version. `<revision>` SHALL be the commit that `WEIR_REVISION` names where the build is given a value that is not empty, else the commit that the HEAD of the build's git checkout names, else `unknown`. `<compiler>` SHALL be what the build's `rustc -V` prints, and `<target>` the build's target.

#### Scenario: The version line
- **WHEN** `weir --version` runs
- **THEN** it prints `weir revision <revision>, built by rustc <release> for <target>` and a newline, exits 0, and the line holds no `0.0.0`

#### Scenario: The short flag
- **WHEN** `weir -V` runs
- **THEN** it prints the line that `weir --version` prints

#### Scenario: A build in a checkout
- **WHEN** weir is built in a git checkout and given no `WEIR_REVISION`
- **THEN** `<revision>` is the full commit that the checkout's HEAD names

#### Scenario: A revision given
- **WHEN** weir is built in a git checkout with `WEIR_REVISION` naming another commit
- **THEN** `<revision>` is the commit that `WEIR_REVISION` names

#### Scenario: An empty revision given
- **WHEN** weir is built in a git checkout with `WEIR_REVISION` set and empty
- **THEN** `<revision>` is the full commit that the checkout's HEAD names

#### Scenario: No checkout
- **WHEN** weir is built in a folder that no git checkout holds and given no `WEIR_REVISION`
- **THEN** `<revision>` is `unknown`

#### Scenario: A commit on the branch builds the line again
- **WHEN** the checkout's HEAD names a branch
- **THEN** the build runs again when HEAD's file or the branch's file changes, each of which a commit, a checkout or a reset writes

#### Scenario: A detached HEAD
- **WHEN** the checkout's HEAD names a commit and no branch
- **THEN** the build runs again when HEAD's file changes
