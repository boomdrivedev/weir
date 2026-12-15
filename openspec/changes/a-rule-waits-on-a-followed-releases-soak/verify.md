# Verify: a-rule-waits-on-a-followed-releases-soak

This verify covers the work on `change/a-rule-waits-on-a-followed-releases-soak`,
at `411e0c94`, against `bolt/a-rule-tests-where-a-followed-release-runs`.
The checks pass, and OpenSpec finds the change done and valid. But the
work does not meet one requirement of `adapter-contract`. An offer's
soak start that is not an RFC 3339 date-time is taken and not refused.
So the change is not archived, and it goes back to its apply stage.

## The checks

`sluice exec bolt/a-rule-tests-where-a-followed-release-runs` ran one
time. 55 tasks passed, and their results are recorded under their keys
for `411e0c9`.

| task | outcome |
|---|---|
| `format`, `lint` and `typecheck` of each project that the change affects, `adapters`, `capture`, `policy` and `signals` among them | passed |
| `root:format`, `root:lint-licenses`, `root:lint-toml`, `root:lint-yaml` | passed |

These are the gate's `check-static` tasks. They run no test. The stage
ran each `test-files` check that a task names, as the task names it, and
each one passed:

| check | outcome |
|---|---|
| `policy:test-files -- tests::at_rest::` | 4 passed |
| `policy:test-files -- tests::matching::`, the property test among them | 15 passed |
| `policy:test-files -- tests::read_policy::a_soak` | 2 passed |
| `policy:test-files -- tests::reading::` | 13 passed |
| `policy:test-files -- tests::names::the_code_names_no_tool_of_the_family` | 1 passed |
| `capture:test-files -- line::tests::` | 26 passed |
| `capture:test-files -- capture::` | 4 and 7 (recutils) passed |
| `capture:test-files -- tests::policy::` | 13 passed |
| `capture:test-files -- tests::names::the_crates_whole_source_names_no_tool` | 1 passed |
| `signals:test-files -- tests::rules::` | 13 passed |

## OpenSpec

- `openspec instructions apply --change a-rule-waits-on-a-followed-releases-soak --json`:
  `state: all_done`, 18 of 18 tasks done.
- `openspec validate a-rule-waits-on-a-followed-releases-soak --strict`:
  `Change 'a-rule-waits-on-a-followed-releases-soak' is valid`.

## The specs against the work

### policy

| requirement | where it holds | scenario's test |
|---|---|---|
| A rule's match reads facts, the capture's age and its soaks alone | `Match::holds(facts, soaks, now)`. `older` reads the `event_at` fact, which no offer can state among its facts (`OWN_FIELDS`) | `tests::matching::`: `any_value_of_a_fact_holds_a_comparison`, `contains_evens_case`, `exists_false_on_a_fact_not_stated`, `older_than_a_span`, `an_empty_all_holds_and_an_empty_any_does_not` |
| Reading a policy gives the first rule whose match holds | `first` gives `Answer::Moves` or `Answer::Waits` and reads no rule after it | `tests::reading::a_rule_that_waits_stops_the_reading`, `a_rule_that_holds_at_no_time_is_passed_over`, and the earlier scenarios' tests |
| A capture as it lands is read by rules on stated facts alone | `for_capture` filters `names_a_read_fact`, and a soak names no read fact | `tests::reading::a_rule_on_a_soak_waits_as_a_capture_lands` |
| A soak holds once its soak time has passed since its start | `Match::Soak`: start plus span, `<= now` is `Now`, later is `At`, no start is `Never` | `a_soak_past_its_time`, `a_soak_not_yet_past_its_time`, `a_start_spelled_with_another_offset`, `an_installation_with_no_soak`, and the property test `a_soak_holds_exactly_from_its_start_plus_its_span` |
| A match answers when it holds | `all` takes the latest time, `any` the earliest, and `not` is `Now` only where its match is not `Now` | `two_soaks_under_all_wait_for_the_later`, `two_soaks_under_any_wait_for_the_earlier`, `a_fact_that_does_not_hold_ends_the_wait_of_an_all`, `the_captures_older_never_waits`, `not_around_a_soak_is_read_now` |
| A soak's form is read whole and refused naming the field | `read_match`, through `read_span` | `tests::read_policy::a_soak_read`, `a_soak_out_of_its_form` (both scenarios' cases) |
| A capture that answers a wait is read by its waiting rule alone | `for_wait` finds the rule by its name, and reads it over the stated and joined facts and the soaks, with no read fact | `the_waiting_rule_holds`, `the_waiting_rule_holds_at_no_time`, `a_rule_the_policy_no_longer_holds` |

### adapter-contract

| requirement | where it holds | scenario's test |
|---|---|---|
| An offer carries a key, a source and an event time | `offer_fields` reads `soaks` and `wait` as optional | the requirement's earlier tests in `line::tests` |
| An offer's soaks name each installation and its soak's start | **Not met in full: see the finding.** `Soaks::stated` refuses a value that is not an object, or an empty name, naming `soaks`, and a value that is not a text naming `soaks.<installation>` | `line::tests::an_offers_soaks_are_read`, `an_offers_soaks_out_of_their_form`: each scenario's case passes |
| An offer names the wait it answers | `read_wait`, `is_rule_name`, `SignalId::parse`, and the `excerpt` refusal | `an_offers_wait_is_read`, `an_offers_wait_out_of_its_form`, `an_offer_that_answers_a_wait_with_an_own_excerpt` |

### capture-take

| requirement | where it holds | scenario's test |
|---|---|---|
| Take given a policy reads it in the capture's write | `take_offer` hands `Answer::Waits` as `rule_wait` on `<key>#1`, with no move | `tests::policy::a_release_whose_soak_has_not_passed_waits`, and the earlier scenarios' tests |
| A capture a rule matches as it lands is its own signal | `rules_own_signal` is made where a rule moves or waits, and the capture is then not unread | `a_capture_a_rule_waits_on_as_it_lands` |
| A capture's soaks are kept at rest one field per installation | `Capture::to_rec` writes `soak` after `unread` (and after the wait), before `fact`. `Soaks::from_fields` reads the canonical form only | `tests::recutils::capture::soaks_at_rest_in_their_names_order` (with `recfix`), `capture::tests::a_soak_field_out_of_shape_refuses_the_record`, `tests::at_rest::` |
| A capture that answers a wait is read by its rule alone | `answer_wait`: a `Now` move, an `At` wait or a `Never` drop with its reason. The capture has no own signal and is not unread. Its record names `wait_rule` and `wait_signal` | `the_soak_a_signal_waited_on_has_passed`, `a_new_soak_has_not_passed`, `the_soak_a_signal_waited_on_ended`, `a_wait_on_a_rule_the_policy_no_longer_holds`, `a_capture_that_answers_a_wait_names_it_at_rest` |

### inbox-signals

| requirement | where it holds | scenario's test |
|---|---|---|
| The inbox keeps no rule's wait | `InboxAt::take` refuses `rule_wait` naming `wait`, `capture.wait` naming `wait_signal`, and a move of any signal but `<key>#1` naming `signal`, before it forms a write | `tests::rules::a_capture_given_with_a_rules_wait`, `a_capture_that_answers_a_wait`, `a_rules_move_of_another_captures_signal` |

No added code or test names `millpond`, `flume`, `sounding`, `crew`,
`headwater`, `eddy`, `Boomdrive` or `swancloud`. These are the names that
`weirs-code-names-no-tool-of-the-family-and-no-source` rules out.

## The finding

The requirement "An offer's soaks name each installation and its soak's
start" says: each value is "an RFC 3339 date-time with its offset", and
"a start that is no such time" refuses the offer naming
`soaks.<installation>`. Design decision 9 and task 1.2 say that a soak's
start is read by the parse that reads the capture's event time.

The work does not do this. `Soaks::stated` reads a start through
`instant` (`crates/weir-policy/src/soak.rs:20`), which is jiff's
`Timestamp` parse. jiff takes the wider Temporal and ISO 8601 grammar.
The offer's `event_at` is read by `read_event_at`
(`crates/weir-capture/src/line.rs:421`), which uses `time`'s strict
`Rfc3339`. The stage ran `weir_capture::read_line` outside the tree on
the same text, once as a soak's start and once as `event_at`:

| text | as `soaks.production` | as `event_at` |
|---|---|---|
| `2026-12-14T09:00Z` | taken, soak from `2026-12-14T09:00:00Z` | refused, `event_at` |
| `2026-12-14T09:00:00+0500` | taken, soak from `2026-12-14T04:00:00Z` | refused, `event_at` |
| `20261214T090000Z` | taken, soak from `2026-12-14T09:00:00Z` | refused, `event_at` |
| `2026-12-14T09:00:00Z[UTC]` | taken, soak from `2026-12-14T09:00:00Z` | refused, `event_at` |
| `2026-12-14T09:00:60Z` | taken, soak from `2026-12-14T09:00:59Z` | refused, `event_at` |

Each of these texts is no RFC 3339 date-time, but the offer is taken and
is not refused naming `soaks.production`. The last one is also read as a
different instant than the one it spells. The scenario's cases pass only
because they do not include such a text.

The apply stage must make the read of a soak's start refuse what the
read of an offer's `event_at` refuses, with one parse for both. It must
also add these texts, or texts like them, to
`an_offers_soaks_out_of_their_form`, each refused naming
`soaks.production`.
