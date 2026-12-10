# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. `weir-schema`'s unit tests are in
`crates/weir-schema/src/tests/`, one module for each name that design D7
gives, each declared in `src/tests/mod.rs`. They build trees in memory
and start no process. The seam tests are
`crates/weir-schema/tests/stable.rs`. They make git repositories in
temporary folders, with the host's git configuration shut out as design
D7 says. The command's tests are in `crates/weir/src/tests/schema.rs`.
Each test is named for its scenario in snake case, after the prefix that
its task gives. The schema project's `test-files` task runs
`cargo test -p weir-schema` with what follows `--`, and the weir
project's runs `cargo test -p weir` the same way. Each doc comment says
its point or names the claims it rests on, by the names design.md gives.
No code, doc, test or fixture names a tool of the family: the fixtures'
events are `NoteWritten` and `NoteArchived`.

## 1. weir-schema holds a folder to the stable release before

- [ ] 1.1 `crates/weir-schema/Cargo.toml` takes `proptest.workspace = true` among its dev-dependencies. `crates/weir-schema/src/stable.rs` is a new module of the crate, declared in `src/lib.rs`. It gives the answer `Stable`, with its `versions` and its `changes`, `Change`, and the crate-private `hold(now, carried, release)` of design D3, which takes as carried each root folder `v<N>` of `carried` that holds a file, and compares no other entry. `src/tests/stable_versions.rs` holds "A version that only beta releases carry", "No version carried", "A file beside the versions" and "The versions compared". True when `devenv shell -- moon run schema:test-files -- tests::stable_versions::` passes.
- [ ] 1.2 `hold` compares each carried version's files byte for byte with the stable release's, and gives one `Change` for each file added, removed or changed, and one for a carried version that the folder no longer holds whole (design D3). Each `Change` writes one line, as design D4 says. `src/tests/stable_folder.rs` holds one table test, `each_kind_of_difference`. Its cases are "Alike", "An event changed", "An event added", "An event removed", "The shared definitions changed" and "A carried version removed", and each case's answer is compared with its expected lines as text. True when `devenv shell -- moon run schema:test-files -- tests::stable_folder::each_kind_of_difference` passes.
- [ ] 1.3 `hold` names an event's file as `v<N>.<Name>`, `shared.schema.json` as its version's shared definitions and any other file by its path in its version's folder, and each change names the release as its caller gave it. It gives the changes in the order of their versions' numbers, then of their files' names (design D3, D4). `src/tests/stable_names.rs` holds "Differences in order". True when `devenv shell -- moon run schema:test-files -- tests::stable_names::differences_in_order` passes.
- [ ] 1.4 `src/tests/stable_property.rs` holds the proptest `any_two_folders`. Over a generated stable release's folder and a generated schema's folder, some built from the release's folder, `hold` gives no change exactly where each version of the release's folder is in the schema's folder as the release held it (design D7, `a-rule-over-every-input-is-one-property-test`). True when `devenv shell -- moon run schema:test-files -- tests::stable_property::any_two_folders` passes.

## 2. weir-schema reads the stable release through git

- [ ] 2.1 A new module of `weir-schema` reads the schema's folder at the stable release's revision, through the git commands of design D5, each run at the repository's root with `LC_ALL=C`. `stable(schema_dir, release)`, exported from `src/lib.rs` with `Stable` and `Change`, reads the folder with `read_schema`, reads the release's folder and gives `hold`'s answer. `tests/stable.rs` holds, each test prefixed `reads_`: "A schema's folder below the repository's root", "A release commit off the main branch", "An annotated tag" and "A commit given by its id". True when `devenv shell -- moon run schema:test-files -- --test stable reads_` passes.
- [ ] 2.2 Each git command runs with the seven variables of design D5 removed from its environment. `tests/stable.rs` holds "git's environment names another repository" as `reads_when_gits_environment_names_another_repository`, which sets `GIT_DIR` and `GIT_INDEX_FILE` to another repository's for the call. True when `devenv shell -- moon run schema:test-files -- --test stable reads_when_gits_environment_names_another_repository` passes.
- [ ] 2.3 `Failure` gains `Repository`, which names the schema's folder, the revision and git's words. `stable` gives it, and no change, where the folder lies in no repository, git cannot be run, the revision names no commit, or the revision's tree cannot be read (design D5). `tests/stable.rs` holds, each test prefixed `names_`: "A folder in no repository", "A revision that names no commit" and "A revision written as an option", the last also holding that no file is made in the repository's root. True when `devenv shell -- moon run schema:test-files -- --test stable names_` passes.
- [ ] 2.4 `src/lib.rs`'s crate doc says that the crate holds each version that the stable release before carries to that release's folder, naming `a-released-schema-version-never-changes` and `weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names`. Each new public item has its doc. `src/tree.rs`'s doc of `read_schema` no longer calls it the one function of the crate that touches the disk. `crates/weir-schema/Cargo.toml`'s description names the stable check. True when `devenv shell -- moon run schema:lint` passes.

## 3. weir schema check --stable

- [ ] 3.1 `weir schema check` takes `--stable <revision>`, and needs one of `--rust`, `--typescript` and `--stable`. `--stable` with no revision, and `weir schema gen` given `--stable`, print the usage. The usage names `--stable <revision>` on the line of `weir schema check` (design D6). `crates/weir/src/tests/schema.rs` holds, each test prefixed `usage_`: "No check named", "The stable check asked of gen" and "The stable check with no revision". True when `devenv shell -- moon run weir:test-files -- tests::schema::usage_` passes.
- [ ] 3.2 `weir schema check --stable` reads and checks the schema through `check` with the outputs its options name. It then runs `stable`, writes each difference of both checks on a line of its own on standard error, and exits 0 where there is none and 1 otherwise. A refused schema is refused as now, and `Failure::Repository` is one line and exits 2 (design D6). `crates/weir/src/tests/schema.rs` holds, over git repositories made in temporary folders and each test prefixed `stable_`: "Carried versions as the stable release held them", "A carried event changed", "Both checks fail", "A schema refused, with --stable", "A schema in no repository" and "A revision the repository does not hold". True when `devenv shell -- moon run weir:test-files -- tests::schema::stable_` passes.
- [ ] 3.3 `crates/weir/src/main.rs`'s crate doc and the doc of its `schema` function say what `--stable` does, naming `a-released-schema-version-never-changes`. `crates/weir/Cargo.toml`'s description names `weir schema check --stable`. True when `devenv shell -- moon run weir:lint` passes.
