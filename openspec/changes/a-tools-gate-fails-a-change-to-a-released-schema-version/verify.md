# Verify

The work on
`change/a-tools-gate-fails-a-change-to-a-released-schema-version` at
648b56aa, cut from `bolt/a-released-schema-version-never-changes`,
holds. Both layers of the repository's checks pass, OpenSpec's own
checks pass, and every requirement and scenario of the change's two
delta specs has a test named for it that passes and code that does
what it says. The change is archived.

## Checks

Each layer ran once, on the branch as it stands, as CLAUDE.md names it.

- `devenv shell -- moon run :#check-static`: **passes**, exit 0, 58
  tasks (6 replayed from cache). Among them `schema:lint`,
  `schema:typecheck`, `weir:lint` and `weir:typecheck`, the `cargo
  clippy` and `cargo check` of the two crates this change touches, and
  `root:format` and `root:lint-json`.
- `devenv shell -- check-fast`: **passes**, exit 0, 81 tasks (6
  replayed from cache). Among them:
  - `schema:test`: 107 unit tests, `tests/greetings.rs`' and
    `tests/livestore.rs`' 4 and 17, and `tests/released.rs`' 5; all
    passed.
  - `weir:test`: 38 unit tests and `tests/cli`'s 17, all passed.
  - every other crate's `test`, `lint` and `typecheck`, all passing.
  - `root:specs`: 49 of 49 specs valid. `root:changes`: 1 open change,
    valid under `openspec validate --strict` and archiving to specs
    that are. `root:changes-cases`: every case holds.
  - `root:format`, `lint-json`, `hooks`, `toolchain` and `install`.

OpenSpec:

- `openspec instructions apply --change a-tools-gate-fails-a-change-to-a-released-schema-version --json`:
  `state: all_done`, 14 of 14 tasks done.
- `openspec validate a-tools-gate-fails-a-change-to-a-released-schema-version --strict`:
  valid.

## Tasks

All 14 tasks of groups 1 to 4 are ticked, and each one's condition
holds: the tests and lints each names passed in the runs above.

- 1.1: `crates/weir-schema/Cargo.toml` takes `proptest` among its
  dev-dependencies. `src/released.rs` gives `Tag::parse`, which reads
  `v<major>.<minor>.<patch>` with no leading zero, and `releases`,
  which sorts by the three numbers. `tests::release_tags::the_tags_read_as_releases`
  passed, its table holding both scenarios and six cases more.
- 2.1 to 2.5: `Release`, `Released` with `versions` and `changes`,
  `ReleasedVersion`, `Change`, `ChangeKind` and the crate-private
  `hold` of design D3, whose `Display` writes D4's lines.
  `tests::first_release` 2, `tests::released_folder::each_kind_of_difference`,
  `tests::change_names::differences_in_order`, `tests::later_release`
  2 and `tests::released_versions::the_versions_compared` passed.
- 2.6: `tests::released_property::any_history` passed, over generated
  releases in shuffled tag order, folders taken from a release, made
  of their own or absent, and stray root entries that are no version.
- 3.1 to 3.3: `src/git.rs` runs `rev-parse --show-toplevel
  --show-prefix`, `for-each-ref` over `refs/tags`, one `ls-tree -r -z`
  for each release and one `cat-file --batch` over the distinct object
  ids, each at the repository's root with `LC_ALL=C` and the seven
  variables of D5 removed. `released` is exported with `Released`,
  `ReleasedVersion`, `Change` and `ChangeKind`. `Failure::Repository`
  names the folder and git's words on one line. `tests/released.rs`'s
  five tests passed.
- 3.4: the crate doc of `src/lib.rs` names
  `a-released-schema-version-never-changes`, each new public item has
  its doc under `#![deny(missing_docs)]`, `read_schema`'s doc no longer
  calls it the crate's one function that touches the disk, and the
  crate's description names the released check. `schema:lint` passes.
- 4.1 and 4.2: `weir schema check` takes `--released` and needs one of
  `--rust`, `--typescript` and `--released`; `weir schema gen` gives
  the usage for it. Check runs `check`, then `released`, and writes
  each line of both on standard error. `Failure::Repository` is one
  line and exits 2. `tests::schema::usage_` 2 and
  `tests::schema::released_` 5 passed.
- 4.3: `crates/weir/src/main.rs`'s crate doc and `schema`'s doc say
  what `--released` does, naming `a-released-schema-version-never-changes`,
  and `crates/weir/Cargo.toml`'s description names
  `weir schema check --released`. `weir:lint` passes.

No doc, test or fixture names a tool of the family: the fixtures'
events are `NoteWritten` and `NoteArchived`, and the seam's schema
lives at `crates/notes/schema`.

## Specs

Each scenario, and the test that holds it, all passing.

### released-schema-versions

- *A release is a tag named for its version*: Releases ordered by
  their numbers, and Tags that are no release, are cases of
  `tests::release_tags::the_tags_read_as_releases`.
- *A version's first release is the first that holds its folder*:
  `tests::first_release::a_version_first_carried_by_a_later_release`,
  `tests::first_release::a_version_that_no_release_carries`.
- *Each released version keeps its first release's folder*: Alike, An
  event changed, An event added, An event removed, The shared
  definitions changed and A released version removed are the cases of
  `tests::released_folder::each_kind_of_difference`, each compared
  with its line as text.
- *A later release does not move a version's line*:
  `tests::later_release::a_later_releases_change_returned`,
  `tests::later_release::a_later_releases_change_kept`.
- *The check passes exactly where each released version is as its
  first release held it*: `tests::released_property::any_history`.
- *Each difference names its file in the terms of the schema*:
  `tests::change_names::differences_in_order`.
- *The check gives each released version with its first release*:
  `tests::released_versions::the_versions_compared`.
- *The check reads the repository that holds the schema's folder*:
  `tests/released.rs`'s `a_schemas_folder_below_the_repositorys_root`
  (with `schema.old` beside the folder, unread),
  `a_release_commit_off_the_main_branch` (the tag's commit on no
  branch, checked with `git branch --contains`), `an_annotated_tag`
  and `gits_environment_names_another_repository` (`GIT_DIR` and
  `GIT_INDEX_FILE` naming a decoy with its own release).
- *A folder in no repository is named*: `tests/released.rs`'s
  `a_folder_in_no_repository`, with `GIT_CEILING_DIRECTORIES` at the
  temporary folder.

### weir-command

- *weir schema check --released holds each released version to its
  first release*: `tests::schema::released_versions_as_their_first_releases_held_them`,
  `released_event_changed`, `released_both_checks_fail` (the line
  naming `v1.rs` first, then `v1.NoteWritten` and `v0.1.0`) and
  `released_schema_refused` (one line naming the event's file and
  `/x-permission`, exit 1).
- *A schema's folder in no repository is named*:
  `tests::schema::released_schema_in_no_repository`, one line naming
  the folder, exit 2.
- *The schema commands' usage*, modified: No output named,
  `schema_gen_with_no_output_prints_the_usage`; No check named,
  `usage_no_check_named`, with and without `--calls`; The released
  check asked of gen, `usage_the_released_check_asked_of_gen`, `<r>`
  not made; A schema's folder that is not there,
  `schema_check_names_a_folder_not_there`.

## Notes

Neither stops the archive.

- The requirement *Each difference names its file in the terms of the
  schema* orders a version's differences "by their files' names", and
  its scenario puts the shared definitions of version 1 before
  `v1/notes.txt`, which a plain name sort would not. `hold` sorts
  `shared.schema.json` first, then by name, as the scenario and the
  doc of `Released.changes` say. A later version of the requirement
  could say "the shared definitions first" in its text.
- `tests::schema::released_schema_in_no_repository` relies on the
  temporary folder lying in no repository, where the seam's
  `a_folder_in_no_repository` sets `GIT_CEILING_DIRECTORIES`. It
  passes here; a host whose temporary folder lies in a repository
  would fail it.
