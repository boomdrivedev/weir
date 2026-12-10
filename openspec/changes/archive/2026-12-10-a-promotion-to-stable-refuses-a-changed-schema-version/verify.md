# Verify

The change `a-promotion-to-stable-refuses-a-changed-schema-version`, on
the branch `change/a-promotion-to-stable-refuses-a-changed-schema-version`
at `e81e0348`, verified on 2026-12-10. The work holds, and the change
archives.

## The whole checks

Each layer ran once, through `devenv shell --`, as CLAUDE.md names them.

| layer | command | outcome |
|---|---|---|
| `check-static` | `devenv shell -- moon run :#check-static` | passed, exit 0: 58 tasks (42 cached) |
| `check-fast` | `devenv shell -- check-fast` | passed, exit 0: 81 tasks (42 cached) |

`check-fast` ran each project's format, lint, typecheck and test, and
the root's `format`, `lint-shell`, `lint-nix`, `lint-yaml`, `lint-toml`,
`lint-json`, `hooks`, `toolchain`, `specs`, `changes` and
`changes-cases`. No test failed. Among them:

- `schema:test`: `tests::stable_versions::` (4), `tests::stable_folder::each_kind_of_difference`,
  `tests::stable_names::differences_in_order` and
  `tests::stable_property::any_two_folders` pass among the crate's 105
  unit tests; `tests/stable.rs` passes its 8 seam tests.
- `weir:test`: `tests::schema::usage_` (3) and `tests::schema::stable_`
  (6) pass among the command's 40 unit tests.

## OpenSpec

- `openspec instructions apply --change a-promotion-to-stable-refuses-a-changed-schema-version --json`:
  state `all_done`, each of the 11 tasks done.
- `openspec validate a-promotion-to-stable-refuses-a-changed-schema-version --strict`:
  the change is valid.

## Each requirement against the work

### stable-schema-versions

| requirement | where the work meets it | tests |
|---|---|---|
| Only the versions the stable release before carries are compared | `stable::versions` takes each root folder `v<N>` of the release's tree that holds a file, by `check::version_number`; `hold` compares no other entry | `stable_versions`: `a_version_that_only_beta_releases_carry`, `no_version_carried`, `a_file_beside_the_versions` |
| Each carried version keeps the stable release's folder | `hold` compares each file of a carried version byte for byte, giving `Added`, `Removed` or `Differs`, and one `Removed` with no file where the folder holds the version no longer | `stable_folder::each_kind_of_difference`, its six cases compared as text |
| The check passes exactly where each carried version is as the stable release held it | `hold` gives no change exactly where every carried version's files are equal | `stable_property::any_two_folders`, over generated folders, some built from the release's folder by edits |
| Each difference names its file in the terms of the schema | `Change`'s `Display`: `v<N>.<Name>` for an event, the shared definitions of version N, `v<N>/<path>` otherwise, each naming the release as given; ordered by version, then by the name each gives its file | `stable_names::differences_in_order` |
| The check gives each version it compared | `Stable.versions`, the carried versions' numbers, from the lowest | `stable_versions::the_versions_compared`, and `any_two_folders` holds `versions` too |
| The check reads the stable release from the repository that holds the schema's folder | `release::read_release`: `rev-parse --show-toplevel --show-prefix`, `rev-parse --verify --quiet --end-of-options <rev>^{commit}`, `ls-tree -r -z`, `cat-file --batch`, each at the root with `LC_ALL=C` and the seven redirecting variables removed | `tests/stable.rs`: `reads_a_schemas_folder_below_the_repositorys_root`, `reads_a_release_commit_off_the_main_branch`, `reads_an_annotated_tag`, `reads_a_commit_given_by_its_id`, `reads_when_gits_environment_names_another_repository` |
| A repository or a revision that cannot be read is named | `Failure::Repository` names the folder, the revision and git's words, on one line, with no change | `tests/stable.rs`: `names_a_folder_in_no_repository`, `names_a_revision_that_names_no_commit`, `names_a_revision_written_as_an_option`, the last also holding that no file is made |

### weir-command

| requirement | where the work meets it | tests |
|---|---|---|
| weir schema check --stable holds each carried version to the stable release before | `main.rs`'s `checked`: `check` with the outputs named, which reads and checks the schema, then `stable`; each line on standard error, exit 0 or 1 | `stable_carried_versions_as_the_stable_release_held_them`, `stable_a_carried_event_changed`, `stable_both_checks_fail`, `stable_a_schema_refused_with_stable` |
| A repository or a revision the stable check cannot read is named | `Failure::Repository` is one line and exits 2 | `stable_a_schema_in_no_repository`, `stable_a_revision_the_repository_does_not_hold` |
| The schema commands' usage (modified) | `--stable` is taken by `check` alone, needs a revision, and counts as a check named; `gen` falls to the unknown option's usage; the usage line of `weir schema check` names `--stable <revision>` | `usage_no_check_named`, `usage_the_stable_check_asked_of_gen`, `usage_the_stable_check_with_no_revision`; the earlier scenarios' tests pass unchanged |

## Claims

The work names `a-released-schema-version-never-changes@063543dc9215`,
accepted, and
`weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names`,
the design's decision, which Boom holds as proposed (`6b93f1dcdb5f`,
entry 4080) and which waits on a person's acceptance. D5's departure
from `each-process-a-tool-starts-goes-through-weir-residents-child-call@2bce19daa836`
is named in the design and among the decision's sources.

## Notes

- `reads_when_gits_environment_names_another_repository` sets `GIT_DIR`
  and `GIT_INDEX_FILE` for the whole test process. Each git run of the
  seam's own removes them, so the other tests read their own
  repositories, and the test passed in this run.
- A schema's folder that holds a carried `v<N>` as an empty folder on the
  disk gives one `Removed` change for each of the version's files, not
  one for the version whole. Either answer fails the check, as the
  requirement asks, and git keeps no empty folder, so a release checkout
  holds none.
