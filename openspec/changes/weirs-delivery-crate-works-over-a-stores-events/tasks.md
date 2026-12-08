# Tasks

One agent works these in order, reading this change (proposal, design,
specs). `weir-delivery`'s unit tests are in
`crates/weir-delivery/src/tests/`, one module for each call or
spelling, each test named for its scenario in snake case, and its
recfix test is `crates/weir-delivery/tests/recutils.rs`. The delivery
project's `test-files` task runs `cargo test -p weir-delivery` with
what follows `--`, and the pack project's runs `cargo test -p
weir-pack` so. Each doc comment names the claims it rests on by the
names design.md gives, and no doc, test or case names a tool of the
family (`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`).

## 1. weir-delivery reads and writes the four events

- [x] 1.1 `crates/weir-delivery` moves whole to the four events over numbered events, since its types, its log and its calls build only together. `Record` is `Event`, `Delivery` and `Confirmation` hold no number, their formats are `weir-delivery/3` and `weir-confirmation/3`, and `Event::name()` gives each event's name (design D1). The calls take `&[Numbered]`, `src/log.rs` reads them as design D2 says, and the calls give the answers of design D4, `Position` among them. `Store` reads `Vec<Numbered>` and adds `&[Event]` (D8). `Earlier`, `EarlierDelivery`, `EarlierConfirmation`, `upgrade` and `src/tests/upgrade.rs` go. Each test of a removed requirement goes, and each test of a requirement this change modifies holds its scenario as the change's delta spec gives it, over numbered events. The crate's doc, each module's doc and the `Cargo.toml` description say the events and the store's numbers. True when `devenv shell -- moon run delivery:test-files` passes.
- [x] 1.2 The recutils spelling refuses a delivery that holds a number and each earlier major, naming the field (design D7): `src/tests/rec.rs` holds "A delivery that holds a number" and "A record of an earlier major". True when `devenv shell -- moon run delivery:test-files -- tests::rec::` passes.
- [x] 1.3 The JSON spelling is each event's arguments with no number (design D6): `src/tests/json.rs` holds "A delivery's event holds no number". True when `devenv shell -- moon run delivery:test-files -- tests::json::a_deliverys_event_holds_no_number` passes.
- [x] 1.4 Each event gives its name in its tool's store (design D1): `src/tests/delivery.rs` holds "The four names". True when `devenv shell -- moon run delivery:test-files -- tests::delivery::the_four_names` passes.
- [x] 1.5 Every call counts each event at its store's number, reads the first delivery under a key, and moves a position only to a delivery before its confirmation that names its reader (design D2): `src/tests/pending.rs` holds "Numbers that skip", "A number given twice", "Two deliveries under one key" and "A confirmation by a reader the delivery does not name". True when `devenv shell -- moon run delivery:test-files -- tests::pending` passes.
- [x] 1.6 `read_after` gives the number given as its last number where no event lies after it (design D4): `src/tests/read_after.rs` holds "A read after the last event". True when `devenv shell -- moon run delivery:test-files -- tests::read_after::a_read_after_the_last_event` passes.
- [x] 1.7 `prune` names the done deliveries by key and number and drops no event (design D3): `src/tests/prune.rs` holds "A prune of a done delivery". True when `devenv shell -- moon run delivery:test-files -- tests::prune::a_prune_of_a_done_delivery` passes.
- [x] 1.8 The store's numbers change no answer but its numbers, and a prune names only done deliveries, each one property over generated calls and numberings that skip (`a-rule-over-every-input-is-one-property-test`): `src/tests/properties.rs` holds `the_stores_numbers_change_no_answer` and `a_prune_names_only_done_deliveries`. True when `devenv shell -- moon run delivery:test-files -- tests::properties` passes.
- [x] 1.9 `weir-delivery` passes its lint: `src/tests/properties.rs` walks the keys of its numbers with `numbers.keys()` (`clippy::for_kv_map`). True when `devenv shell -- moon run delivery:lint` passes.

## 2. The pack runs the cases over a store's numbered events

- [x] 2.1 `crates/weir-pack/src/delivery.rs` reads a case's events with no number and `[prune] keys` in place of `kept.rec`, maps each number of a case to its store's number and back, fails a store whose numbers do not rise, and compares the events read back event by event (design D9). Its module doc and `src/lib.rs` say so, and the stores of `src/tests/delivery_cases.rs` take `Numbered`. `src/tests/delivery_cases.rs` holds "A case that expects both records and a refusal", "A case that expects what its call never gives", "A misspelt call", "A case that calls read_after" and "A prune case read", each over files it writes. True when `devenv shell -- moon run pack:test-files -- tests::delivery_cases::a_prune_case_read` passes.
- [x] 2.2 The cases under `pack/delivery/` are those of design D9: each one's events in the current majors with no number, `a-number-after-a-prune`, `deliveries-numbered-in-order` and `an-earlier-log-loses-nothing-pending` removed, `a-prune-keeps-each-position` named `a-prune-of-a-done-delivery` and expecting `[prune]`, and `a-later-delivery-under-a-held-key-is-passed-over` added. `THE_CASES` and `THE_THINGS` follow them, and `the_cases_named` holds "The cases named". True when `devenv shell -- moon run pack:test-files -- tests::delivery_cases::the_cases_named` passes.
- [x] 2.3 The pack's tests run the cases through the four stores and the three faulty ones of design D8: `src/tests/delivery_cases.rs` holds "The cases through a store of each spelling", "Every case through weir's crate", "A case through a store whose numbers skip", "A store that drops expired deliveries", "A store that loses known names", "A store whose numbers do not rise" and "A store implemented outside the crate". True when `devenv shell -- moon run pack:test-files -- tests::delivery_cases` passes.
- [ ] 2.4 `weir-pack` passes its lint and that of each crate that builds on it: `src/delivery.rs` passes `json::write` to `differences_said` itself, not a closure that calls it (`clippy::redundant_closure`). True when `devenv shell -- moon run pack:lint adapters:lint` passes.
