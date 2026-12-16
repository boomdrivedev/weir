# Verify

The verification of
`weir-schema-publish-names-the-index-digest-and-published-answers-json`
on
`change/weir-schema-publish-names-the-index-digest-and-published-answers-json`
at `c6269dda`, cut from `bolt/weir-schemas-only-grow-and-name-their-index`.

The work holds. The checks pass, OpenSpec validates the change, every
task is done and its check passes, and the work meets every requirement
and scenario of the change's three specs.

## The gate's checks

`sluice exec bolt/weir-schemas-only-grow-and-name-their-index`, run once
with no command, against `467eb1d` on the bolt: **passed, 19 tasks**.
These are the checks that the repository names for the projects that
the branch touches: the format, lint and typecheck of `branch`,
`schema` and `weir`, and of `attach` and `resident`, which build on
`weir-branch`, with `root:format`, `root:lint-licenses`,
`root:lint-toml` and `root:lint-yaml`. Each lint runs
`cargo clippy --all-targets`, so each crate's tests build and lint
clean. sluice recorded 19 results under their keys for `c6269dd`.

## OpenSpec

- `openspec validate weir-schema-publish-names-the-index-digest-and-published-answers-json --strict`:
  `Change 'weir-schema-publish-names-the-index-digest-and-published-answers-json' is valid`.
- `openspec instructions apply --change weir-schema-publish-names-the-index-digest-and-published-answers-json --json`:
  `state: all_done`, "All tracked tasks are complete." All 8 tasks are
  ticked.

## Each task's check

Each task's check, run as the task names it, through
`devenv shell -- moon run …`:

| task | check | outcome |
|---|---|---|
| 1.1 | `branch:test-files -- --test git a_writes_time_read_back` | pass, 1 test |
| 1.2 | `branch:test-files -- --test git a_commit_made_at_another_offset` | pass, 1 test |
| 2.1 | `schema:test-files -- --lib each_refusal_of_a_set_or_an_ask` | pass, 1 test |
| 2.2 | `schema:test-files -- --test sets publish_` | pass, 7 tests |
| 2.3 | `schema:test-files -- --test sets published_` | pass, 4 tests |
| 3.1 | `weir:test-files -- tests::schema::publish_` | pass, 4 tests |
| 3.2 | `weir:test-files -- tests::schema::published_` | pass, 7 tests |
| 3.3 | `weir:test-files -- tests::schema::set_commands_usage` | pass, 1 test |

## The specs against the work

### shared-branch-write

- **A tip gives its commit's time.** `Tip::time()` in
  `crates/weir-branch/src/keeper.rs` reads the commit with
  `git cat-file commit` through `commit_text`, the same read
  `Tip::message` now shares, takes the `committer` header from the
  headers before the first blank line, and `committer_date` parses the
  seconds and the `+hhmm`/`-hhmm` offset after the last `>` into an
  `OffsetDateTime` at that offset. A missing or unparsable header fails
  at `Step::Read`, naming the commit. The read makes no call to the
  remote.
  - *A write's time read back*: `a_writes_time_read_back` lands a write
    through a clock at `2026-12-15T10:00:00Z`, reads the branch, and
    asserts the tip's commit, its time, and that the stage's call count
    did not move.
  - *A commit made at another offset*: `a_commit_made_at_another_offset`
    makes a commit with `git commit-tree` dated
    `2026-12-15T11:00:00+01:00`, and asserts the time, its offset
    `+01:00`, and the instant `2026-12-15T10:00:00Z`.

### schema-sets

- **A publish is one commit whose tree is the set.** `what` in
  `crates/weir-schema/src/set.rs` writes
  `publish the schema set of <version> from the index <digest>`.
  *A set replaces the set before*: `publish_a_set_replaces_the_set_before`
  asserts the tree and that first line. *The first set of a branch*:
  `publish_the_first_set_of_a_branch`.
- **A set the branch already holds is written nothing.** `publish`
  compares `named(&message)` with `(ask.version, ask.index)` and the
  tip's files. *The same set again*: `publish_the_same_set_again`.
  *The same files as another version*:
  `publish_the_same_files_as_another_version`, which asserts the new
  first line.
- **A set or an ask that cannot be published is refused.** `checked`
  runs `one_word("index", ask.index)`, so a refusal names the field
  `index`. *A set that holds no version*, *A version that holds a space*
  and *An index digest that begins with a dash* are rows of
  `each_refusal_of_a_set_or_an_ask` in `src/tests/set_ask.rs`, with the
  empty index digest and one that holds a space.
- **A branch's head names its version, its index digest and its time.**
  `named` matches ` from the index ` alone, and `published` gives a
  `Publication` of `commit`, `version`, `index` and `at`, the last from
  `Tip::time()`, all read from the copy. *After a publish*:
  `published_after_a_publish` publishes through a clock at
  `2026-12-15T10:00:00Z` and asserts the whole `Publication`. *No
  branch*: `published_no_branch`. *A commit that no publish made*:
  `published_a_commit_that_no_publish_made`. *A commit that names an
  archive*: `published_a_commit_that_names_an_archive` asserts
  `BranchError::NotPublished` naming the commit and the archive's line.
  No code outside that test still writes or reads the archive's line.

### weir-command

- **weir schema publish commits a folder's set onto a branch.**
  `schema_publish` in `crates/weir/src/main.rs` takes `--index` in place
  of `--digest` and hands it to `PublishAsk.index`; the usage names
  `--index`. *A set published to beta*: `publish_a_set_published_to_beta`
  asserts the commit's first line
  `publish the schema set of v1.9.0 from the index sha256:ab12`. *The
  same set published again*: `publish_the_same_set_published_again`.
  *The digest under its old option*: a row of `set_commands_usage`,
  which asserts exit 2, the usage on standard error and nothing on
  standard output; standard error being exactly the usage shows the
  command stopped at its options, before any call to the remote.
- **weir schema published names the version a branch's head holds.**
  Without `--json` the command prints `publication.version` as before.
  *The version a branch holds*: `published_the_version_a_branch_holds`,
  landing the index's line. *A branch the remote lacks*:
  `published_a_branch_the_remote_lacks`. *A head that no publish made*:
  `published_a_head_that_no_publish_made`.
- **weir schema published --json answers with the head's index digest
  and its time.** `schema_published` counts `--json`, refuses it twice,
  and drops it from the options it parses; `publication_json` writes one
  `serde_json` object of `version`, `index`, `commit` and `at`, the time
  at UTC in RFC 3339, or the four as null. `serde_json` moves from the
  crate's dev-dependencies to its dependencies. *The answer of a
  branch*: `published_the_answer_of_a_branch` lands a commit dated
  `2026-12-15T10:00:00Z` and asserts one line, exactly the four keys,
  their values, an empty standard error and exit 0. *The answer for a
  branch the remote lacks*:
  `published_the_answer_for_a_branch_the_remote_lacks` asserts the four
  nulls and exit 0.
- **weir schema published --json writes no answer for a head that no
  publish made.** The `NotPublished` error takes the same arm with or
  without `--json`. *The answer for a head that no publish made*:
  `published_the_answer_for_a_head_that_no_publish_made` asserts empty
  standard output, the one line on standard error naming the commit,
  and exit 1.
- Design decision 8, `--json` refused where it is not taken: rows of
  `set_commands_usage` give it to `weir schema publish` and
  `weir schema compare`, and twice to `weir schema published`; each
  prints the usage and exits 2.

No line the change adds names a tool of the family
(`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`).
