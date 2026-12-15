# Verify: a-rule-waits-on-a-followed-releases-soak

This verify covers the work on `change/a-rule-waits-on-a-followed-releases-soak`,
at `0f77ef38`, against `bolt/a-rule-tests-where-a-followed-release-runs`.
The checks pass, OpenSpec finds the change done and valid, and the work
meets each requirement and scenario of the change's specs. The change is
archived.

## The checks

`sluice exec bolt/a-rule-tests-where-a-followed-release-runs` ran one
time, over the checks the worktree's changes affect since `d752920` on
the bolt. 55 tasks passed (1 replayed), and their results are recorded
under their keys for `0f77ef3`.

| task | outcome |
|---|---|
| `format`, `lint` and `typecheck` of each project that the change affects, `adapters`, `capture`, `policy` and `signals` among them | passed |
| `root:format`, `root:lint-licenses`, `root:lint-toml`, `root:lint-yaml` | passed |

These are the gate's `check-static` tasks, which hold the `typecheck`,
`lint` and `format` checks of tasks 1.1, 3.3, 4.5, 5.1 and 6.1. They run
no test. The stage ran each `test-files` check that a task names, as the
task names it, and each one passed:

| check | task | outcome |
|---|---|---|
| `policy:test-files -- tests::at_rest::` | 1.2 | 4 passed |
| `policy:test-files -- tests::matching::` | 2.1 | 15 passed |
| `policy:test-files -- tests::matching::a_soak_holds_exactly_from_its_start_plus_its_span` | 2.2 | 1 passed |
| `policy:test-files -- tests::read_policy::a_soak` | 2.3 | 2 passed |
| `policy:test-files -- tests::reading::` | 3.1, 3.2 | 13 passed |
| `policy:test-files -- tests::names::the_code_names_no_tool_of_the_family` | 3.4 | 1 passed |
| `capture:test-files -- line::tests::` | 4.1 | 26 passed |
| `capture:test-files -- capture::` | 4.2 | 4, and 7 of the recutils target, passed |
| `capture:test-files -- tests::policy::` | 4.3, 4.4 | 13 passed |
| `capture:test-files -- tests::names::the_crates_whole_source_names_no_tool` | 4.6 | 1 passed |
| `capture:test-files -- line::tests::an_offers_soaks_out_of_their_form` | 4.7 | 1 passed |
| `signals:test-files -- tests::rules::` | 5.2 | 13 passed |

## OpenSpec

- `openspec instructions apply --change a-rule-waits-on-a-followed-releases-soak --json`:
  `state: all_done`, 19 of 19 tasks done.
- `openspec validate a-rule-waits-on-a-followed-releases-soak --strict`:
  `Change 'a-rule-waits-on-a-followed-releases-soak' is valid`.

## The specs against the work

### policy

| requirement | where it holds | scenario's test |
|---|---|---|
| A rule's match reads facts, the capture's age and its soaks alone | `Match::holds(facts, soaks, now)`. `older` reads the `event_at` fact by `instant`, strictly past its span | `tests::matching::`: `any_value_of_a_fact_holds_a_comparison`, `contains_evens_case`, `exists_false_on_a_fact_not_stated`, `older_than_a_span`, `an_empty_all_holds_and_an_empty_any_does_not` |
| Reading a policy gives the first rule whose match holds | `first` gives `Answer::Moves` on `Holds::Now` or `Answer::Waits` on `Holds::At`, passes over `Holds::Never`, and reads no rule after the one it gives | `tests::reading::`: `the_first_rule_in_order`, `no_rule_matches`, `a_facts_own_priority_is_matched_like_any_other`, `a_speaker_two_persons_name_matches_no_rule`, `a_rule_that_waits_stops_the_reading`, `a_rule_that_holds_at_no_time_is_passed_over` |
| A capture as it lands is read by rules on stated facts alone | `for_capture` passes over each rule that `names_a_read_fact`, and a soak names no read fact | `a_rule_on_a_read_fact_is_passed_over_as_a_capture_lands`, `a_rule_on_a_speakers_joined_fact_is_passed_over`, `a_rule_on_a_soak_waits_as_a_capture_lands` |
| A soak holds once its soak time has passed since its start | `Match::Soak`: the start plus the span, at or before `now` is `Now`, later is `At`, and no start is `Never` | `a_soak_past_its_time`, `a_soak_not_yet_past_its_time`, `a_start_spelled_with_another_offset`, `an_installation_with_no_soak`, and the property test `a_soak_holds_exactly_from_its_start_plus_its_span` |
| A match answers when it holds | `all` is `Never` where a part is, else the latest `At`; `any` is `Now` where a part is, else the earliest `At`, or `Never`; `not` is `Now` only where its match is not `Now` | `two_soaks_under_all_wait_for_the_later`, `two_soaks_under_any_wait_for_the_earlier`, `a_fact_that_does_not_hold_ends_the_wait_of_an_all`, `the_captures_older_never_waits`, `not_around_a_soak_is_read_now` |
| A soak's form is read whole and refused naming the field | `read_match`, through `Span::parse` | `tests::read_policy::a_soak_read`; `a_soak_out_of_its_form`, one table of the cases of "A soak out of its form" and "A soak out of its form under any" |
| A capture that answers a wait is read by its waiting rule alone | `for_wait` finds the rule by its name and reads it alone over the stated and joined facts and the soaks, with no read fact; none where the policy holds no rule of that name | `the_waiting_rule_holds`, `the_waiting_rule_holds_at_no_time`, `a_rule_the_policy_no_longer_holds` |

### adapter-contract

| requirement | where it holds | scenario's test |
|---|---|---|
| An offer carries a key, a source and an event time | `offer_fields` reads `soaks` and `wait` as optional. `read_event_at` reads `event_at` by `weir_policy::instant` | `a_missing_required_field_refuses_the_offer`, `an_event_time_without_its_offset_refuses_the_offer`, `the_event_time_is_kept_as_offered`, `an_offers_facts_are_read`, and the test of a fact C.9 does not spell (`facts.says`) |
| An offer's soaks name each installation and its soak's start | `Soaks::stated` refuses a value that is not an object, or an empty name, naming `soaks`, and a start that is not a text, or that `instant` does not read, naming `soaks.<installation>`. `instant` reads through `time`'s strict `Rfc3339` alone, the parse of `event_at` too, so a time with no seconds, an offset with no colon, a basic date, a bracketed zone and a leap second off the end of a UTC day are each refused | `line::tests::an_offers_soaks_are_read`; `an_offers_soaks_out_of_their_form`, which holds each case of the scenario and the starts `2026-12-14T09:00Z`, `2026-12-14T09:00:00+0500`, `20261214T090000Z`, `2026-12-14T09:00:00Z[UTC]` and `2026-12-14T09:00:60Z`, each refused naming `soaks.production` |
| An offer names the wait it answers | `read_wait`: `is_rule_name` for `wait.rule`, `SignalId::parse` for `wait.signal`; an own excerpt with a wait is refused naming `excerpt` | `an_offers_wait_is_read`, `an_offers_wait_out_of_its_form`, `an_offer_that_answers_a_wait_with_an_own_excerpt` |

### capture-take

| requirement | where it holds | scenario's test |
|---|---|---|
| Take given a policy reads it in the capture's write | `take_offer` hands `Answer::Moves` as `rule_move` of `<key>#1`, and `Answer::Waits` as `rule_wait` on `<key>#1`, with no move | `tests::policy::a_patch_release_joins_its_rules_item`, `a_signal_no_rule_matches_stays_unmoved`, `a_take_given_no_policy`, `a_release_whose_soak_has_not_passed_waits` |
| A capture a rule matches as it lands is its own signal | `rules_own_signal` is made where a rule moves or waits and the capture answers no wait, and the capture is then not unread | `a_stand_up_dropped_as_it_lands`, `a_capture_with_no_title_is_its_own_signal_by_its_key`, `a_rule_on_a_read_fact_charges_a_reader`, `a_capture_a_rule_waits_on_as_it_lands` |
| A capture's soaks are kept at rest one field per installation | `Capture::to_rec` writes the `soak` fields after `unread` and the wait, before the facts, in the names' order; `Soaks::from_fields` reads the canonical form alone and refuses another naming `soak` | `tests::recutils::capture::soaks_at_rest_in_their_names_order` (with `recfix`), `tests::at_rest::soaks_at_rest_in_their_names_order`, `tests::at_rest::a_soak_field_out_of_shape`, `capture::tests::a_soak_field_out_of_shape_refuses_the_record` |
| A capture that answers a wait is read by its rule alone | `answer_wait`: `Now` is the rule's move of the signal that waits, `At` its new wait on it, `Never` its drop with the reason `` the wait ended: `<rule>` no longer holds on `<key>` ``, and no rule of that name is no move and no wait. The capture has no own signal and is not unread, and its record names `wait_rule` and `wait_signal` | `the_soak_a_signal_waited_on_has_passed`, `a_new_soak_has_not_passed`, `the_soak_a_signal_waited_on_ended`, `a_wait_on_a_rule_the_policy_no_longer_holds`, `tests::recutils::capture::a_capture_that_answers_a_wait_names_it_at_rest` |

### inbox-signals

| requirement | where it holds | scenario's test |
|---|---|---|
| The inbox keeps no rule's wait | `InboxAt::take` refuses a `rule_wait` naming `wait`, a `capture.wait` naming `wait_signal`, and a move of any signal but `<key>#1` naming `signal`, before it forms a write | `tests::rules::a_capture_given_with_a_rules_wait`, `a_capture_that_answers_a_wait`, `a_rules_move_of_another_captures_signal` |

The `names` tests of weir-policy and weir-capture pass, so no file of
either crate names a tool of the family
(`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`).

## Archive

`openspec archive a-rule-waits-on-a-followed-releases-soak --yes`
applies the change's specs to `openspec/specs/policy`,
`adapter-contract`, `capture-take` and `inbox-signals`, which is the
tasks' workflow follow-up.
