# Verify

The verification of `a-rule-with-no-repository-runs-in-each-repository-that-takes-the-release`
on `change/a-rule-with-no-repository-runs-in-each-repository-that-takes-the-release`
at `aa60327c`, cut from `bolt/a-rule-runs-in-each-repository-that-takes-the-release`.

The work holds. The checks pass, OpenSpec validates the change, every
task is done and its check passes, and the work meets every requirement
and scenario of the change's three specs.

## The gate's checks

`sluice exec bolt/a-rule-runs-in-each-repository-that-takes-the-release`,
run once with no command: **passed, 27 tasks**. sluice read the bolt at
`d63eec2` and ran the checks that the repository names for the projects
that the branch touches: `root:format`, `root:lint-toml`,
`root:lint-yaml`, and the `format`, `lint` and `typecheck` tasks of
`weir`, `policy`, `capture`, `signals`, `delivery`, `kinds`, `adapters`
and `pack`, where each project has them. sluice recorded the 27 results
under their keys for `aa60327`. Every crate that reads
`Outcome::Launch` typechecks with its optional `repository`.

## OpenSpec

- `openspec validate a-rule-with-no-repository-runs-in-each-repository-that-takes-the-release --strict`:
  `Change '…' is valid`.
- `openspec instructions apply --change … --json`: `state: all_done`.
  All 7 tasks are ticked.

## Each task's check

Each task's check, run as the task names it, through
`devenv shell -- moon run …`:

| task | check | outcome |
|---|---|---|
| 1.1 | `policy:test-files -- tests::read_policy::` | pass, 15 tests |
| 1.2 | `policy:test-files -- tests::read_policy::` | pass, 15 tests |
| 1.3 | `policy:test-files -- tests::launch::` | pass, 4 tests |
| 1.4 | `policy:lint root:format root:lint-toml` | pass |
| 2.1 | `capture:test-files -- tests::policy::` | pass, 18 tests |
| 2.2 | `capture:lint` | pass |
| 3.1 | `signals:test-files -- tests::rules::a_signal_of_no_nature_with_no_rules_move` | pass, 1 test |

## The specs against the work

### policy

- **A policy is read whole and refused naming the field.**
  `read_outcome` reads `kind` with no `repository` as
  `Outcome::Launch { repository: None }`. It still refuses an empty
  `repository`, and a `repository` beside `person` or `drop`, each
  naming `rules[<n>].repository`. `to` and `repositories` are refused as
  fields the profile does not name, and `project.managers` as a fact's
  name of no sort, with no change of code. Each scenario has its test
  in `src/tests/read_policy.rs`:
  - C.9's policy read: `the_example_policy_is_read`, with
    `point-releases`' repository as `Some("~/Code/acme/web-app")`
  - a rule with two outcomes, a rule named twice, a rule name with an
    underscore, a drop with a priority, a launch with no priority and a
    window that is not five-field cron: their tests, unchanged
  - a launch with no repository: `a_launch_with_no_repository`, a
    launch of `update` that names no repository, at low priority
  - a repository out of its place: `a_repository_out_of_its_place`,
    one table of the empty `repository` and the `repository` beside
    `person`
  - a field the profile does not name: `a_field_the_profile_does_not_name`,
    one table of `level`, `repositories` and `to`, in that order
  - a match on a project's managers: `a_match_on_a_projects_managers`,
    naming `rules[0].when.fact`
  - a match of a form 123 does not name and a value spelled as a TOML
    date: `a_match_of_no_known_form_is_refused` and
    `a_value_spelled_as_a_toml_date`, unchanged
- **A launch runs in its repository or in each repository its release
  is offered to.** `Outcome::repositories(&self, stated: &Facts)` gives
  the named repository alone. For a launch that names none, it gives
  each text value of `offered_to` that is not empty, once each, in the
  order stated, and passes over a value that is no text. A person's turn
  and a drop give none. The fact's name is one constant, `OFFERED_TO`.
  The tests in `src/tests/launch.rs`:
  - `a_rule_that_names_its_repository`: one property test, whose
    `offered_to` is none, the scenario's `["acme/infra"]`, or any list
    of texts and numbers, for C.9's `point-releases`
  - `a_rule_that_names_no_repository`: `acme/web-app`, then
    `acme/infra`, from a list that names `acme/web-app` twice
  - `a_release_offered_to_no_repository`: one table of no `offered_to`,
    `""` and `3`
  - `a_persons_turn_and_a_drop_run_in_no_repository`: C.9's
    `a-clients-ask` and `stand-ups`

### capture-take

- **A launch that runs in no repository makes no move.** `rule_move`
  takes the capture's stated facts and gives `None` for a launch whose
  `repositories` are empty. It is called both as a capture lands and as
  it answers a wait. A rule's wait, and the drop of a waiting rule that
  holds at no time, are made as before. The take now makes the
  capture's own signal where the reading gives a rule as it lands
  (`matched`), not where it hands a move or a wait. So a capture with no
  own excerpt is its own signal, not unread, whether or not the move is
  made. A capture that answers a wait still has no own signal. The
  tests in `src/tests/policy.rs`, each at its scenario's taken-at time:
  - `a_release_offered_to_no_repository_as_it_lands`: not unread, its
    own signal, no move and no wait
  - `a_capture_with_no_excerpt_offered_to_no_repository`: not unread,
    the own signal `x 1.4.1` of no nature, no move and no wait
  - `a_release_offered_to_repositories_joins_its_rules_item`: `updates`'
    join at low priority, naming `updates-20261112T100500Z`
  - `a_rule_that_names_no_repository_waits`: `after-production`'s wait
    until `2026-12-17T09:00:00Z`, and no move
  - `a_wait_answered_for_a_release_offered_to_no_repository`: not
    unread, with no signal, no move and no wait

### inbox-signals

- **An own signal a rule made is its capture's title.** `InboxAt::take`
  no longer refuses an own signal of no nature with no rule's move. It
  still refuses a rule's move with no own signal, naming `signal`. Every
  other check of a rule's own signal stays. The tests in
  `src/tests/rules.rs`:
  - `a_rules_signal_whose_excerpt_is_not_the_title`: unchanged, refused
    naming `excerpt`
  - `a_signal_of_no_nature_with_no_rules_move`: the write holds
    `capture.rec` and `signals.rec`. After it, `meeting/file/standup#1`
    has no nature and no standing move, and the capture is not unread.

## Beside the specs

- The doc of `Outcome::Launch` holds the design's draft documentation:
  its table, its points and its example. `Outcome::repositories`,
  `take_offer`, `answer_wait`, `rule_move`, `Taken::rule_move`,
  `InboxAt::take` and `lib.rs` each name
  `a-releases-work-runs-in-each-repository-that-takes-it`.
  `Outcome::repositories` also names
  `weir-policy-alone-reads-the-facts-the-people-list-and-the-policy`.
- `tests/c9.toml`'s comment on `repository` says that a rule with none
  launches, for a release, in each repository it is offered to.
- The lines that the branch adds under `crates/` name no tool of the
  family and no source.
