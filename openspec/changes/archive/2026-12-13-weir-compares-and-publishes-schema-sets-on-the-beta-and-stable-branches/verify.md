# Verify: weir-compares-and-publishes-schema-sets-on-the-beta-and-stable-branches

The work on
`change/weir-compares-and-publishes-schema-sets-on-the-beta-and-stable-branches`,
at `36e32b9b`, against `bolt/weir-publishes-schema-sets-on-the-beta-and-stable-branches`.
It holds, and the change is ready to archive.

## The checks

`sluice exec bolt/weir-publishes-schema-sets-on-the-beta-and-stable-branches`,
run one time: 55 tasks passed, and their results are recorded under their
keys for `36e32b9`.

| task | outcome |
|---|---|
| `branch:format`, `branch:lint`, `branch:typecheck` | passed |
| `schema:format`, `schema:lint`, `schema:typecheck` | passed |
| `weir:format`, `weir:lint`, `weir:typecheck` | passed |
| `root:format`, `root:lint-licenses`, `root:lint-toml`, `root:lint-yaml` | passed |
| `format`, `lint` and `typecheck` of `adapters`, `attach`, `bounded`, `cadence`, `capture`, `delivery`, `engine`, `instance`, `kinds`, `pack`, `policy`, `resident`, `sign` and `signals` | passed |

These are the gate's `check-static` tasks for the projects that the
change affects. The stage ran no other suite or layer, so it did not run
the crates' tests. The tests named below were checked by reading them
against their scenarios. The apply stage ticked each task on the
`test-files` run that the task names.

## OpenSpec

- `openspec instructions apply --change weir-compares-and-publishes-schema-sets-on-the-beta-and-stable-branches --json`:
  `state: all_done`, 23 of 23 tasks done.
- `openspec validate weir-compares-and-publishes-schema-sets-on-the-beta-and-stable-branches --strict`:
  `Change 'weir-compares-and-publishes-schema-sets-on-the-beta-and-stable-branches' is valid`.

## The specs against the work

### schema-sets

| requirement | where it holds | scenario's test |
|---|---|---|
| A set's schemas are the folders that hold its versions | `Set::new` walks from the root, `walk` takes a folder that holds a `v<N>` with a file (`versions_in`, through `check::version_number`) and goes into no version's folder | `tests::set_schemas::schemas_at_two_paths`, `tests::set_schemas::a_folder_named_like_a_version_inside_a_version` |
| The set compare holds each version of the stable set | `compare_sets` runs `stable::hold` for each schema of the stable set, over the candidate's `subtree` at the same path, which is empty where the candidate has no such schema | `tests::set_compare::each_kind_of_difference` (the cases "Stable versions kept, new versions and schemas added" and "A file beside the versions changed") |
| Each change of a stable version is named | `SetChange` shows the schema and the stable check's `Change`, through `Change::say` with "the stable set" | `tests::set_compare::each_kind_of_difference` (the cases "An event changed", "An event added to a stable version", "A stable version dropped" and "A stable schema dropped") |
| The set compare gives its differences and its versions in order | `Set::schemas` is sorted, and `hold` gives one schema's differences in order | `tests::set_compare::two_schemas_differ` |
| The set compare passes exactly where each stable version is kept | as above | `tests::set_property::any_two_sets`: the stable set and the candidate are generated either independently or by editing the stable set, and the test also checks the versions compared |
| A set at a branch's head is read from the copy | `set_at` reads through `weir_branch::read` and `Tip::files("")`. A branch the copy does not hold gives `Head::default()`. A file that is not UTF-8 fails with `TipError`, which names the path and `is not UTF-8 at <commit>` | `head_a_copy_behind_its_remote` (no call), `head_no_stable_branch` |
| The beta check holds each stable version to a set the beta branch held | `beta_check` runs over `weir_branch::history(beta)` and keeps each version that no commit holds file for file | `beta_held_by_an_older_beta_set`, `beta_held_only_with_other_files`, `beta_a_version_of_a_set_that_beta_never_held_whole`, `beta_no_beta_branch`; each finds no call made by the check |
| A publish is one commit whose tree is the set | `publish` lands the set through `write_whole`. The `what` is `publish the schema set of <version> from the archive <digest>`, and weir-branch adds `Asked-by` | `publish_a_set_replaces_the_set_before`, `publish_the_first_set_of_a_branch` |
| A publish fetches once before its push | `publish` runs one `Remote::fetch` of the branch, plus `beta` for `Stable`, after `checked` | `stable_a_publish_onto_stable_through_a_new_copy` (calls `upload-pack, receive-pack`; the copy holds `beta` at the remote's tip) |
| A publish onto stable is checked on the tip it lands on | `form` runs `compare_sets` against `set_of` the tip it is handed, at each try. It reuses the beta check's answer, which is read once after the fetch: a refused push fetches only `stable`, so the copy's `beta` does not move between tries (design decision 7). `Beta` runs neither | `stable_a_stable_version_changed`, `stable_a_version_that_no_beta_set_held`, `stable_a_stable_branch_that_moved` (calls `upload-pack, receive-pack, upload-pack`, refused at B, `stable` stays at B), `publish_a_beta_version_changes` |
| A set the branch already holds is written nothing | `form` gives nothing to write when the tip's first line names the same version and digest and the tip's files are the set's | `publish_the_same_set_again`, `publish_the_same_files_as_another_version` |
| A set or an ask that cannot be published is refused | `checked` refuses an empty set, a file that is not UTF-8, a version or digest that is not `one_word`, and `Ask::check`, all before the fetch | `tests::set_ask::each_refusal_of_a_set_or_an_ask` (eleven cases, each onto `beta` and `stable`, each with its words, and no copy made) |
| A branch's head names its version and digest | `published` reads the copy's tip and its `message`, through `named` | `published_after_a_publish`, `published_no_branch`, `published_a_commit_that_no_publish_made`; each finds no call made by the read |

The tests named without a module are in `crates/weir-schema/tests/sets.rs`.

### shared-branch-write

| requirement | where it holds | scenario's test |
|---|---|---|
| A write is one commit on the tip read, touching no working copy (modified) | `commit::make` with `whole`: the index starts from `read-tree --empty`, and the tip stays the commit's parent | `write::*` (unchanged), `whole::a_whole_write_holds_only_its_own_files` (the parent is the tip, the tree is exactly the given files, the working tree is unchanged and no temporary index is left) |
| A whole write is formed and landed as every write | `write_whole` and `write` share `run` and `tries`. `check_places` holds a whole write's paths against each other alone | `whole::a_whole_write_on_a_moved_branch` (formed on A then B, two tries, the tree as formed on B), `whole::a_whole_write_whose_paths_collide` (refused naming `sets/a`, no commit), `whole::a_whole_write_with_nothing_to_write` |
| A tip gives its commit's message | `Tip::message` reads `git cat-file commit` and gives the text after the first blank line | `read::a_writes_message_read_back` (`add a record\n\nAsked-by: a test\n`, no call) |
| A branch's history is read from its copy | `history` runs `git rev-list --topo-order` from `read`'s tip, and gives none where there is no tip | `history::three_writes` (newest first, each tip's files as they stood, no call), `history::a_branch_that_does_not_exist` (before and after a fetch, no call) |

The tests are in `crates/weir-branch/tests/git/`.

### weir-command

| requirement | where it holds | scenario's test |
|---|---|---|
| weir schema compare holds a folder's set to a stable set | `schema_compare` writes one line on standard output with exit 0, or one line on standard error for each difference with exit 1 | `tests::schema::compare_each_stable_version_kept`, `tests::schema::compare_a_stable_event_changed` |
| The stable set is a folder or a branch's head | `rsplit_once('@')` on `beta` or `stable` goes to `stable_head`: one fetch into `Copy`, then `set_at`, and the name is `<repository>@<branch> at <commit>` | `tests::schema::compare_the_head_of_a_remotes_stable_branch`, `tests::schema::compare_a_remote_with_no_stable_branch` |
| A repository is GitHub's or a git address | `repository_address`, with `weir_branch::check_url` for an address that holds `://` | `tests::schema::githubs_repository`, `tests::schema::repositories_refused` (four repositories, each through all three commands, each answer worded and never `secret`, exit 2) |
| weir schema publish commits a folder's set onto a branch | `schema_publish` runs `weir_schema::publish` with `now_utc` and a stale age of sixty seconds | `tests::schema::publish_a_set_published_to_beta`, `tests::schema::publish_the_same_set_published_again` |
| A refused publish names why and exits 1 | each `PublishError::lines()` line goes to standard error with exit 1. A fetch or a read of the copy that fails exits 2 | `tests::schema::publish_a_stable_version_changed`, `tests::schema::publish_a_version_that_no_beta_set_held` |
| weir schema published names the version a branch's head holds | `schema_published` gives exit 0 with the version, exit 0 with nothing, exit 1 for `NotPublished`, and exit 2 for a failed fetch | `tests::schema::published_the_version_a_branch_holds`, `tests::schema::published_a_branch_the_remote_lacks`, `tests::schema::published_a_head_that_no_publish_made`, `tests::schema::published_a_remote_that_cannot_be_fetched` |
| The schema set commands' usage | `set_options` and `set_branch` return `Exit::Usage` before any remote is reached | `tests::schema::set_commands_usage` (the three cases of "Options missing or not taken", one case for each other missing option, and an option not taken, given twice or with a second folder) |
| Each run leaves no copy behind | `Copy` holds a `tempfile::TempDir` under the system's temporary folder, which is removed when it is dropped | `tests/cli/schema.rs` `a_publish_leaves_its_temporary_folder_as_it_found_it` (the built binary, `TMPDIR` set for the child, one run that lands and one that is refused) |

## Beyond the specs

- No new third-party crate. `weir-schema` takes `weir-branch` and `time`,
  and `schema`'s moon project depends on `branch` and takes
  `crates/weir-branch` and `crates/weir-bounded` among its inputs, as
  the proposal says.
- weir-branch's public API gains `write_whole`, `history`,
  `Tip::message`, `Ask::check` and `check_url`, made public for the
  command's check of a repository before its first call. No existing
  function's signature changes.
- The beta check runs once for each publish, not inside each try's
  form. The spec's "at each try" holds, because the copy's `beta` does
  not move between tries. design.md's decision 7 says so.
