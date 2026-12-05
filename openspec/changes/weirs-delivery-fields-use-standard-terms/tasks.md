# Tasks

One agent works these in order, reading this change (proposal, design,
specs). `weir-delivery`'s unit tests are in
`crates/weir-delivery/src/tests/`, one module for each call or spelling.
The delivery project's `test` task passes what follows `--` to
`cargo test -p weir-delivery`, and the pack project's to
`cargo test -p weir-pack`. Each doc comment names the claims it rests on
by the names design.md gives, and no doc, test or case names a tool of
the family (`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`).

## 1. The calls, answers, types and records take the decision's words

- [x] 1.1 In `crates/weir-delivery`, the calls, answers and types are those of design D1: `pending` in `src/pending.rs` giving `Pending { readers, complete, positions, last }`, `dispatch` giving `Dispatched`, `read_after` giving `ReadAfter`, `trim`, `Dispatch` for a `weir-handover/1`, `Sequence` for a sequence number, `AlreadyConfirmed`, and the private log in `src/log.rs`. The crate's doc, each doc comment and the `Cargo.toml` description use the decision's words and cite the design's claims by their new names. The test modules are `pending`, `dispatch`, `read_after` and `trim`, each test named for its scenario in snake case. True when `devenv shell -- moon run delivery:test delivery:lint` passes.
- [x] 1.2 `src/rec.rs` and `src/json.rs` spell and read `sequence` directly after `key` in `weir-delivery/2` and `weir-confirmation/2`, and refuse a record lacking it, or holding it out of its shape, naming `sequence` (design D2). `four_records_spelled_and_read_back` in `tests/recutils.rs`, `a_log_of_the_current_majors_read` and `a_line_out_of_its_format` in `src/tests/json.rs`, and `a_field_missing_or_given_twice` in `src/tests/rec.rs` hold it. True when `devenv shell -- moon run delivery:test` passes.

## 2. The pack's delivery cases

- [x] 2.1 In `crates/weir-pack/src/delivery.rs`, a case calls `[call.pending]`, `[call.dispatch]`, `[call.read_after]` or `[call.trim]`, expects `complete`, `[[pending]]` with `[[pending.delivery]]` and its `dispatched` ways, `[read_after]` or a `[position]` by its `sequence`, and a field of an old name fails the read, naming it (design D3). `src/tests/delivery_cases.rs` holds "A case that calls read_after" in `a_case_that_calls_read_after`. True when `devenv shell -- moon run pack:test -- tests::delivery_cases` passes.
- [x] 2.2 Every case under `pack/delivery/` takes the decision's words and spells `sequence` in its records, and the cases named for an old word take the names design D3 gives, `THE_CASES` and `THE_THINGS` following them. `the_cases_named` holds "The cases named", and `the_cases_through_a_store_of_each_spelling` holds "Every case through weir's crate". True when `devenv shell -- moon run pack:test pack:lint` passes.

## 3. The change as it would archive

- [x] 3.1 The change archives into `openspec/specs/` with each spec it writes passing `openspec validate --strict` (`open-changes-archive-cleanly`). True when `devenv shell -- moon run root:changes delivery:format pack:format` passes.
