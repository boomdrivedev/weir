# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. `weir-schema`'s unit tests are in
`crates/weir-schema/src/tests/`, one module for each requirement of
released-schema-versions, as design D7 names them. Each module is
declared in `src/tests/mod.rs`, and each test is named for its scenario
in snake case. They build trees in memory and start no process. The
seam tests are `crates/weir-schema/tests/released.rs`. They make git
repositories in temporary folders, with the host's git configuration
shut out as design D7 says. The command's tests are in
`crates/weir/src/tests/schema.rs`. The schema project's `test-files`
task runs `cargo test -p weir-schema` with what follows `--`, and the
weir project's runs `cargo test -p weir` the same way. Each doc comment
says its point or names the claims it rests on, by the names design.md
gives. No doc, test or fixture names a tool of the family: the fixtures'
events are `NoteWritten` and `NoteArchived`.

## 1. weir-schema reads a release from its tag

- [x] 1.1 `crates/weir-schema/Cargo.toml` takes `proptest.workspace = true` among its dev-dependencies. `crates/weir-schema/src/released.rs` is a new module of the crate, declared in `src/lib.rs`. It gives the crate-private parse of design D2, which reads a tag as a release only where it is `v<major>.<minor>.<patch>` with no leading zero, and orders releases by their three numbers. `src/tests/release_tags.rs` holds one table test, `the_tags_read_as_releases`, with the cases of "Releases ordered by their numbers" and "Tags that are no release". True when `devenv shell -- moon run schema:test-files -- tests::release_tags::` passes.

## 2. weir-schema holds each released version to its first release

- [x] 2.1 `src/released.rs` gives `Release`, a tag and the schema's folder at that tag as a `Tree`, the answer `Released` with its `versions` and its `changes`, and the crate-private `hold(now, releases)` of design D3, which takes each version's first release as the first release in order that holds a file under `v<N>/`. `src/tests/first_release.rs` holds "A version first carried by a later release" and "A version that no release carries". True when `devenv shell -- moon run schema:test-files -- tests::first_release::` passes.
- [x] 2.2 `hold` compares each released version's files byte for byte with its first release's, and gives one `Change` for each file added, removed or changed, and one for a released version that the folder no longer holds whole (design D3). Each `Change` writes one line, as design D4 says. `src/tests/released_folder.rs` holds one table test, `each_kind_of_difference`. Its cases are "Alike", "An event changed", "An event added", "An event removed", "The shared definitions changed" and "A released version removed", and each case's answer is compared with its expected lines as text. True when `devenv shell -- moon run schema:test-files -- tests::released_folder::` passes.
- [x] 2.3 `hold` names an event's file as `v<N>.<Name>`, `shared.schema.json` as its version's shared definitions and any other file by its path in its version's folder. It gives the changes in the order of their versions' numbers, then of their files' names (design D3, D4). `src/tests/change_names.rs` holds "Differences in order". True when `devenv shell -- moon run schema:test-files -- tests::change_names::differences_in_order` passes.
- [x] 2.4 `hold` holds a version to its first release alone, whatever a later release holds (design D3). `src/tests/later_release.rs` holds "A later release's change, returned" and "A later release's change, kept". True when `devenv shell -- moon run schema:test-files -- tests::later_release::` passes.
- [x] 2.5 `Released.versions` gives each version that a release holds, with its first release's tag, in the order of the versions' numbers (design D1). `src/tests/released_versions.rs` holds "The versions compared". True when `devenv shell -- moon run schema:test-files -- tests::released_versions::the_versions_compared` passes.
- [x] 2.6 `src/tests/released_property.rs` holds the proptest `any_history`. Over generated releases, in shuffled tag order, and generated folders, some built from a release's folder, `hold` gives no change exactly where each version that a release holds is as the first release that holds it held it (design D7, `a-rule-over-every-input-is-one-property-test`). True when `devenv shell -- moon run schema:test-files -- tests::released_property::any_history` passes.

## 3. weir-schema reads the releases through git

- [x] 3.1 A new module of `weir-schema` reads the releases of the repository that holds the schema's folder, through the git commands of design D5, each run at the repository's root in one language. `released(schema_dir)`, exported from `src/lib.rs`, reads the folder with `read_schema`, reads the releases and gives `hold`'s answer. `Released`, its version and its `Change` are exported too. `tests/released.rs` holds "A schema's folder below the repository's root", "A release commit off the main branch" and "An annotated tag". True when `devenv shell -- moon run schema:test-files -- --test released` passes.
- [x] 3.2 Each git command runs with the seven variables of design D5 removed from its environment. `tests/released.rs` holds "git's environment names another repository", which sets `GIT_DIR` and `GIT_INDEX_FILE` to another repository's for the call. True when `devenv shell -- moon run schema:test-files -- --test released gits_environment_names_another_repository` passes.
- [x] 3.3 `Failure` gains `Repository`, which names the schema's folder and git's words. `released` gives it, and no change, where the folder lies in no repository, git cannot be run, or a release's tree cannot be read (design D5). `tests/released.rs` holds "A folder in no repository". True when `devenv shell -- moon run schema:test-files -- --test released a_folder_in_no_repository` passes.
- [x] 3.4 `src/lib.rs`'s crate doc says that the crate holds each released version of a store's schema to its first release's folder, naming `a-released-schema-version-never-changes`. Each new public item has its doc. `src/tree.rs`'s doc of `read_schema` no longer calls it the one function of the crate that touches the disk. `crates/weir-schema/Cargo.toml`'s description names the released check. True when `devenv shell -- moon run schema:lint` passes.

## 4. weir schema check --released

- [x] 4.1 `weir schema check` takes `--released`, and needs one of `--rust`, `--typescript` and `--released`. `weir schema gen` prints the usage for `--released`. The usage names `--released` on the line of `weir schema check` (design D6). `crates/weir/src/tests/schema.rs` holds "No check named" as `usage_no_check_named` and "The released check asked of gen" as `usage_the_released_check_asked_of_gen`. True when `devenv shell -- moon run weir:test-files -- tests::schema::usage_` passes.
- [ ] 4.2 `weir schema check --released` reads and checks the schema through `check` with the outputs its options name. It then runs `released`, writes each difference of both checks on a line of its own on standard error, and exits 0 where there is none and 1 otherwise. A refused schema is refused as now, and `Failure::Repository` is one line and exits 2 (design D6). `crates/weir/src/tests/schema.rs` holds, over git repositories made in temporary folders: "Released versions as their first releases held them" as `released_versions_as_their_first_releases_held_them`, "A released event changed" as `released_event_changed`, "Both checks fail" as `released_both_checks_fail`, "A schema refused, with --released" as `released_schema_refused`, and "A schema in no repository" as `released_schema_in_no_repository`. True when `devenv shell -- moon run weir:test-files -- tests::schema::released_` passes.
- [ ] 4.3 `crates/weir/src/main.rs`'s crate doc and the doc of its `schema` function say what `--released` does, naming `a-released-schema-version-never-changes`. `crates/weir/Cargo.toml`'s description names `weir schema check --released`. True when `devenv shell -- moon run weir:lint` passes.
