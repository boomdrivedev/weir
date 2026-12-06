# Verify

The verify stage's report on
`change/weirs-deliveries-are-owed-past-each-readers-position` at
`cadc49e`, against this change. The whole checks pass, OpenSpec finds
every task done and the change valid, and the work meets every
requirement and scenario of the change's specs. The change archives.

## The whole checks

`devenv shell -- check-fast` (`moon run :#check-fast`) ran once, on the
branch as it stood, and exited 0: 77 tasks completed in 3 m 51 s. Every
task of the repository is tagged `check-fast`, so the run holds each
task of `check-static`, the gate's tag, too.

- 5 tasks were replayed from `.moon/cache/outputs`, because a run that
  passed on this host had the same inputs: each task of
  `schema-effect`. The other 72 ran.
- `delivery:format`, `delivery:lint`, `delivery:typecheck` and
  `delivery:test` passed. The unit tests: 54 passed,
  `tests::properties::an_earlier_feed_and_its_upgrade_answer_alike` and
  `tests::properties::a_let_go_keeps_each_position_and_the_last_number`
  among them. The recutils tests of `tests/recutils.rs`, which run
  `recfix --check`: 2 passed.
- `pack:format`, `pack:lint`, `pack:typecheck` and `pack:test` passed.
  The unit tests: 85 passed, each test of `tests::delivery_cases` among
  them.
- Each other crate's format, lint, typecheck and test passed.
- `root:specs` read the 46 specs strictly, and each passed.
  `root:changes` found 1 open change, valid under
  `openspec validate --strict`, archiving to specs that are valid.
  `root:changes-cases`: every case holds. `root:format`, each lint of
  the root, `root:hooks` and `root:toolchain` passed.

## OpenSpec

- `devenv shell -- openspec instructions apply --change
  weirs-deliveries-are-owed-past-each-readers-position --json` gives
  the state `all_done`: 23 tasks, each done.
- `devenv shell -- openspec validate
  weirs-deliveries-are-owed-past-each-readers-position --strict` gives
  "Change 'weirs-deliveries-are-owed-past-each-readers-position' is
  valid".

Each test that a task names passed in this run.

## The tasks against the work

| task | what holds it |
|---|---|
| 1.1 | `proptest = "1"` in the workspace's `[workspace.dependencies]`, `proptest.workspace = true` among `weir-delivery`'s dev-dependencies, and `Cargo.lock` holds it. |
| 2.1 | `Number` in `src/text.rs`; `Delivery::new` takes and `Delivery::number` gives it; `Confirmation` holds `number`; the formats are `weir-delivery/2` and `weir-confirmation/2`. The crate's doc and `Cargo.toml`'s description say a delivery is owed to each reader while it lies past that reader's position. |
| 2.2–2.5 | `src/rec.rs` and `src/json.rs` spell `number` directly after `key`. The refusal tables `a_line_out_of_its_format` and `a_field_missing_or_given_twice` hold each new refusal: none, `"4"`, `0`, `4.5`, `01`, `-1`, `+1`, `one` and `weir-confirmation/3`. |
| 2.6–2.7 | `Record::Earlier` holds `weir-delivery/1` and `weir-confirmation/1`, read in both spellings and spelled back as written: `the_statements_example_read` byte for byte, `an_earlier_delivery_spelled_in_recutils` through `recfix`. |
| 3.1 | `src/feed.rs`: `Feed::read` reads the records once into the first delivery under each key in number order, each position, the hand-overs by key and reader, the known names and the last number, and refuses two deliveries under one number and two keys, naming `number`. |
| 3.2–3.4 | `owed`, `confirm` and `hand` read the feed. `Owed` gives `readers`, `done`, `positions` and `last`; `Confirmed::Passed` and `Handed::Passed` give the position. |
| 3.5 | `past` in `src/owed.rs`, exported beside the other calls. |
| 3.6 | `let_go` in `src/kept.rs` keeps a confirmation only where it is its reader's position. `Store::add`'s doc says a store drops no record but those `let_go` leaves out. |
| 3.7 | `upgrade` in `src/kept.rs` gives `Feed::current`: each first earlier delivery numbered, each earlier position as one `weir-confirmation/2` in the place of the confirmation it is read from, and each record passed over left out. |
| 3.8 | `src/tests/properties.rs`: the two property tests. |
| 3.9 | `delivery:lint` passed. |
| 4.1 | `crates/weir-pack/src/delivery.rs`: `[call.past]`, `[call.let_go]`, `[position]`, `[past]` and `kept.rec`, each compared with the answer and naming each difference. |
| 4.2–4.3 | The 28 cases under `pack/delivery/` are in the current majors, but `an-earlier-feed-loses-nothing-owed`, whose `start.rec` holds the earlier majors. `a-confirmation-at-the-position` and `a-hand-over-at-the-position` expect `[position]`. The seven new cases cite the clauses the task names, and `THE_CASES` lists each with its call and what it expects. |
| 4.4 | `the_cases_named` checks the 28 cases against `THE_CASES`, each of the 23 things the requirement names against `THE_THINGS`, and that each clause of 100 to 107 is cited. |
| 4.5 | `a_store_implemented_outside_the_crate`, `a_store_that_drops_expired_deliveries` and `a_store_that_loses_known_names` run over the new majors. |
| 5.1 | `root:changes` passed. |

No doc, test or case of `weir-delivery`, of `weir-pack`'s delivery code
or of `pack/delivery/` names a tool of the family; the one module that
names them, `weir-pack`'s `tests/names.rs`, lists them to refuse them.

## The specs against the work

The three delta specs hold 28 requirements and 44 scenarios, and remove
2 requirements. Each scenario has a test of its name that passed in
this run, and each requirement has code that does what it says.

- `delivery-records`, 6 requirements, 11 scenarios: `tests::delivery`,
  `tests::rec`, `tests::json` and `tests/recutils.rs`.
- `delivery-calls`, 19 requirements, 27 scenarios: `tests::record`,
  `tests::owed`, `tests::confirm`, `tests::hand`, `tests::past`,
  `tests::let_go` and `tests::upgrade` of `weir-delivery`, and
  `a_store_implemented_outside_the_crate` of `weir-pack`. The two
  removed requirements' tests, `a_second_confirmation` and
  `a_hand_over_to_a_reader_that_has_confirmed`, give their places to
  `a_confirmation_at_or_before_the_position` and
  `a_hand_over_at_or_before_the_position`.
- `delivery-cases`, 3 requirements, 6 scenarios:
  `tests::delivery_cases` of `weir-pack`.

One reading the work takes, which no scenario settles: a second
`weir-delivery/2` under a held key is passed over by every call, as a
`weir-delivery/1` under a held key is, so its number counts neither
toward the feed's last number nor toward the refusal of a number held
twice (`deliveries_in_the_order_recorded` holds a second delivery under
`a` numbered 4, and the last number is 3). `record` never gives such a
record, since it returns the delivery that stands
(`a-second-record-under-a-held-key-returns-the-delivery-that-stands`),
so only a store that writes a record weir did not give holds one.
