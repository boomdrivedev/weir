# Verify

The verify stage of `weir-resident-keeps-each-residents-version-and-writes-why-it-ends`,
on `change/weir-resident-keeps-each-residents-version-and-writes-why-it-ends`
at `393926a7`, cut from `bolt/weir-resident-keeps-the-newest-and-says-why-it-ends`,
2026-12-12.

Verdict: the checks pass, every task is done, the change validates, and
the work meets every requirement and scenario of its two specs. The
change is ready to archive.

## Checks

`sluice exec bolt/weir-resident-keeps-the-newest-and-says-why-it-ends`,
run once: **passed, 54 tasks**, recorded under `393926a`. The tasks are
`format`, `lint` and `typecheck` of each of the 17 crate projects
(adapters, attach, bounded, branch, cadence, capture, delivery, engine,
instance, kinds, pack, policy, resident, schema, sign, signals, weir),
and `root:format`, `root:lint-yaml` and `root:lint-toml`.

## OpenSpec

- `openspec instructions apply --change weir-resident-keeps-each-residents-version-and-writes-why-it-ends --json`:
  `state: all_done`, all 10 tasks (1.1 to 1.4, 2.1 to 2.6) done.
- `openspec validate weir-resident-keeps-each-residents-version-and-writes-why-it-ends --strict`:
  the change is valid.

## Tasks

Each task's own check, run as the task names it
(`devenv shell -- moon run resident:test-files -- <filter>`), passed:

| Task | Check | Tests |
|---|---|---|
| 1.1 | `tests::version::order_` | 3 passed |
| 1.2 | `tests::version::record_` | 2 passed |
| 1.3 | `tests::version::reach_` | 4 passed |
| 1.4 | `resident:lint`, `resident:format` | passed in the checks above |
| 2.1 | `tests::run::start_` | 8 passed |
| 2.2 | `tests::run::end_` | 3 passed |
| 2.3 | `tests::run::last_run_` | 4 passed |
| 2.4 | `tests::run::answer_` | 4 passed |
| 2.5 | `tests::run::older_` | 1 passed |
| 2.6 | `resident:lint`, `resident:format`, `tests::names::` | passed; 2 passed |

`Cargo.toml` takes `proptest` from the workspace among the
dev-dependencies, with its comment, and its `description` names the
newest version that has run and the line of why a resident ends.
`src/lib.rs` exports `version` and `run`, and its crate doc lists both
among the skeleton's parts with their claims and says that the socket
stays each tool's.

## Requirements

### resident-versions

| Requirement | Where it holds | Scenarios and their tests |
|---|---|---|
| A version is three release numbers | `Version::parse`, `older`, `newer` in `src/version.rs` | Numbers compared in order: `order_numbers_compared_in_order`. Every pair of versions: `order_every_pair_of_versions`. Texts that are no version: `order_texts_that_are_no_version`, each of the spec's seven texts |
| The newest record is raised as a run starts and never lowered | `Newest::raise`, through `write_whole` (a temporary file in `resident/`, renamed over the record); `Run::start` step 3 | A newer run raises the record: `start_a_newer_run_raises_the_record`. A run of no version: `start_a_run_of_no_version`. Any order of runs: `start_any_order_of_runs` |
| A tool older than the record starts no resident | `version::admit`, `Refused::Older`; `Run::start` step 1 writes `starts no resident:` and changes no file | An older run is refused: `start_an_older_run_is_refused`, which also compares the state folder's files before and after. A person removes the record: `start_a_person_removes_the_record` |
| A record that does not read refuses the start | `Newest::read`, `fields`, `Refused::Unread` (`...; remove it to start a resident`) | Each record that does not read: `start_each_record_that_does_not_read`, one case each for no field, a first field not `format`, `weir-newest/2`, no `version`, `version: dev` |
| A client newer than the resident asks to take over | `reach` with a resident's answer | A newer client: `reach_a_newer_client`. Clients that use the resident as it is: `reach_clients_that_use_the_resident_as_it_is`, the spec's five cases |
| A client older than the record starts no resident | `reach` with no answer, through `admit` | No resident answers a client of the newest version: `reach_no_resident_answers_a_client_of_the_newest_version`. No resident answers an older client: `reach_no_resident_answers_an_older_client` |
| A resident lets only a newer client take over | `Run::answer`, `Ask::TakeOver` | A newer client takes over: `answer_a_newer_client_takes_over`. Asks to take over that are refused: `answer_asks_to_take_over_that_are_refused` |
| A resident refuses an end that an older client asks for | `Run::answer`, `Ask::End`, against the newer of the run's version and the record | An older client asks a newer resident to end: `answer_an_older_client_asks_a_newer_resident_to_end`. Clients whose ask to end passes: `answer_clients_whose_ask_to_end_passes` |
| An older client never ends a newer resident | `reach` and `Run::answer` together | Every older client: `older_every_older_client`, with any record not newer than the resident, or none |

`Run::answer` checks a take-over against the run's version alone. It
meets "not older than the record" because a run that starts either is
refused, where the record is newer, or raises the record to its own
version, so a client newer than the run is not older than the record;
the method's doc says so.

### resident-ends

| Requirement | Where it holds | Scenarios and their tests |
|---|---|---|
| A resident writes one line before it ends | `Run::end` writes `ends: <why>`, then removes `resident/run`; `Why`'s `Display` | Each reason to end: `end_each_reason_to_end`, the spec's six cases. One line for each run: `end_one_line_for_each_run` |
| Each line of the log starts with its time and the resident's name | `write_line` and `utc` in `src/run.rs`: one `write_all` and a `flush`, line breaks in the name and the words as spaces | A line's form: `end_a_lines_form`, on a paused clock at `2026-12-12T05:53:31.250Z` |
| A run is marked while it runs | `Mark::bytes`, `version::folder`, `Run::start` step 4 | The mark of a run that runs: `start_the_mark_of_a_run_that_runs`. A state folder that is gone: `start_a_state_folder_that_is_gone`, which checks that no folder was made |
| A start says that the last run ended with no line | `Mark::read` and `Mark`'s `Display`; `Run::start` step 2 | A run that was killed: `last_run_a_run_that_was_killed`. A run that wrote its line: `last_run_a_run_that_wrote_its_line`. A mark that does not read: `last_run_a_mark_that_does_not_read`, and the table `last_run_marks_that_do_not_read` |

## Boom

The design's decisions are proposed as
`weir-resident-keeps-a-residents-version-and-its-run-in-the-tools-state-folder`
(`d94c1eeb8724`), still proposed. It rests on
`an-older-client-never-ends-a-newer-resident@354bd512a4c9` and
`a-resident-writes-why-it-ends@7a87b4533fd9`, both accepted. Its
acceptance is the person's in Boom, and the archive does not wait on it.
