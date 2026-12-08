# Verify

The work on `change/weirs-delivery-crate-works-over-a-stores-events`
at a58eab62, cut from `bolt/weirs-deliveries-are-events-of-a-store`,
holds. Both layers of the repository's checks pass, OpenSpec's own
checks pass, and every requirement and scenario of the change's three
delta specs has a test named for it that passes and code that does
what it says. The change is archived.

## Checks

Each layer ran once, on the branch as it stands, as CLAUDE.md names it.

- `devenv shell -- moon run :#check-static`: **passes**, exit 0, 58
  tasks (42 replayed from cache). Among them `delivery:lint`,
  `pack:lint` and `adapters:lint`, the `cargo clippy` of each crate
  this change touches and of the crate that builds on `weir-pack`,
  and each one's format and typecheck.
- `devenv shell -- check-fast`: **passes**, exit 0, 81 tasks (42
  replayed from cache). Among them:
  - `delivery:test`: 58 unit tests and `tests/recutils.rs`'s 1, all
    passed.
  - `pack:test`: 89 tests, all passed.
  - `adapters:test`, `delivery:lint`, `pack:lint`, `adapters:lint`.
  - `root:specs`, `root:changes` and `root:changes-cases`: the specs
    read strictly and this change as it would archive.
  - `root:format`, `lint-shell`, `lint-nix`, `lint-yaml`, `lint-toml`,
    `lint-json`, `hooks` and `toolchain`.

OpenSpec:

- `openspec instructions apply --change weirs-delivery-crate-works-over-a-stores-events --json`:
  `state: all_done`, 13 of 13 tasks done.
- `openspec validate weirs-delivery-crate-works-over-a-stores-events --strict`:
  valid.

## Tasks

All 13 tasks of groups 1 and 2 are ticked, and each one's condition
holds: the tests and lints each names passed in the runs above.

- 1.1: `Event` with `Delivery`, `Handover`, `Confirmation` and `Known`,
  the delivery and the confirmation at `/3` with no number;
  `Numbered`; the calls over `&[Numbered]` and the answers of D4,
  `Position` among them; `Store::read` giving `Vec<Numbered>` and
  `Store::add(&[Event])`. No `upgrade`, `Earlier` or
  `src/tests/upgrade.rs` is left: the earlier majors appear only in
  the tests that they are refused. `delivery:test` passes.
- 1.2 to 1.8: each test the task names is in the module it names, and
  passed: `tests::rec` 6, `tests::json` 5, `tests::delivery` 5,
  `tests::pending` 13, `tests::read_after` 3, `tests::prune` 2,
  `tests::properties` 2.
- 1.9: `src/tests/properties.rs` walks `numbers.keys()`;
  `delivery:lint` passes.
- 2.1 to 2.3: `crates/weir-pack/src/delivery.rs` reads a case's events
  with no number and `[prune] keys`, maps each place to its store's
  number and back, fails a store whose numbers do not rise, and
  compares the events read back event by event. The 26 cases under
  `pack/delivery/` hold no number in an event; a number a case writes
  is a place or a position. `tests::delivery_cases`, 16 tests, passed.
- 2.4: `src/delivery.rs` passes `json::write` to `differences_said`
  itself; `pack:lint` and `adapters:lint` pass.

No doc, test or case names a tool of the family.

## Specs

Each scenario, and the test that holds it, all passing.

### delivery-calls

- *The calls are functions over the records their caller passes*: A
  call made twice, `tests::pending::a_call_made_twice`.
- *record returns the delivery to add*:
  `tests::record::a_delivery_recorded_for_two_readers`,
  `tests::record::deliveries_numbered_in_order`.
- *record holds a key once*: `tests::record::one_key_recorded_twice`.
- *pending gives every delivery a reader has not confirmed*:
  `tests::pending::deliveries_in_the_order_recorded`,
  `a_delivery_one_reader_has_confirmed`,
  `a_later_key_passes_the_earlier`.
- *confirm returns the confirmation to add*:
  `tests::confirm::a_reader_confirms_by_its_key`,
  `an_expired_delivery_confirmed`.
- *A reader confirms on receipt in the call that delivers to it*:
  `tests::deliver::a_reader_that_confirms_on_receipt`.
- *A deliverer's store is a seam of two calls*: weir-pack's
  `tests::delivery_cases::a_store_implemented_outside_the_crate`.
- *read_after gives a reader with storage the deliveries after its
  position*: `tests::read_after::a_read_after_a_position`,
  `a_read_after_a_position_for_every_reader`,
  `a_read_after_the_last_event`.
- *Every call counts each event at the number its store gives it*:
  `tests::pending::numbers_that_skip` (deliveries at 4 and 9, the
  confirmation at 11, the position at 4 and 9 pending);
  `tests::pending::a_number_given_twice`, which also refuses falling
  numbers and `Number::new(0)`, each naming `number`.
- *Every call reads the first delivery under a key*:
  `tests::pending::two_deliveries_under_one_key`.
- *A confirmation moves a position only to a delivery before it*:
  `tests::pending::a_confirmation_by_a_reader_the_delivery_does_not_name`,
  which also passes over a confirmation before its delivery.
- *pending gives each reader's position*:
  `tests::pending::a_position_given`.
- *prune names the done deliveries a deliverer's tables drop*:
  `tests::prune::a_prune_of_a_done_delivery`, which checks the events
  are unchanged, the position stays at 5, and the keys come in number
  order, each once.
- Over generated calls and numberings:
  `tests::properties::the_stores_numbers_change_no_answer` and
  `a_prune_names_only_done_deliveries`.
- The removed requirements have no test or code left: no last number
  in `Pending`, no events kept by `prune`, no `upgrade`, no earlier log
  read.

### delivery-records

- *A delivery's records are the four of C.8*:
  `tests::delivery::each_record_names_its_format`,
  `tests::json::a_deliverys_event_holds_no_number`.
- *The records are spelled in recutils*: `tests/recutils.rs`
  `four_records_spelled_and_read_back`, through `recfix`.
- *A record out of its format is refused*: `tests::rec::` holds A
  record of a format the crate does not read, A field the format does
  not name, A delivery of the current major with no number, A delivery
  that holds a number, and A record of an earlier major.
- *The records are spelled in JSON lines*:
  `tests::json::the_statements_example_read`,
  `a_log_of_the_current_majors_read`,
  `a_delivery_with_its_readers_left_out`.
- *Each event has its name in its tool's store*:
  `tests::delivery::the_four_names`.

### delivery-cases

weir-pack's `tests::delivery_cases::` holds each scenario under its
own name: A case that expects both records and a refusal, A case that
expects what its call never gives, The cases through a store of each
spelling, A store that drops expired deliveries (S25), A store that
loses known names, A store whose numbers do not rise, The cases named,
Every case through weir's crate, A misspelt call, A case that calls
read_after, A case through a store whose numbers skip (10, 20 and 30,
the last number read back as 3), and A prune case read (naming each
difference when the keys differ).
