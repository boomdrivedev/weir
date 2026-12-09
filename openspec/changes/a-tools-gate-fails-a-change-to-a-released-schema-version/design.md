# Design

## Context

See proposal.md for why. A store's schema is one folder of version
folders, `v<N>`, each holding one file for each event and, where the
version shares definitions, `shared.schema.json`
(`each-stores-schema-is-closed-json-schema-one-folder-per-version@88a1a1859a0b`,
openspec/specs/store-schema). `weir-schema` reads such a folder into a
`Tree`, each file's bytes by its path in the folder, and checks it whole.
Its `check` compares what the generator would write with each committed
output folder. Tools call `weir-schema` from their gate's schema task
in-process, so that task needs no `weir` binary, no Node and no network.
`weir schema check` runs the same `check` for the cloud's gate.

A release's tag names a release commit off main
(`a-release-tags-a-release-commit-off-main@c2c371868638`). Every
release tag of the family is `v<major>.<minor>.<patch>`. A name sort
puts `v0.9.0` after `v0.40.0`, so the releases must be ordered by
their numbers. One tool's `v0.40.0` already carries a changed version
1. The claim
`a-released-schema-version-never-changes@c90fddc48e59` names its first
release as the line, so that the fix which returns version 1 passes.

## Goals / Non-Goals

**Goals:**

- One function in `weir-schema` that a tool's gate task calls beside
  `check`. It holds each released version of the tool's store's schema
  to its first release's folder, and names each difference.
- The same check through `weir schema check --released`.
- Logic proved as units over trees in memory, and git's reads proved
  as a seam over repositories in temporary folders
  (`logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`).

**Non-Goals:**

- Each tool's gate task, and each tool's return of a changed version.
  Each tool runs the check when its weir pin moves, in its own
  repository's change. A tool whose released version already changed
  fails there until it returns the version.
- The cloud's own rule for its pins
  (`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it@37ee35a78192`).
  The cloud reads its pins, not a tool's tags, and this check does not
  run in the cloud's gate.
- The form of a version. The released check compares folders and
  judges no keyword. A released version may come before a later rule
  of the form, and it still keeps its folder. The form stays with
  `check_schema`.

## Decisions

D1 to D6 are one decision in Boom,
`weir-schema-holds-each-released-version-to-its-first-release-tag-through-git@ae5e16e28997`,
proposed. Each doc comment of the check names it.

### D1. The check lives in weir-schema, beside check

`weir-schema` gives `released(schema_dir: &Path) -> Result<Released,
Failure>`. `Released` holds `versions`, each version that a release
holds with the tag of its first release, and `changes`, each
difference. Tools already call `weir-schema` in their gate's schema
task, so a tool adds one call to that task and no new pin or project
(`each-stores-events-have-one-schema-and-one-generator@6d8c3ff23647`).

- Not taken: a new crate. It would add a pin, a project and a
  dependency on `Tree` for one function.
- Not taken: in the `weir` binary alone. Tools' gate tasks call the
  library so that they need no `weir` binary.
- Not taken: inside `check`, by a field of `Outputs`. The cloud's gate
  runs `check` over its pinned copies, whose repository's tags are the
  cloud's, and one tool's unit test calls `check`, which would then
  run git.

### D2. A release is a tag named v<major>.<minor>.<patch>

A crate-private parse reads a tag as a release only where it is `v`
and three whole numbers joined by dots, each with no leading zero (`0`
itself is one). It gives the three numbers, and the releases are
ordered by them. Any other tag is not a release: a pre-release
(`v1.0.0-rc.1`), `v01.2.0`, `v1.2` and a tag with no `v`. Spec: "A
release is a tag named for its version".

- Not taken: semver's full grammar with pre-releases and build
  metadata. No release of the family carries either, and a
  pre-release is not a release that hosts run.

### D3. A pure function holds the folder to the releases

`hold(now: &Tree, releases: &[Release]) -> Released`, where `Release`
is a tag and the schema's folder at that tag as a `Tree`, with the
releases in their order. For each `v<N>` at the root of any release's
tree, the first release is the first in order whose tree holds a file
under `v<N>/`. Each version is compared at its first release alone,
so a later release's folder changes nothing. Then, byte for byte:

- a file under `v<N>/` now and not at the first release: added;
- a file at the first release and not now: removed;
- a file in both whose bytes differ: changed;
- no `v<N>` in the schema's folder now: one change for the version
  whole, removed. Its files are not named one by one.

A root entry that is no `v<N>`, as store-schema names a version, is
not compared. `check_schema` refuses it already. The changes come in
the order of their versions' numbers, then of their files' names.
`hold` starts no process and reads no disk, so each rule of it is a
unit test, and the rule over every input is one property test
(`a-rule-over-every-input-is-one-property-test@e907c4f925b9`).

- Not taken: comparing each file as a JSON value. The cloud speaks a
  version at the tree its pin names, and each `v<N>.rs` holds the text
  of its version's files (openspec/specs/schema-generation, "Each
  version's module holds its files"). A file reformatted is a changed
  file.
- Not taken: holding a version to the newest release that carries it.
  A later release that changed a version would then become the line,
  and the fix that returns the version would fail.

### D4. Each change names its file in the schema's terms

A `Change` holds the version's number, the first release's tag, the
file (none for the version whole) and how it changed. Its `Display` is
one line:

- `v1.NoteWritten: changed in version 1 since v0.1.0, the first release that carries it`
- `v1.NoteArchived: added to version 1 since v0.1.0, the first release that carries it`
- `the shared definitions of version 1: changed since v0.1.0, the first release that carries it`
- `v1/notes.txt: removed from version 1 since v0.1.0, the first release that carries it`
- `version 1: removed, though v0.1.0 carries it`

An event's file `<Name>.schema.json` is named `v<N>.<Name>`, as
store-schema names an event. The builder may choose other words,
where each line names the version, the file in these terms and the
tag.

### D5. git is read through the repository that holds the folder

A new module of `weir-schema` reads the releases. It touches the disk
and runs git, as `read_schema` touches the disk and `typescript` runs
`node`:

1. `git rev-parse --show-toplevel --show-prefix`, run in the schema's
   folder, gives the repository's root and the folder's path in it.
2. `git for-each-ref --format=%(refname:strip=2) refs/tags` lists the
   tags. D2's parse keeps the releases.
3. For each release, `git ls-tree -r -z <tag> -- <prefix>` lists each
   file under the folder at that tag with its object id. ls-tree
   peels an annotated tag to its commit's tree. A tag whose commit no
   branch holds reads like any other tag.
4. Each distinct object id is read once, by `git cat-file`, into the
   release's `Tree`, keyed by its path below the folder.

Each git command runs at the repository's root, in one language, with
the variables that point git at another repository, work tree, index
or object store removed from its environment, as `weir-branch`'s git
does (`GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`,
`GIT_OBJECT_DIRECTORY`, `GIT_ALTERNATE_OBJECT_DIRECTORIES`,
`GIT_COMMON_DIR`, `GIT_QUARANTINE_PATH`). So a task run from a hook
reads the folder's own repository. `weir-schema` keeps its own copy of
the seven names, since `weir-branch`'s module is private to it, and
taking `weir-branch` would bring `weir-bounded` and its runtime into
every tool's gate task. No command reaches a remote, so
`no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit@a058456263de`
does not apply. Each git run ends before `released` returns
(`no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1`).

Where the folder lies in no repository, git cannot be run, or a read
of a release fails, `released` gives `Failure::Repository`, a new
variant that names the folder and git's words. `Failure::Read` stays
for a folder that cannot be read from the disk.

This departs from
`each-process-a-tool-starts-goes-through-weir-residents-child-call@2bce19daa836`.
The check runs in a gate task's process, which has no resident, no
runtime and no state folder for a child's record. Each run of git is
a local read that ends before the call returns. `weir-schema` runs
`node` in the same way, through std's `Command`, and taking
`weir-resident` would bring its runtime into every tool's gate task.

### D6. weir schema check --released

`weir schema check` takes `--released`. It reads and checks the schema
as now, through `check` with the outputs that its options name, which
may be none. A schema refused is refused as now, and the released
check does not run. Then the command runs `released` and writes each
difference of both checks, one on each line on standard error, as
`weir schema check: <line>`. It exits 0 where there is none and 1
otherwise. `Failure::Repository` is one line and exits 2, as a folder
that cannot be read does. The check needs `--rust`, `--typescript` or
`--released`. `weir schema gen` takes no `--released` and prints the
usage for it. `--calls` changes only the form that `check` reads, since
the released check reads no form. The command writes nothing on
standard output, as `weir schema check` does now.

### D7. Tests

- Units over trees in memory under `crates/weir-schema/src/tests/`,
  one module for each requirement of released-schema-versions, as the
  crate's tests are now. Each test is named for its scenario in snake
  case:
  - `release_tags`: one table of tags, each read as a release or not,
    with the releases' order;
  - `released_folder`: one table of the kinds of difference, each
    case's answer compared with its expected lines as text
    (`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`);
  - `first_release`, `later_release`, `change_names` and
    `released_versions`: their requirements' scenarios;
  - `released_property`: one proptest, `any_history`, over generated
    releases in shuffled tag order and generated folders. Some folders
    are built from a release's folder, so that both answers occur.
- `crates/weir-schema/tests/released.rs`, the seam: git repositories
  made in temporary folders, each git run with `GIT_CONFIG_GLOBAL` and
  `GIT_CONFIG_SYSTEM` set to `/dev/null`, signing off and an identity
  of the test's own, so the host's git configuration changes nothing.
  It holds the scenarios of "The check reads the repository that holds
  the schema's folder" and "A folder in no repository is named".
- `crates/weir/src/tests/schema.rs`, the command's `run` in this
  process over such repositories, for the weir-command scenarios. It
  runs git but no `node`, so the binary tier gains no test.

Each fixture names events of notes (`NoteWritten`, `NoteArchived`) and
no tool of the family
(`weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`,
`weirs-test-code-names-no-tool-either@eefaa714b65f`). Each doc comment
says its point or names a claim by its name
(`a-code-comment-says-its-point-or-names-a-claim@78105795d12c`).

## Risks / Trade-offs

- [A clone that holds no release tag passes. For example, a checkout
  of one branch's tip with no tags fetched, since a release commit off
  main is held only by its tag.] → `Released.versions` names each
  version and the release that it was held to, so a tool's gate task
  can print what it compared. The gate's clone must hold the tags.
  That belongs to each tool's gate, where the task is added.
- [A schema's folder moved between releases is compared at its path
  now, so a version released at the old path counts as never
  released.] → No tool has moved its schema's folder. A move is a
  change in the tool's own repository, and the move's change must keep
  the line by hand.
- [Each release's folder is read whole, and one tool has over a hundred
  release tags.] → One `ls-tree` for each tag lists ids alone. Each
  distinct file is read once, and a version that no release changed
  shares its object ids across tags.
- [A tag named like a release that no release flow made.] → Only the
  release flow makes such tags
  (`a-release-tags-a-release-commit-off-main@c2c371868638`). The check
  reads every such tag as a release.

## Migration Plan

Nothing in weir migrates. weir's own tree holds no store's schema with
a release, so weir's gate gains no task. Each tool with a store's
schema adds the call to its gate's schema task when it moves its weir
pin. A tool whose released version already changed returns it to its
first release's folder in that same change, and puts each new event in
a new version.
