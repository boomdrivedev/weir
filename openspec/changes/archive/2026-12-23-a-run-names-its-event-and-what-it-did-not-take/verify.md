# Verification

The work at `14ea0ae6` holds the change. The checks pass, OpenSpec finds nothing open, and each requirement and scenario of the five delta specs is met. Nothing goes back to the apply stage.

## The checks

`sluice exec bolt/a-run-knows-its-news-and-says-what-it-left`, run once over `14ea0ae6` against the bolt at `98e8beb7`: exit 0, "passed: 38 tasks". They are the format, lint and tests of the affected crates, and `root:format`, `root:lint-shell`, `root:lint-toml`, `root:lint-yaml` and `root:openspec` among them. The run built none of the three release archives, which the pool builds at the merge.

## OpenSpec

- `openspec instructions apply --json`: state `all_done`, 12 of 12 tasks complete.
- `openspec validate --strict`: "Change 'a-run-names-its-event-and-what-it-did-not-take' is valid".

## The requirements

Each test named here passed in the run above.

### adapter-contract

| Requirement | Where | Tests |
|---|---|---|
| A run can be handed the number of its news | `Declaration::invocation`, `CAPTURE_NEWS` | `a_run_for_an_event_of_the_news`, `a_run_on_its_schedule`, `an_event_for_an_adapter_that_names_no_news` |
| A completion can list what the run did not take | `NotTaken`, `Completion::not_taken`, `read_completion` | `a_completion_that_lists_an_item_not_taken`, `one_item_not_taken_for_two_repositories`, `an_item_with_no_repository_and_no_version`, `a_completion_that_lists_none`, `a_written_completion_reads_back_the_same`, `a_host_of_the_last_published_reader` |
| A list of what was not taken out of its form is refused | `read_not_taken` | `a_list_out_of_its_form`, all seven forms |
| A declaration can name the store whose news runs its adapter | `Declaration::news` | `a_declaration_that_names_a_store`, `a_declaration_that_names_no_store`, `a_news_out_of_its_form`, `a_run_of_an_adapter_with_news` |

The copy in `src/tests/published/line.rs` is `line.rs` of `d9d6029e` without its `mod tests`: a diff of the two shows no other difference.

### capture-take

| Requirement | Where | Tests |
|---|---|---|
| An item not taken is reported apart from what failed | `take`, `Report::not_taken` | `a_run_that_took_nothing_and_says_why`, `a_failure_beside_an_item_not_taken`, `a_run_that_says_nothing_of_what_it_left` |
| The report is written and read as weir-report/2 | `REPORT_FORMAT`, `read_report` | `a_runs_report_written_and_read_back`, `another_format_is_refused_naming_it`, `a_report_lacking_a_field_is_refused_naming_it` |
| A report holds what came of its run, intake or import | `Report::to_json` | `a_runs_report_written_and_read_back`, `what_a_report_lacks_is_left_out` |

Outside `openspec/`, `weir-report/1` stands only in the test that refuses it.

### adapter-checks

| Requirement | Where | Tests |
|---|---|---|
| The adapter checks name an item not taken that lacks a part | `read_run` in `weir-pack/src/adapter.rs` | `an_item_not_taken_with_an_empty_part`, `an_item_not_taken_with_no_reason`, `a_run_that_says_what_it_left` |

### host-conformance

| Requirement | Where | Tests |
|---|---|---|
| A run step's report is compared for what the run did not take | `read_host_case`, `compare_report` | `a_host_that_drops_what_the_run_did_not_take`, `a_host_that_reports_it_as_a_failure`, `a_case_read`, `a_step_out_of_its_shape` (an intake and an import) |
| The pack's host cases cover a run that did not take an item | `pack/host/a-run-that-did-not-take-an-item` | `a_host_that_keeps_the_contract`, which names the case |
| The report a host prints is compared with the step's | `compare_report` | `a_refusal_with_another_reason`, `a_run_whose_cursor_is_kept_from_an_incomplete_run`, `no_report`, `a_host_that_prints_no_report` |

### weir-command

| Requirement | Where | Tests |
|---|---|---|
| The built-in adapters run the same whatever news they are handed | no code of either adapter reads `CAPTURE_NEWS` | `the_folder_drop_handed_a_number_of_news` |

## The design

The code follows decisions 1 to 5. The example host hands no number, as decision 5 says. It does not clear a `CAPTURE_NEWS` that it inherits, which the doc of `Invocation` asks of a host: no spec requires it of the example, and no adapter of the pack reads the variable, so it is no shortfall.

The two claim versions that the design names, `weir-conform-holds-a-host-through-one-seam@9f4893d26b3b` and `a-run-is-recorded-whole@55869f24267d`, wait on the person, as the design says. No task waits on them.
