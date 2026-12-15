# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. The crates are `crates/weir-policy` (the moon
project `policy`), `crates/weir-capture` (`capture`), `crates/weir-signals`
(`signals`) and `crates/weir-adapters` (`adapters`). A project's
`test-files` task runs `cargo test -p <crate>` with what follows `--`: a
filter such as `tests::matching::` runs the unit tests of `src/tests/`,
each module declared in `src/tests/mod.rs`, and `--test recutils <filter>`
runs the named tests of the crate's `tests/recutils` target. A task's
check builds only its own crate, so a crate later in the order may not
build until its own tasks are done. Each test is named for its scenario
in snake case. Each doc comment says its point or names the claims it
rests on, by the names design.md gives
(`a-code-comment-says-its-point-or-names-a-claim`). No code, doc or test
names a tool of the family or a source
(`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`): installations, rules and keys
are plain examples, such as `production`, `after-production` and
`release/x/1.4.1`, and a doc never names a claim whose name holds a
tool's name, but says that claim's point in plain words. Where a task's
words differ from design.md, design.md holds.

## 1. The soaks of a capture

- [x] 1.1 `crates/weir-policy/Cargo.toml` takes `proptest.workspace =
  true` among its `[dev-dependencies]`, as `weir-kinds` and
  `weir-delivery` do (design decision 10). True when
  `devenv shell -- moon run policy:typecheck root:lint-toml` passes.
- [x] 1.2 weir-policy holds `Soaks`, a capture's soaks: each
  installation's name, a text that is not empty, with the instant its
  soak started, in the order of the names. `Soaks::stated` reads an
  offer's `soaks` object, each start read by the parse that reads the
  capture's event time, refusing a value that is not such an object or
  names an installation with no name naming `soaks`, and a start that is
  no RFC 3339 date-time with its offset naming `soaks.<installation>`.
  At rest each soak is one field, `<start> <installation>`, the start in
  RFC 3339 in UTC and the name as a JSON string; `Soaks::from_fields`
  refuses a field of another shape naming `soak` (design decisions 1, 2
  and 9). `Soaks` serializes as the object it reads. The crate exports
  `Soaks`, and gives the spelling of a rule's name that `read_rule`
  checks as one public function. `src/tests/at_rest.rs` holds
  `soaks_at_rest_in_their_names_order` and `a_soak_field_out_of_shape`,
  with the fields of capture-take's scenarios. True when
  `devenv shell -- moon run policy:test-files -- tests::at_rest::`
  passes.

## 2. A match answers when it holds

- [x] 2.1 `Match` gains `Soak { installation, soak_time }`, and
  `Holds` answers `Now`, `At(<instant>)` or `Never`.
  `Match::holds(facts, soaks, now)` answers as design decisions 3 and 4
  say: a soak at its start plus its span, that time included, and at no
  time with no start; a fact's test and the capture's `older` now or at
  no time; `all`, `any` and `not` as the policy spec's requirement "A
  match answers when it holds" says. The capture's `older` reads the
  `event_at` fact against `now`, and `Stated::age` goes. `Stated`
  holds the capture's soaks, and the readings hand their `now` and those
  soaks to the match.
  `names_a_read_fact` finds no read fact in a soak.
  `src/tests/matching.rs` gives its tests the new arguments, and holds
  `a_soak_past_its_time`, `a_soak_not_yet_past_its_time`,
  `a_start_spelled_with_another_offset`, `an_installation_with_no_soak`,
  `two_soaks_under_all_wait_for_the_later`,
  `two_soaks_under_any_wait_for_the_earlier`,
  `a_fact_that_does_not_hold_ends_the_wait_of_an_all`,
  `the_captures_older_never_waits` and `not_around_a_soak_is_read_now`,
  each with the facts, soaks and times of its scenario. True when
  `devenv shell -- moon run policy:test-files -- tests::matching::`
  passes.
- [x] 2.2 `src/tests/matching.rs` holds one property test,
  `a_soak_holds_exactly_from_its_start_plus_its_span`, that generates a
  start, an offset to spell it with, a span and the time given, and
  finds that a soak over the spelled start holds now exactly where the
  time given is at or after the start plus the span, and holds at that
  instant otherwise (`a-rule-over-every-input-is-one-property-test`,
  design decision 10). True when
  `devenv shell -- moon run policy:test-files -- tests::matching::a_soak_holds_exactly_from_its_start_plus_its_span`
  passes.
- [x] 2.3 `read_match` reads a table of exactly `installation` and
  `soak_time` as a soak, through `Span::parse`, refusing an
  `installation` that is not a text or is empty naming
  `<at>.installation`, a `soak_time` that is not a span naming
  `<at>.soak_time`, and a table of one of the two keys without the
  other, or of a third key, naming `<at>`. `NOT_A_MATCH`'s words name
  the soak's form (design decision 3). `src/tests/read_policy.rs` holds
  `a_soak_read`, and `a_soak_out_of_its_form`, one table whose cases are
  the policy spec's scenarios "A soak out of its form" and "A soak out
  of its form under any". True when
  `devenv shell -- moon run policy:test-files -- tests::read_policy::a_soak`
  passes.

## 3. The readings answer a rule that moves or waits

- [x] 3.1 `Policy::for_signal` and `Policy::for_capture` give an
  `Answer`: the first rule, in the
  policy's order, whose match holds now, as a rule that moves, or at a
  later time, as a rule that waits until that instant; no rule after it
  is read (design decision 5). `src/tests/reading.rs` gives its tests
  the new forms, and holds `a_rule_that_waits_stops_the_reading`,
  `a_rule_that_holds_at_no_time_is_passed_over` and
  `a_rule_on_a_soak_waits_as_a_capture_lands`. True when
  `devenv shell -- moon run policy:test-files -- tests::reading::`
  passes.
- [x] 3.2 `Policy::for_wait(rule, capture, people, now)` reads the one
  rule of that name over the capture's stated facts, the facts joined
  from them and its soaks, with no read fact, and gives the rule with
  its `Holds`, or none where the policy holds no rule of that name
  (design decision 6). `src/tests/reading.rs` holds
  `the_waiting_rule_holds`, `the_waiting_rule_holds_at_no_time` and
  `a_rule_the_policy_no_longer_holds`. True when
  `devenv shell -- moon run policy:test-files -- tests::reading::`
  passes.
- [x] 3.3 The doc of `Match::Soak` is design.md's draft documentation of
  a soak: what it holds, its keys, when it holds, that a rule is read
  when its capture is taken and waits until the time it holds at, that a
  rule that waits stops the reading, an installation with no soak,
  several soaks under `all` and `any`, a soak under `not`, and its
  example rules. The docs of `Holds`, `Answer`, `Match::holds`,
  `Policy::for_wait` and `Soaks` say their point and name
  `a-soak-names-an-installation-and-a-duration-in-timber-and-weir`;
  those of `Holds`, `Answer`, `Match::holds` and `Policy::for_wait` say
  in plain words that weir answers the instant a rule holds at and reads
  no clock after the take, and that the capture's host keeps the wait
  and offers the capture again once it is due, naming the rule, which
  alone reads it. `src/lib.rs`'s crate doc
  and `src/reading.rs`'s module doc name a capture's soaks beside its
  facts and age. True when
  `devenv shell -- moon run policy:lint policy:format` passes.
- [x] 3.4 No file of weir-policy names a tool of the family, the
  changed modules among them. True when
  `devenv shell -- moon run policy:test-files -- tests::names::the_code_names_no_tool_of_the_family`
  passes.

## 4. The take hands a wait and reads the answer to one

- [x] 4.1 `Offer` gains `soaks`, read through `Soaks::stated` and left
  out of a line where it is empty, and `wait`, the rule and the signal
  that waits, `<key>#<n>` with its key by the key rule and `<n>` a whole
  number from 1, its rule spelled by weir-policy's function, left out of
  a line where there is none. A `wait` that is not an object is refused
  naming `wait`, its parts naming `wait.rule` and `wait.signal`, and an
  offer that names a wait and holds an own excerpt naming `excerpt`
  (design decision 6). `take.rs` hands `Stated` the offer's soaks.
  `line.rs`'s tests hold `an_offers_soaks_are_read`,
  `an_offers_soaks_out_of_their_form`, `an_offers_wait_is_read`,
  `an_offers_wait_out_of_its_form` and
  `an_offer_that_answers_a_wait_with_an_own_excerpt`, each table with
  the cases of its scenario, and `lines_are_written_as_the_host_reads_them`
  writes and reads back an offer with soaks and a wait. True when
  `devenv shell -- moon run capture:test-files -- line::tests::`
  passes.
- [x] 4.2 `Capture` gains its soaks and the wait it answers, none for a
  capture that answers none. Its record writes `wait_rule` and
  `wait_signal`, after `unread`, then one `soak` field for each soak,
  before its facts, and reads them back, refusing a `soak` field out of
  shape naming `soak` and a `wait_signal` that is no signal naming
  `wait_signal` (design decisions 2 and 7). An import's capture holds
  no soaks and no wait. `capture.rs`'s tests hold
  `a_soak_field_out_of_shape_refuses_the_record`, and the recutils
  target's `capture.rs` holds `soaks_at_rest_in_their_names_order`,
  whose record passes `recfix` and reads back with its soaks, and
  `a_capture_that_answers_a_wait_names_it_at_rest`. Each test that
  builds a `Capture` gives it no soaks and no wait. True when
  `devenv shell -- moon run capture:test-files -- capture::`
  passes.
- [x] 4.3 `Taken` gains `rule_wait`, a rule's wait: the rule, the
  signal and the instant, in RFC 3339 in UTC. `RuleMove` gains the
  signal it moves. A capture whose reading answers a rule that waits is
  handed with its own signal, its excerpt's or a rule's own signal of
  its title, not unread, with the wait on `<key>#1` and no move; a rule
  that moves moves `<key>#1` (design decision 7). `src/tests/policy.rs`
  gives its moves their signal, and holds
  `a_release_whose_soak_has_not_passed_waits` and
  `a_capture_a_rule_waits_on_as_it_lands`. True when
  `devenv shell -- moon run capture:test-files -- tests::policy::`
  passes.
- [x] 4.4 A capture whose offer names a wait is handed with no own
  signal, not unread, its record naming the wait. A take given a policy
  reads the named rule alone through `Policy::for_wait` at the taken-at
  time: where it holds now, its move of the waiting signal, a join into
  its item named for the taken-at time or its drop; where it holds
  later, its new wait on the waiting signal; where it holds at no time,
  its drop of the waiting signal with the reason
  `` the wait ended: `<rule>` no longer holds on `<key>` ``; where the
  policy holds no rule of that name, or the take has none, no move and
  no wait (design decision 7). `src/tests/policy.rs` holds
  `the_soak_a_signal_waited_on_has_passed`,
  `a_new_soak_has_not_passed`, `the_soak_a_signal_waited_on_ended` and
  `a_wait_on_a_rule_the_policy_no_longer_holds`, each with the policy,
  offer and taken-at time of its scenario. True when
  `devenv shell -- moon run capture:test-files -- tests::policy::`
  passes.
- [x] 4.5 The docs of `Taken::rule_wait`, `RuleWait`, `RuleMove`'s
  signal, `Offer`'s `soaks` and `wait`, and `Capture`'s soaks and wait
  say their point and name
  `a-soak-names-an-installation-and-a-duration-in-timber-and-weir`;
  those of a wait say in plain words that the take hands the instant
  the rule holds at, that the capture's host keeps the wait in its own
  store and offers the capture again once it is due, naming the rule and
  the signal that waits, and that only that rule reads it, with no clock
  read after the take. `take_offer`'s doc names a rule that waits and a
  capture that answers a wait. True when
  `devenv shell -- moon run capture:lint capture:format` passes.
- [x] 4.6 No file of weir-capture names a tool of the family, the
  changed modules among them. True when
  `devenv shell -- moon run capture:test-files -- tests::names::the_crates_whole_source_names_no_tool`
  passes.
- [x] 4.7 A soak's start and an offer's `event_at` are read by one
  parse, weir-policy's public `instant`, which takes an RFC 3339
  date-time with its offset alone, as `time`'s `Rfc3339` reads it, and
  never jiff's wider ISO 8601 grammar; the `older` of a match reads the
  `event_at` fact by it too, and `read_event_at` calls it (design
  decision 9). `an_offers_soaks_out_of_their_form` holds the starts
  `2026-12-14T09:00Z`, `2026-12-14T09:00:00+0500`, `20261214T090000Z`,
  `2026-12-14T09:00:00Z[UTC]` and `2026-12-14T09:00:60Z`, each refused
  naming `soaks.production`. True when
  `devenv shell -- moon run capture:test-files -- line::tests::an_offers_soaks_out_of_their_form`
  passes.

## 5. The inbox keeps no wait

- [x] 5.1 Each `Taken`, `Capture` and `RuleMove` that `weir-signals`
  builds, in `import.rs`, `src/tests/` and `tests/recutils/`, gives no
  wait, no soaks and, for a move, the signal `<key>#1`. True when
  `devenv shell -- moon run signals:typecheck` passes.
- [x] 5.2 `InboxAt::take` refuses a capture handed with a rule's wait,
  naming `wait`, a capture that answers a wait, naming `wait_signal`,
  and a rule's move of any signal but `<key>#1`, naming `signal`, and
  writes nothing for it (design decision 8); its doc names
  `a-soak-names-an-installation-and-a-duration-in-timber-and-weir` and
  says in plain words that each tool's own store keeps a rule's wait, so
  the inbox's layout keeps none. `src/tests/rules.rs` holds
  `a_capture_given_with_a_rules_wait`, `a_capture_that_answers_a_wait`
  and `a_rules_move_of_another_captures_signal`. True when
  `devenv shell -- moon run signals:test-files -- tests::rules::`
  passes.

## 6. The adapters

- [x] 6.1 The offer that `weir-adapters`' folder adapter builds in
  `folder.rs` states no soaks and names no wait. True when
  `devenv shell -- moon run adapters:typecheck` passes.

## Workflow follow-up

- Archive the change with `openspec archive`, so that
  `openspec/specs/policy`, `adapter-contract`, `capture-take` and
  `inbox-signals` hold its requirements.
