# Verify

The work on `change/weirs-delivery-crate-works-over-a-stores-events`
at 64db96f8, cut from `bolt/weirs-deliveries-are-events-of-a-store` at
d30fa654, does not hold yet: both layers of the repository's checks
fail, each on one clippy lint. OpenSpec's own checks pass, and every
requirement and scenario of the change's three delta specs has a test
named for it and code that does what it says. The change is not
archived. It goes back to its code stage.

## Checks

Each layer ran once, on the branch as it stands, as CLAUDE.md names it.

- `devenv shell -- moon run :#check-static`: **fails**, exit 1, at
  `adapters:lint`, which runs `cargo clippy` over `weir-pack`:

  ```
  error: redundant closure
     --> crates/weir-pack/src/delivery.rs:649:9
  649 |         |event| json::write(event),
      |         ^^^^^^^^^^^^^^^^^^^^^^^^^^ help: replace the closure with the function itself: `json::write`
  = note: `-D clippy::redundant-closure` implied by `-D warnings`
  error: could not compile `weir-pack` (lib) due to 1 previous error
  ```

  `pack:lint` lints the same crate, and was still running when moon
  stopped.

- `devenv shell -- check-fast`: **fails**, exit 1, at `delivery:lint`,
  which runs `cargo clippy` over `weir-delivery`'s tests:

  ```
  error: you seem to want to iterate on a map's keys
     --> crates/weir-delivery/src/tests/properties.rs:316:25
  316 |         for (key, _) in &numbers {
      |                         ^^^^^^^^
  = note: `-D clippy::for-kv-map` implied by `-D warnings`
  help: use the corresponding method
  316 +         for key in numbers.keys() {
  error: could not compile `weir-delivery` (lib test) due to 1 previous error
  ```

moon stops a run at its first failed task, so the tasks still running
then reached no verdict: among them `delivery:test` and `pack:test`,
which printed no test result. No test failed in either run. The tests this change's tasks name have
no passing run here, since the checks run once and are not run again
by this stage.

- `openspec instructions apply --change weirs-delivery-crate-works-over-a-stores-events --json`:
  `state: all_done`, 11 of 11 tasks done.
- `openspec validate weirs-delivery-crate-works-over-a-stores-events --strict`:
  valid.

## Tasks

All 11 tasks of groups 1 and 2 are ticked. Each one's condition is a
moon test task that passes, and none has a passing run in the checks
above. What each task asks of the tree is there:

- 1.1: `Event` with `Delivery`, `Handover`, `Confirmation` and `Known`,
  the delivery and the confirmation at `/3` with no number;
  `Numbered`; `Log::read` over numbered events (`src/log.rs`); the
  answers of D4, `Position` among them; `Store::read` giving
  `Vec<Numbered>` and `Store::add(&[Event])`. No `upgrade`, `Earlier`
  or `src/tests/upgrade.rs` is left. The crate's doc, each module's
  doc and the `Cargo.toml` description say the events and the store's
  numbers.
- 1.2 to 1.8: each test the task names is in the module it names
  (listed under Specs below).
- 2.1: `crates/weir-pack/src/delivery.rs` reads a case's events with no
  number and `[prune] keys`, maps each place to its store's number and
  back (`Places`), fails a store whose numbers do not rise
  (`not_rising`, naming `number`), and compares the events read back
  event by event.
- 2.2: 26 cases under `pack/delivery/`. None holds a `number` field, an
  earlier major or a `kept.rec`. `a-number-after-a-prune`,
  `deliveries-numbered-in-order` and
  `an-earlier-log-loses-nothing-pending` are gone,
  `a-prune-of-a-done-delivery` replaces `a-prune-keeps-each-position`,
  and `a-later-delivery-under-a-held-key-is-passed-over` is added.
- 2.3: the four stores (a list, recutils, JSON lines, numbers that skip
  by 10) and the three faulty ones (drops expired deliveries, loses
  known names, numbers every event 1) are in
  `src/tests/delivery_cases.rs`.

No doc, test or case names a tool of the family. The word `livestore`
appears only inside the claim name
`every-tools-records-for-a-drive-are-its-livestore-store`.

## Specs

Each scenario, and the test that holds it. Each test's body was read
against its scenario, and the code it calls against the requirement.

### delivery-calls

- *The calls are functions over the records their caller passes*: A
  call made twice, `tests::pending::a_call_made_twice`.
- *record returns the delivery to add*: A delivery recorded for two
  readers, `tests::record::a_delivery_recorded_for_two_readers`;
  Deliveries numbered in order, `tests::record::deliveries_numbered_in_order`
  (4, 9, then 12 as its store numbers it).
- *record holds a key once*: One key recorded twice (S24),
  `tests::record::one_key_recorded_twice`.
- *pending gives every delivery a reader has not confirmed*: Deliveries
  in the order recorded, `tests::pending::deliveries_in_the_order_recorded`;
  A delivery one reader has confirmed,
  `tests::pending::a_delivery_one_reader_has_confirmed`; A later key
  passes the earlier, `tests::pending::a_later_key_passes_the_earlier`.
- *confirm returns the confirmation to add*: A reader confirms by its
  key, `tests::confirm::a_reader_confirms_by_its_key`; An expired
  delivery confirmed, `tests::confirm::an_expired_delivery_confirmed`.
- *A reader confirms on receipt in the call that delivers to it*: A
  reader that confirms on receipt,
  `tests::deliver::a_reader_that_confirms_on_receipt`.
- *A deliverer's store is a seam of two calls*: A store implemented
  outside the crate, weir-pack's
  `tests::delivery_cases::a_store_implemented_outside_the_crate`, over
  a store numbering each event 10 past the one before.
- *read_after gives a reader with storage the deliveries after its
  position*: `tests::read_after::a_read_after_a_position`,
  `a_read_after_a_position_for_every_reader` and
  `a_read_after_the_last_event`. `read_after` gives
  `log.last().max(after)` as its last number.
- *Every call counts each event at the number its store gives it*:
  Numbers that skip, `tests::pending::numbers_that_skip` (4, 9, and the
  confirmation at 11); A number given twice,
  `tests::pending::a_number_given_twice`, which also refuses falling
  numbers and `Number::new(0)`, each naming `number`.
- *Every call reads the first delivery under a key*: Two deliveries
  under one key, `tests::pending::two_deliveries_under_one_key`.
- *A confirmation moves a position only to a delivery before it*: A
  confirmation by a reader the delivery does not name,
  `tests::pending::a_confirmation_by_a_reader_the_delivery_does_not_name`,
  which also passes over a confirmation before its delivery.
- *pending gives each reader's position*: A position given,
  `tests::pending::a_position_given`.
- *prune names the done deliveries a deliverer's tables drop*: A prune
  of a done delivery, `tests::prune::a_prune_of_a_done_delivery`, which
  checks the events are unchanged and the position stays at 5.
- The removed requirements have no test left: no last number in
  `Pending`, no `kept` events from `prune`, no `upgrade`, no earlier
  log read.

### delivery-records

- *A delivery's records are the four of C.8*: Each record names its
  format, `tests::delivery::each_record_names_its_format`; A delivery's
  event holds no number, `tests::json::a_deliverys_event_holds_no_number`.
- *The records are spelled in recutils*: Four records spelled and read
  back, `tests/recutils.rs` `four_records_spelled_and_read_back`, through
  `recfix`.
- *A record out of its format is refused*: `tests::rec::` holds A record
  of a format the crate does not read, A field the format does not
  name, A delivery of the current major with no number, A delivery
  that holds a number and A record of an earlier major.
- *The records are spelled in JSON lines*: C.8's example read,
  `tests::json::the_statements_example_read`; A log of the current
  majors read, `a_log_of_the_current_majors_read`; A delivery with its
  readers left out, `a_delivery_with_its_readers_left_out`.
- *Each event has its name in its tool's store*: The four names,
  `tests::delivery::the_four_names`.

### delivery-cases

weir-pack's `tests::delivery_cases::` holds each scenario under its
own name: A case that expects both records and a refusal, A case that
expects what its call never gives, The cases through a store of each
spelling, A store that drops expired deliveries (S25), A store that
loses known names, A store whose numbers do not rise, The cases named,
Every case through weir's crate, A misspelt call, A case that calls
read_after, A case through a store whose numbers skip, and A prune
case read.

## What goes back to the code stage

1. `crates/weir-pack/src/delivery.rs:649`: clippy's `redundant_closure`
   fails `adapters:lint`, so `check-static`, the gate's layer, fails.
2. `crates/weir-delivery/src/tests/properties.rs:316`: clippy's
   `for_kv_map` fails `delivery:lint`, so `check-fast` fails.

Once both pass, the whole checks run again, and with them the tests
that every task names.
