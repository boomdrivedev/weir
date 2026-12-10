# Design

## Context

See proposal.md for why. A store's schema is one folder of version
folders, `v<N>`, each holding one file for each event and, where the
version shares definitions, `shared.schema.json`
(`each-stores-schema-is-closed-json-schema-one-folder-per-version@88a1a1859a0b`,
openspec/specs/store-schema). `weir-schema` reads such a folder into a
`Tree`, each file's bytes by its path in the folder, and checks it
whole. Its `check` compares what the generator writes with each
committed output folder. Tools call `weir-schema` in-process from their
gate's schema task, with no `weir` binary, no Node and no network.
`weir schema check` runs the same `check` for the cloud's gate.

A tool's release is beta until a person promotes it to stable. timber
moves each tool's `beta` channel on each publish, and a person's
promotion moves `stable` from among what `beta` held
(`a-channel-is-its-component-and-its-name@632dc3523d0a`). So the stable
release before a promotion is the head of the tool's `stable` channel,
and only the promoter knows it. A release's tag names a release commit
off main (`a-release-tags-a-release-commit-off-main@c2c371868638`), so a
release commit is held by its tag and by no branch.

The cloud keeps the same line for its own pins: a spoken version keeps
its tree once a stable release of its tool carries it
(`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it@f511e3231b9e`).
The cloud's gate compares its pins with its pin on main. This check
compares a tool's release with the tool's stable release before it. Both
hold the claim `a-released-schema-version-never-changes@063543dc9215`,
each over its own copy of the folder.

## Goals / Non-Goals

**Goals:**

- One function in `weir-schema` that a promotion to stable calls, beside
  `check`. It holds each version that the stable release before carries
  to that release's folder, and names each difference.
- The same check through `weir schema check --stable <revision>`.
- The logic proved as units over trees in memory, and git's reads
  proved as a seam over repositories in temporary folders
  (`logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`).

**Non-Goals:**

- Each tool's promotion to stable. Each tool runs the check where its
  promotion runs, and names the stable release before. That is a change
  in each tool's own repository, and in timber's policy where a
  `stable` channel requires the check's result.
- Which release is stable. weir reads no channel, no tag list and no
  forge, so it never decides what is stable.
- The form of a version. The stable check compares folders and judges
  no keyword. A carried version may come before a later rule of the
  form, and it still keeps its folder. The form stays with
  `check_schema`.
- The cloud's own pin rule. The cloud reads its pins, not a tool's
  release.

## Decisions

D1 to D6 are one decision in Boom,
`weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names`,
proposed. Each doc comment of the check names it.

### D1. The check lives in weir-schema, beside check

`weir-schema` gives `stable(schema_dir: &Path, release: &str) ->
Result<Stable, Failure>`. `release` is the revision of the stable
release before. `Stable` holds `versions`, each version that the stable
release carries, and `changes`, each difference. Tools already call
`weir-schema`, so a tool adds one call and no new pin or project
(`each-stores-events-have-one-schema-and-one-generator@6d8c3ff23647`).

- Not taken: a crate of its own. It adds a pin, a project and a
  dependency on `Tree` for one function.
- Not taken: the `weir` binary alone. A caller in Rust calls the
  library and needs no `weir` binary.
- Not taken: inside `check`, by a field of `Outputs`. The cloud's gate
  runs `check` over its pinned copies, which no stable release of the
  cloud's holds, and `check` would then run git.

### D2. The caller names the stable release before, as a revision

The check takes one revision: a tag, a branch or a commit id that
`git rev-parse` resolves to a commit of the repository that holds the
schema's folder. The new release's folder is the schema's folder on the
disk, as `check` reads it: the promoter checks out the release it
promotes. The check names the stable release by the revision as its
caller gave it.

- Not taken: weir finds the stable release from the tags. A tag says
  nothing of stable or beta in the family; timber's `stable` channel
  does, and weir names no tool
  (`weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`).
- Not taken: two revisions, the stable release and the new one. Every
  other schema check reads the folder on the disk, and a promotion's
  checkout already holds the release it promotes.
- Not taken: a second folder in place of a revision. Each caller would
  then read the release's folder out of git itself, and the family
  would hold that read in each tool, not once in weir.

### D3. A pure function holds the folder to the stable release

`hold(now: &Tree, carried: &Tree, release: &str) -> Stable`, where
`carried` is the schema's folder at the stable release before. Each root
folder `v<N>` of `carried`, named as store-schema names a version, that
holds a file is a carried version. A root entry of either tree that is
no `v<N>` is not compared. For each carried version, byte for byte:

- a file under `v<N>/` now and not at the stable release: added;
- a file at the stable release and not now: removed;
- a file in both whose bytes differ: changed;
- no `v<N>` in the schema's folder now: one change for the version
  whole, removed. Its files are not named one by one.

A version that only the schema's folder holds is not compared, so a
version that only beta releases carry changes freely. The changes come
in the order of their versions' numbers, then of their files' names.
`hold` starts no process and reads no disk, so each rule of it is a unit
test. The rule over every input is one property test
(`a-rule-over-every-input-is-one-property-test@e907c4f925b9`).

- Not taken: each file compared as a JSON value. The cloud keeps a
  carried version's git tree, and each `v<N>.rs` holds the text of its
  version's files (openspec/specs/schema-generation, "Each version's
  module holds its files"). A file reformatted is a changed file.

### D4. Each change names its file in the schema's terms

A `Change` holds the version's number, the release as given, the file
(none for the version whole) and how it changed. Its `Display` is one
line:

- `v1.NoteWritten: changed since the stable release v0.1.0`
- `v1.NoteArchived: added to version 1 since the stable release v0.1.0`
- `v1.NoteArchived: removed from version 1 since the stable release v0.1.0`
- `the shared definitions of version 1: changed since the stable release v0.1.0`
- `v1/notes.txt: changed since the stable release v0.1.0`
- `version 1: removed, though the stable release v0.1.0 carries it`

An event's file `<Name>.schema.json` is named `v<N>.<Name>`, as
store-schema names an event. The builder may choose other words, where
each line names the version, the file in these terms and the release.

### D5. git is read through the repository that holds the folder

A new module of `weir-schema` reads the stable release's folder. It
touches the disk and runs git, as `read_schema` touches the disk and
`typescript` runs `node`:

1. `git rev-parse --show-toplevel --show-prefix`, run in the schema's
   folder, gives the repository's root and the folder's path in it.
2. `git rev-parse --verify --quiet --end-of-options <release>^{commit}`
   gives the commit. A revision that names no commit, one written as an
   option among them, gives no commit, and the check fails.
3. `git ls-tree -r -z <commit> -- <prefix>` lists each file under the
   folder at that commit with its object id.
4. `git cat-file --batch` reads each object into the stable release's
   `Tree`, keyed by its path below the folder.

Each git command runs at the repository's root, with `LC_ALL=C`, and
with the variables that point git at another repository, work tree,
index or object store removed from its environment, as `weir-branch`'s
git does: `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`,
`GIT_OBJECT_DIRECTORY`, `GIT_ALTERNATE_OBJECT_DIRECTORIES`,
`GIT_COMMON_DIR` and `GIT_QUARANTINE_PATH`. So a task run from a hook
reads the folder's own repository. `weir-schema` keeps its own copy of
the seven names, since `weir-branch`'s module is private to it, and
taking `weir-branch` brings `weir-bounded` and its runtime into every
tool's gate task. No command reaches a remote, so
`no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit@a058456263de`
does not apply. Each git run ends before `stable` returns
(`no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1`).

Where the folder lies in no repository, git cannot be run, the revision
names no commit, or a read fails, `stable` gives `Failure::Repository`,
a new variant that names the folder, the revision and git's words.
`Failure::Read` stays for a folder that cannot be read from the disk.

This departs from
`each-process-a-tool-starts-goes-through-weir-residents-child-call@2bce19daa836`.
The check runs in a gate's or a promotion's process, which has no
resident, no runtime and no state folder for a child's record. Each run
of git is a local read that ends before the call returns. `weir-schema`
runs `node` in the same way, through std's `Command`, and taking
`weir-resident` brings its runtime into every caller.

### D6. weir schema check --stable

`weir schema check` takes `--stable <revision>`. It reads and checks the
schema as now, through `check` with the outputs that its options name,
which may be none. A schema refused is refused as now, and the stable
check does not run. Then the command runs `stable` and writes each
difference of both checks, one on each line on standard error, as
`weir schema check: <line>`. It exits 0 where there is none and 1
otherwise. `Failure::Repository` is one line and exits 2, as a folder
that cannot be read does. The check needs `--rust`, `--typescript` or
`--stable`, and `--stable` needs a revision. `weir schema gen` takes no
`--stable` and prints the usage for it. `--calls` changes only the form
that `check` reads, since the stable check reads no form. The command
writes nothing on standard output, as `weir schema check` does now.

### D7. Tests

- Units over trees in memory under `crates/weir-schema/src/tests/`, one
  module for each requirement of stable-schema-versions that `hold`
  meets, as the crate's tests are now:
  - `stable_versions`: the scenarios of "Only the versions the stable
    release before carries are compared" and "The check gives each
    version it compared";
  - `stable_folder`: one table of the kinds of difference, each case's
    answer compared with its expected lines as text
    (`wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`);
  - `stable_names`: "Differences in order";
  - `stable_property`: one proptest, `any_two_folders`, over a
    generated stable release's folder and a generated schema's folder.
    Some schema's folders are built from the release's folder, so that
    both answers occur.
- `crates/weir-schema/tests/stable.rs`, the seam: git repositories made
  in temporary folders, each git run with `GIT_CONFIG_GLOBAL` and
  `GIT_CONFIG_SYSTEM` set to `/dev/null`, signing off and an identity of
  the test's own, so the host's git configuration changes nothing. It
  holds the scenarios of "The check reads the stable release from the
  repository that holds the schema's folder" and "A repository or a
  revision that cannot be read is named".
- `crates/weir/src/tests/schema.rs`, the command's `run` in this process
  over such repositories, for the weir-command scenarios. It runs git
  but no `node`, so the binary tier gains no test.

Each fixture names events of notes (`NoteWritten`, `NoteArchived`) and
no tool of the family
(`weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`,
`weirs-test-code-names-no-tool-either@eefaa714b65f`). Each doc comment
says its point or names a claim by its name
(`a-code-comment-says-its-point-or-names-a-claim@78105795d12c`).

## Risks / Trade-offs

- [The caller names the wrong release, or none, and the check compares
  with it.] → `Stable.versions` names each version that the check held
  to the release, so a caller can print what it compared. Which release
  is stable stays the promoter's, where timber keeps it.
- [A schema's folder moved since the stable release is compared at its
  path now, so the stable release seems to carry no version.] → The
  answer then gives no version, and a caller that prints the versions
  shows it. A move is a change in the tool's own repository, and that
  change keeps the line by hand.
- [The folder on the disk holds a file that the release commit does
  not, such as an editor's leftover under `v1/`.] → The check names it
  as added, as `check` names a file on the disk. A promotion checks out
  a clean release.
- [A git filter changes a schema file's bytes between the commit and
  the disk.] → No repository of the family filters a schema file, and
  the check then names the file as changed, which fails safe.

## Migration Plan

Nothing in weir migrates. weir's own tree holds no store's schema with
a stable release, so weir's gate gains no task. Each tool adds the call
where its promotion to stable runs, when its weir pin moves. A tool
whose carried version already changed since its stable release returns
it in that same change, and puts each new event in a new version.
