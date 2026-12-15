# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. The crates are `crates/weir-policy` (the moon
project `policy`), `crates/weir-capture` (`capture`) and
`crates/weir-signals` (`signals`). A project's `test-files` task runs
`cargo test -p <crate>` with what follows `--`: a filter such as
`tests::read_policy::` runs the unit tests of `src/tests/`, each module
declared in `src/tests/mod.rs`. Each test is named for its scenario in
snake case. Each doc comment says its point or names the claims it
rests on, by the names design.md gives
(`a-code-comment-says-its-point-or-names-a-claim`). No code, doc or test
names a tool of the family or a source
(`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`): repositories, kinds and rules
are plain examples, such as `acme/web-app`, `update` and `updates`, and
a doc never names a claim whose name holds a tool's name, but says that
claim's point in plain words. Where a task's words differ from
design.md, design.md holds.

## 1. Where a rule's launch runs

- [x] 1.1 `Outcome::Launch`'s `repository` is `Option<String>`, none
  for a rule that launches, for a release, in each repository the
  release is offered to. `read_outcome` reads `kind` with no
  `repository` as that launch, and still refuses an empty `repository`
  and a `repository` beside `person` or `drop`, each naming
  `rules[<n>].repository` (design decision 1). In
  `src/tests/read_policy.rs`, `the_example_policy_is_read` holds
  `point-releases`' repository as `Some("~/Code/acme/web-app")`;
  `a_launch_with_no_repository` reads a rule of `kind = "update"`, no
  `repository` and `priority = "low"` as a launch of `update` that
  names no repository at low priority; and the refusals it held move to
  `a_repository_out_of_its_place`, one table of the empty `repository`
  and the `repository` beside `person`, each refused naming
  `rules[0].repository`. True when
  `devenv shell -- moon run policy:test-files -- tests::read_policy::`
  passes.
- [x] 1.2 A rule holds no `to` and no `repositories`, and a match names
  no `project.managers`, each refused as it is now, with no change of
  code (design decision 6). `a_field_the_profile_does_not_name` holds
  the cases `level = "patch"`, `repositories = "pinning"` and
  `to = "project.managers"`, refused naming `rules[0].level`,
  `rules[0].repositories` and `rules[0].to`, and
  `a_match_on_a_projects_managers` refuses a `when` of
  `{ fact = "project.managers", exists = true }` naming
  `rules[0].when.fact`. True when
  `devenv shell -- moon run policy:test-files -- tests::read_policy::`
  passes.
- [x] 1.3 `Outcome::repositories(&self, stated: &Facts) -> Vec<String>`
  gives where a launch runs for a capture's stated facts: the
  repository a launch names, alone, whatever the facts state; for a
  launch that names none, each text value of `offered_to` that is not
  empty, once each, in the order stated, a value that is no text passed
  over; and none for a person's turn or a drop (design decision 2). A
  new module, `src/tests/launch.rs`, declared in `src/tests/mod.rs`,
  holds `a_rule_that_names_its_repository`, one property test whose
  `offered_to` is generated, none or a list of texts and numbers, for
  C.9's `point-releases`; `a_rule_that_names_no_repository`;
  `a_release_offered_to_no_repository`, one table of no `offered_to`,
  `""` and `3`; and `a_persons_turn_and_a_drop_run_in_no_repository`,
  for C.9's `a-clients-ask` and `stand-ups`. True when
  `devenv shell -- moon run policy:test-files -- tests::launch::`
  passes.
- [x] 1.4 The doc of `Outcome::Launch` and its `repository` holds the
  draft documentation of design.md, its table, its points and its
  example, as the doc of `Match::Soak` holds a soak's, naming
  `a-releases-work-runs-in-each-repository-that-takes-it`; the doc of
  `Outcome::repositories` says its point and names that claim and
  `weir-policy-alone-reads-the-facts-the-people-list-and-the-policy`;
  `src/lib.rs`'s doc says the crate gives where a rule's launch runs;
  and the comment on `repository` in `tests/c9.toml` says a rule with
  none launches, for a release, in each repository it is offered to.
  True when
  `devenv shell -- moon run policy:lint root:format root:lint-toml`
  passes.

## 2. A launch that runs in no repository makes no move

- [x] 2.1 Where a rule the take reads holds now, as a capture lands or
  as it answers a wait, and its outcome is a launch whose
  `Outcome::repositories` of the capture's stated facts is empty, the
  take hands no move of it; a rule's wait, and the drop of a wait whose
  rule holds at no time, are handed as they are now (design decision
  3). A capture with no own excerpt is its own signal, not unread,
  where the reading gives a rule as it lands, whether or not its move is
  handed (design decision 4). `src/tests/policy.rs` holds
  `a_release_offered_to_no_repository_as_it_lands`,
  `a_capture_with_no_excerpt_offered_to_no_repository`,
  `a_release_offered_to_repositories_joins_its_rules_item`,
  `a_rule_that_names_no_repository_waits` and
  `a_wait_answered_for_a_release_offered_to_no_repository`, each with
  the policy, offer and taken-at time of its scenario in capture-take's
  "A launch that runs in no repository makes no move". True when
  `devenv shell -- moon run capture:test-files -- tests::policy::`
  passes.
- [ ] 2.2 The docs of `take_offer`, `rule_move` and `Taken::rule_move`
  say that a launch that runs in no repository for its capture makes no
  move, its signal standing unmoved, and name
  `a-releases-work-runs-in-each-repository-that-takes-it`. True when
  `devenv shell -- moon run capture:lint` passes.

## 3. The inbox takes a rule's own signal with no move

- [ ] 3.1 `weir-signals`' write of what a take gives it no longer
  refuses an own signal of no nature that comes with no rule's move;
  every other check of a rule's own signal stays (design decision 5).
  `src/tests/rules.rs`'s `a_signal_of_no_nature_with_no_rules_move`
  takes the capture titled `Daily stand-up`, not unread, with its own
  signal of no nature and no rule's move: the write holds its
  `capture.rec` and `signals.rec`, and after it the signal
  `meeting/file/standup#1` has no nature and no standing move, and the
  capture is not unread. True when
  `devenv shell -- moon run signals:test-files -- tests::rules::a_signal_of_no_nature_with_no_rules_move`
  passes.
