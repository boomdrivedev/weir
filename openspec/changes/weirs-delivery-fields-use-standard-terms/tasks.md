# Tasks

One agent works these in order, reading this change (proposal, design,
specs). `weir-delivery`'s unit tests are in
`crates/weir-delivery/src/tests/`, one module for each call or spelling.
The delivery project's `test` task passes what follows `--` to
`cargo test -p weir-delivery`, and the pack project's to
`cargo test -p weir-pack`. Each doc comment names the claims it rests on
by name, and no doc, test or case names a tool of the family
(`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`).

## 1. The calls take message-queue terms

- [x] 1.1 In `crates/weir-delivery`, `owed` is `pending`, in `src/pending.rs`, giving `Pending { readers, done, positions, last }` of `PendingReader` and `PendingDelivery`; `hand` is `deliver`, giving `Delivered::Add` or `Delivered::AlreadyConfirmed`; `Confirmed::Passed` is `Confirmed::AlreadyConfirmed`; `past` is `read_after`, giving `ReadAfter { deliveries, last }`; and `let_go` is `prune` (design D1). The crate's doc, each doc comment and the `Cargo.toml` description name the new calls and the claims of D2. The test modules `owed`, `hand`, `past` and `let_go` are `pending`, `deliver`, `read_after` and `prune`, each test named for its scenario in snake case: `a_name_stays_known_after_its_deliveries_are_pruned`, `a_delivery_by_a_notice`, `a_delivery_at_or_before_the_position`, `a_delivery_to_a_reader_it_does_not_name`, `a_read_after_a_position`, `a_read_after_a_position_for_every_reader`, `a_number_after_a_prune`, `a_prune_of_the_feeds_last_delivery`, `a_prune_of_a_delivery_a_reader_has_not_confirmed` and `an_earlier_feed_loses_nothing_pending` among them. True when `devenv shell -- moon run delivery:test delivery:lint` passes.

## 2. The pack's delivery cases

- [ ] 2.1 In `crates/weir-pack/src/delivery.rs`, a case calls `[call.pending]`, `[call.deliver]`, `[call.read_after]` or `[call.prune]` in place of the old names, expects `[[pending]]` with `[[pending.delivery]]` and its `delivered` ways, and `[read_after]`, and a field of an old name fails the read, naming it. `src/tests/delivery_cases.rs` holds "A case that calls read_after" in `a_case_that_calls_read_after` and "A case that expects what its call never gives" over `pending`. True when `devenv shell -- moon run pack:test -- tests::delivery_cases` passes.
- [ ] 2.2 Every case under `pack/delivery/` takes the new names, and the cases named for an old word take the names design D1 gives, `THE_CASES` following them. `the_cases_named` holds "The cases named", and `the_cases_through_a_store_of_each_spelling` holds "Every case through weir's crate". True when `devenv shell -- moon run pack:test pack:lint` passes.

## 3. The change as it would archive

- [ ] 3.1 The change archives into `openspec/specs/` with each spec it writes passing `openspec validate --strict` (`open-changes-archive-cleanly`). True when `devenv shell -- moon run root:changes delivery:format pack:format` passes.
