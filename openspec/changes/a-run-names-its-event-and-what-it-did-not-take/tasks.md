# Tasks

One agent works these in order, reading this change (proposal, design, specs). A test named for a scenario holds the scenario of that name. A project's `test-files` task passes what follows `--` to `cargo test -p <crate>`, so `-- <name>` runs the tests whose path holds `<name>`. A check passes only where it ran at least one test. Each build and test counts in sluice, as CLAUDE.md's Checks section says. Each doc that rests on a claim names it. No doc or test names a tool (`weirs-code-names-no-tool-of-the-family-and-no-source`, `weirs-test-code-names-no-tool-either`).

## 1. The call names the event

- [ ] 1.1 In `crates/weir-capture/src/declaration.rs`, add `CAPTURE_NEWS`, the third argument `news: Option<u64>` of `Declaration::invocation` and the field `Invocation::news` (design, decisions 1 and 2), with the docs of the module, of both types and of `Declaration::news` saying what a host hands and when it hands none, and the crate's doc in `src/lib.rs` naming the event. Pass none in `crates/weir/examples/pack-host/main.rs` and in the tests that stand. Add the tests `a_run_for_an_event_of_the_news`, `a_run_on_its_schedule` and `an_event_for_an_adapter_that_names_no_news`; `a_run_of_an_adapter_with_news` holds its scenario with no number. True when `devenv shell -- moon run capture:test-files -- declaration::tests` passes.
- [ ] 1.2 Add `the_folder_drop_handed_a_number_of_news` to `crates/weir/tests/cli/capture.rs`: the program run over one folder with `CAPTURE_NEWS` as `4190` and without it prints the same lines and exits 0. True when `devenv shell -- moon run weir:test-files -- the_folder_drop_handed_a_number_of_news` passes.

## 2. The completion lists what the run did not take

- [ ] 2.1 In `crates/weir-capture/src/line.rs`, add `NotTaken` and `Completion::not_taken`, read and written as design decision 3 says, with `NotTaken` exported from `src/lib.rs` and its doc saying that what could not be read is a failure. Give an empty list where the crate's tests that stand build a completion. Add the tests `a_completion_that_lists_a_version_not_taken`, `one_version_not_taken_for_two_repositories`, `a_completion_that_lists_none`, `a_written_completion_reads_back_the_same` and `a_list_out_of_its_form`, the last as one table. True when `devenv shell -- moon run capture:test-files -- line::tests` passes.
- [ ] 2.2 The built-in adapters list nothing as not taken: give an empty list where `crates/weir-adapters/src/folder.rs`, with its tests, and `crates/weir-adapters/src/meeting.rs` build a completion, so both print the lines that they printed. True when `devenv shell -- moon run adapters:test-files -- folder::tests` passes.
- [ ] 2.3 In `crates/weir-pack/src/adapter.rs`, name an empty `version`, `repository` or `why` of an entry of `not_taken` as a breach of 9, beside the check of `failed`. Add to `src/tests/adapter_checks.rs` the tests `a_version_not_taken_with_an_empty_part`, `a_version_not_taken_with_no_reason` and `a_run_that_says_what_it_left`. True when `devenv shell -- moon run pack:test-files -- tests::adapter_checks` passes.

## 3. The report holds it

- [ ] 3.1 In `crates/weir-capture/src/take.rs`, add `Report::not_taken`, copied from the completion by `take`, written after `failed` and required by `read_report`, and make `REPORT_FORMAT` `weir-report/2` (design, decision 4). The docs of `take.rs`, `src/lib.rs` and `src/tests/report.rs` name the new format. In `src/tests/report.rs`, the tests that stand hold the new format and the list, `another_format_is_refused_naming_it` refuses `weir-report/1`, `a_report_lacking_a_field_is_refused_naming_it` covers `not_taken` and an entry with no `why`, and `what_a_report_lacks_is_left_out` holds the empty list written. True when `devenv shell -- moon run capture:test-files -- tests::report` passes.
- [ ] 3.2 Add to `crates/weir-capture/src/tests/take.rs` the tests `a_run_that_took_nothing_and_says_why`, `a_failure_beside_a_version_not_taken` and `a_run_that_says_nothing_of_what_it_left`, and hold the list in `the_report_serializes_to_json`. True when `devenv shell -- moon run capture:test-files -- tests::take` passes.

## 4. The pack holds a host to it

- [ ] 4.1 In `crates/weir-pack/src/host.rs`, read `[[step.not_taken]]` of a run step into `ExpectedRun::not_taken`, none where it is left out, and refuse it for an intake or an import as a run's alone (design, decision 5). In `src/tests/host_cases.rs`, `a_case_read` holds a step that names one and a step that names none, and `a_step_out_of_its_shape` holds the refusal. True when `devenv shell -- moon run pack:test-files -- tests::host_cases` passes.
- [ ] 4.2 In `crates/weir-pack/src/compare.rs`, compare what was not taken, and take the format in the words of a report that does not read from `REPORT_FORMAT`; the module's doc names `weir-report/2`. Add to `src/tests/compare.rs` the tests `a_host_that_drops_what_the_run_did_not_take` and `a_host_that_reports_it_as_a_failure`, and move `no_report` to the new format. True when `devenv shell -- moon run pack:test-files -- tests::compare` passes.
- [ ] 4.3 In `crates/weir`, name `weir-report/2` in `src/conform.rs`, `src/tests/conform.rs`, `examples/pack-host/main.rs` and the recording host of `tests/cli/conform.rs`, and give an empty list where `tests/cli/capture.rs` builds a completion. True when `devenv shell -- moon run weir:test-files -- each_step_is_one_of_three_invocations_with_the_cases_flags` passes.
- [ ] 4.4 Add the case `pack/host/a-run-that-did-not-take-a-version`, with `case.toml`, `adapter.sh`, `lines.jsonl` and `tip/`, citing 9 and 23 (design, decision 5), and add its name to `NAMED` in `crates/weir/tests/cli/conform.rs`. True when `devenv shell -- moon run weir:test-files -- a_host_that_keeps_the_contract` passes.

## Workflow follow-up

- Archive the change with `openspec archive`, so that the five specs hold its requirements.
