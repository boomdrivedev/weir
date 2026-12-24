# Verify: weir-names-its-tree-in-its-version

The work on `change/weir-names-its-tree-in-its-version` at `d5d8ae103`,
against `bolt/weir-gives-every-build-its-tree` at `36a474c`. The checks pass
and the work meets every requirement and scenario.

## The checks

`sluice exec bolt/weir-gives-every-build-its-tree`, run whole once in the
place at `d5d8ae103`, with no command after it: **passed**, exit 0, in about
five minutes. `passed: 94 tasks`, and sluice recorded 94 results for
`d5d8ae1`. moon took `weir:dist-cases` from its cache, and sluice ran it
again in the same run, since it held no result for it: `dist.sh`'s answer
holds in each of 13 cases. No test failed, and none stood until its limit.

`git-tree:test` passed 24 tests, `weir:test` 1, and `command:test` 72 units
and 19 of the command as a program.

Left out, as they run only in the pool, `forge`: `weir:dist-x86_64-linux`,
`weir:dist-aarch64-linux` and `weir:dist-aarch64-darwin`. So no archive was
built here. 14 tests of other crates are ignored in these tasks, and none of
`git-tree`, `command` or `weir`.

## OpenSpec

- `openspec instructions apply --change <this change> --json`: 15 of 15
  tasks done.
- `openspec validate <this change> --strict`: valid.

## Requirements and scenarios

Each was held against the code and its test by reading both, and each test
named passed in the run above.

### `git-tree`

The tests are in `crates/weir-git-tree/src/tests/`.

| Requirement | Scenario | Held by |
|---|---|---|
| The tree id is git's id of the tracked files as they are on disk | A clean checkout | `tree_id_a_clean_checkout` |
| | Two commits of the same files | `tree_id_two_commits_of_the_same_files` |
| | A changed file | `tree_id_a_changed_file`, `tree_id_a_change_of_the_same_length_in_the_same_second` |
| | A deleted file | `tree_id_a_deleted_file` |
| | A folder below the root | `tree_id_a_folder_below_the_root` |
| | A new file and an ignored one, of the requirement's text | `tree_id_a_new_file_and_an_ignored_one` |
| Asking for the tree id writes nothing in the checkout | A checkout with a change | `asking_in_a_checkout_with_a_change` |
| | An environment of another checkout | `asking_in_an_environment_of_another_checkout` |
| A build takes the id it is given, else git's, else unknown | An id given | `chosen_an_id_given` |
| | An empty id given | `chosen_an_empty_id_given` |
| | No checkout | `chosen_with_no_checkout` |
| | Text that is no id | `chosen_of_text_that_is_no_id` |
| One call gives a build script all that its program names | A tool's build | `lines_of_a_tools_build`, with the name `TOOL`; `the_program_names_its_tree` for `WEIR` |
| The build script runs again at a commit and at an edit of the program's files alone | An edit of a document | `watched_an_edit_of_a_document` |
| | An edit of code | `watched_an_edit_of_code` |
| | A commit | `watched_a_move_of_head` |
| | No file that is missing | `watched_no_file_that_is_missing` |
| A flake's source gives the same id inside a Nix build | One id for one set of files | `one_id_for_one_set_of_files` |
| | A folder that is not there | `one_id_needs_a_folder` |
| A program's bytes hold no commit's id | A program built at a known commit | `a_programs_bytes_hold_no_commit` |
| The crate stands by itself | Its dependencies | `names_no_tool_and_no_package` |

### `weir-command`

The tests are in `crates/weir-command/src/tests/` and
`crates/weir/tests/version.rs`.

| Requirement | Scenario | Held by |
|---|---|---|
| weir names its installed version, its tree and its build | The version line | `the_program_names_its_tree` |
| | An installed weir | `version_of_an_installed_weir` |
| | A file that gives no version | `version_of_a_file_that_gives_none` |
| | The short flag | `version_either_flag` |
| The weir program alone holds its build's id | Who takes the crate | `the_program_alone_takes_the_tree` |
| | The library given an id | `version_the_library_given_an_id` |

The requirement that goes, "weir names its revision and its build, never a
version", has no code left: nothing outside `openspec/` names
`WEIR_REVISION` or `weir revision`.

### `command-archives`

`weir:dist-cases` holds each by the case in `crates/weir/dist-cases/`.

| Requirement | Scenario | Case |
|---|---|---|
| An archive of weir for each system | An x86_64 Linux archive | `an-x86_64-linux-archive` |
| | An arm64 Linux archive | `an-aarch64-linux-archive` |
| | A macOS archive | `an-aarch64-darwin-archive` |
| | A system it does not build | `a-system-it-does-not-build` |
| Each archive's binary names its tree and needs no library but its system's | A binary linked dynamically | `a-binary-linked-dynamically` |
| | A macOS binary that links outside the system | `a-macos-binary-that-links-outside-the-system` |
| | A binary that names no tree | `a-binary-that-names-no-tree` |
| | A binary built outside a checkout | `a-binary-whose-tree-is-unknown` |

## The time on the clock

The section "The gain, measured" of `design.md` holds the four medians and
the host's load, as task 6.1 asks. They were read there and not timed again.
