# Verify

Read at `747ba2f1` on 2026-12-24. The checks pass and the work meets the specs, so the change can be archived.

## The checks

`sluice exec bolt/every-tool-reads-a-condition-and-a-time-in-one-form`, run once with no command, exits 0: 71 tasks pass, all 71 replayed from passing runs that sluice had recorded for this head. `policy:test` (96 tests), `capture:test`, `policy:lint`, `capture:lint`, `root:format`, `root:lint-licenses` and `root:openspec` are among them.

sluice left out the three `weir:dist-*` tasks, which run only in the pool `forge`. This run says nothing of them.

## OpenSpec

- `openspec instructions apply --json`: `all_done`, 10 of 10 tasks.
- `openspec validate --strict`: valid.
- `root:openspec`: the change archives to specs that pass.

## The requirements

Read against the code and the tests, which passed in the run above. Each requirement and scenario of the three specs is met.

| Spec | Requirement | Held by |
|---|---|---|
| `policy` | A condition names each fact as its key | `tests::condition`: `a_daily_stand_up`, `a_small_version_one_day_after_it_reached_production`, `a_clients_ask_or_an_executives`, `several_keys_hold_together` |
| `policy` | No condition is read in another form | `tests::refusals`: `a_condition_under_when`, `a_condition_out_of_its_form_in_a_rule`, `a_word_of_a_condition_is_read_as_no_fact` |
| `policy` | A refusal of a condition says what to write in its place | `tests::refusals`: `a_condition_out_of_its_form_in_a_rule`, which holds each refusal word for word and reads what it says to write |
| `policy` | An age and a soak are read in an inbox's rules alone | `tests::refusals`: `an_age_and_a_soak_outside_an_inboxes_rule`; `tests::condition`: `conditions_on_an_event_and_on_words` |
| `policy` | A policy is read whole and refused naming the field | `tests::read_policy`, one test for each scenario |
| `policy` | A rule's match reads facts, the capture's age and its soaks alone | `tests::matching`: `any_value_of_a_fact_holds_a_comparison`, `contains_evens_case`, `exists_false_on_a_fact_not_stated`, `older_than_a_span`, `an_empty_all_holds_and_an_empty_any_does_not` |
| `policy` | Reading a policy gives the first rule whose match holds | `tests::reading`, one test for each scenario |
| `policy` | A capture as it lands is read by rules on stated facts alone | `tests::reading`: `a_rule_on_a_read_fact_is_passed_over_as_a_capture_lands`, `a_rule_on_a_speakers_joined_fact_is_passed_over`, `a_rule_on_a_soak_waits_as_a_capture_lands` |
| `policy` | A match answers when it holds | `tests::matching`: `two_soaks_under_all_wait_for_the_later`, `two_soaks_under_any_wait_for_the_earlier`, `a_fact_that_does_not_hold_ends_the_wait_of_an_all`, `the_captures_older_never_waits`, `not_around_a_soak_is_read_now` |
| `policy` | A soak's form is read whole and refused naming the field | `tests::read_policy`: `a_soak_read`, `a_soak_out_of_its_form`; `tests::matching`: `a_soak_beside_a_fact`, `an_installation_with_no_soak_time_is_a_fact` |
| `facts` | Each fact's name has one sort | `tests::facts`: `a_stated_fact_under_a_word_of_a_condition`, `a_stated_installation_is_not_under_a_word_of_a_condition`; `tests::at_rest`: `a_recorded_fact_under_a_word_of_a_condition`; `weir-capture`'s `an_offer_that_states_a_word_of_a_condition` |
| `capture-take` | A launch that runs in no repository makes no move | `weir-capture`'s `tests::policy`, one test for each scenario |

`read_match`, `NOT_A_MATCH` and `Rule::when` are gone. In the crates, a rule's old form stands only in the tests that refuse it. The other `when` keys are the guards of statechart kinds, which the design leaves out.
