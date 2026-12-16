# Verify: weir-counts-a-client-of-no-version-older-than-every-version

The work on `change/weir-counts-a-client-of-no-version-older-than-every-version`
at `2aa5dc59`, against `bolt/weir-counts-a-versionless-client-as-oldest` at
`88c28414`, which is the branch's merge base. The work holds, and the
change is fit to archive.

## The checks

`sluice exec bolt/weir-counts-a-versionless-client-as-oldest`, run once in
the place at `2aa5dc59`, with no command after it: **passed**, 58 tasks
(48 replayed), their 10 new results recorded under their keys for
`2aa5dc5`. The bolt requires `#check-static` alone (`.config/sluice.toml`):
each affected project's format, lint and typecheck, and no test.

The tasks' own checks name unit tests that the gate does not run, so this
stage ran the two filters that task 5.3 names, the change's own test
modules, and no other suite or layer:

- `devenv shell -- moon run resident:test-files -- tests::version::`:
  **passed**, 13 tests, 0 failed.
- `devenv shell -- moon run resident:test-files -- tests::run::`:
  **passed**, 27 tests, 0 failed.

## OpenSpec

- `openspec instructions apply --change weir-counts-a-client-of-no-version-older-than-every-version --json`:
  state `all_done`, each of the 9 tasks (1.1, 1.2, 2.1, 3.1, 4.1, 4.2,
  5.1, 5.2, 5.3) done.
- `openspec validate weir-counts-a-client-of-no-version-older-than-every-version --strict`:
  `Change 'weir-counts-a-client-of-no-version-older-than-every-version' is valid`.

## Requirements and scenarios

All tests below are in `crates/weir-resident/src/tests/`.

### resident-versions

| Requirement | Scenario | Held by |
|---|---|---|
| A version orders by SemVer precedence | Numbers compared in order | `Version` wraps `semver::Version` and derives its order (`src/version.rs`); `version::order_numbers_compared_in_order` |
| | A bolt's prerelease | `version::order_a_bolts_prerelease`: newer than `0.30.2` and `…store.1`, older than `0.31.0`, written back as read |
| | Every pair of versions | The property `version::order_every_pair_of_versions` holds `Version`'s order to `Drawn::precedence`, a model of SemVer 2.0.0 written in the test, and the round trip of each draw |
| | No version against every version | `older` and `newer` compare `Option<&Version>` in `Option`'s order; the property `version::order_no_version_against_every_version` |
| | Texts that are no version | `Version::parse` gives none where `semver` refuses and where build metadata is there; `version::order_texts_that_are_no_version`, one table of the twelve texts and `0.52.0-rc.1` as a version older than `0.52.0`, with `u64` overflow, `0.51.9` and `0.53.0` beside them |
| The newest record is raised as a run starts and never lowered | A newer run raises the record | `run::start_a_newer_run_raises_the_record` |
| | A prerelease and its release | `run::start_a_prerelease_and_its_release` |
| | A run of no version | `Run::start` raises the record only where the run has a version; `run::start_a_run_of_no_version` holds no record file after the start |
| | Any order of runs | The property `run::start_any_order_of_runs` draws runs of `versions()` or of no version, refused exactly where older than the record or of no version while it is there |
| A tool older than the record starts no resident | An older run is refused | `version::admit`; `run::start_an_older_run_is_refused` |
| | A run of no version is refused | `Refused::Older { own: None, .. }` with design decision 3's words; `run::start_a_run_of_no_version_is_refused` compares the words, the one log line, and the state's files unchanged |
| | A prerelease after its release is refused | `run::start_a_prerelease_after_its_release_is_refused` |
| | A person removes the record | `run::start_a_person_removes_the_record` |
| A client newer than the resident asks to take over | A newer client | `version::reach` by design decision 3's table; `version::reach_a_newer_client` |
| | Other clients that take over | `version::reach_other_clients_that_take_over`, the three cases, `0.40.0` over a resident of no version with no record among them |
| | Clients that use the resident as it is | `version::reach_clients_that_use_the_resident_as_it_is`, the six cases |
| A client older than the record starts no resident | No resident answers a client of the newest version | `version::reach_no_resident_answers_a_client_of_the_newest_version` |
| | No resident answers an older client | `version::reach_no_resident_answers_an_older_client`, the words compared as text |
| | No resident answers a client of no version | `version::reach_no_resident_answers_a_client_of_no_version`: `Start` with no record, and the no-version words where `0.39.0` is recorded |
| A resident lets only a newer client take over | A newer client takes over | `Run::answer` against the newer of the run's version and the record its start read; `run::answer_a_newer_client_takes_over` |
| | A client of a version takes over from a resident of no version | `run::answer_a_client_of_a_version_takes_over_from_a_resident_of_no_version` |
| | Asks to take over that are refused | `run::answer_asks_to_take_over_that_are_refused`, `0.38.0` and `0.39.0`, words compared |
| | A client of no version asks to take over | `Refused::TakeOverByNoVersion`; `run::answer_a_client_of_no_version_asks_to_take_over`, of `0.39.0` and of no version |
| A resident refuses an end that an older client asks for | An older client asks a newer resident to end | `run::answer_an_older_client_asks_a_newer_resident_to_end` |
| | A client of no version asks to end | `Refused::EndByNoVersion`, tested before the order; `run::answer_a_client_of_no_version_asks_to_end`, of `0.39.0` and of no version |
| | Clients whose ask to end passes | `run::answer_clients_whose_ask_to_end_passes`, `0.39.0` and `0.40.0` of `0.39.0`, and `0.40.0` of no version |
| An older client never ends a newer resident | Every older client | The property `run::older_every_older_client`: `reach` gives `Use`, and both asks are refused, for each drawn client, newer resident and record |
| | Every client of no version | The property `run::older_every_client_of_no_version`, a resident of a version or none and any record or none, the record written after the start |

### resident-ends

| Requirement | Scenario | Held by |
|---|---|---|
| A resident writes one line before it ends | Each reason to end | `Why::Asked` holds a `Version`, and its line is `asked to end by <version>, pid <pid>` alone; `run::end_each_reason_to_end`, the take-over by `0.31.0-bolt.reads-its-store.2` among its cases |
| | One line for each run | `run::end_one_line_for_each_run` |

## Beside the tasks

- The workspace `Cargo.toml` takes `semver = "1"` with its comment, and
  `crates/weir-resident/Cargo.toml` takes it from the workspace;
  `Cargo.lock` adds `semver` to weir-resident's dependencies alone, 1.0.28
  being there already. `deny.toml` is unchanged.
- `Version` is `Clone`, `Eq`, `Ord` and `Hash`, no longer `Copy`.
  `Run::start` keeps `newest` as `recorded.max(own)`; since a run of a
  version raises the record or is refused, that is the run's own version,
  and none only for a run of no version, which starts where no record is
  there.
- `src/lib.rs`'s crate doc and the crate's `description` say the SemVer
  order, naming
  `a-tool-reads-its-version-from-the-package-that-installed-it`. No code,
  doc or test names a tool of the family: the bolt in each example is
  `reads-its-store`, and the tests' version of no version is `dev`.
- The branch holds the bolt's `88c28414` merged in (task 5.3), which
  lands `weir-resident-names-each-stores-build-by-its-tools-build`. The
  one file that both sides changed, the `description` of
  `crates/weir-resident/Cargo.toml`, names both "its tables named by its
  tool's build" and "a tool's versions compared by SemVer precedence".
  `src/version.rs`, `src/run.rs` and their tests are as this change wrote
  them, and they build and pass beside the bolt's own code and tests.
- The delta of `resident-versions` renames "A version is three release
  numbers" to "A version orders by SemVer precedence" before it modifies
  it; every scenario of both deltas has a test of its name, after its
  task's prefix.
