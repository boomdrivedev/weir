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

## 1. The calls and answers take the decision's words

- [x] 1.1 In `crates/weir-delivery`, the calls and answers are those of design D1: `pending` in `src/pending.rs` giving `Pending`, `deliver` giving `Delivered`, `read_after` giving `ReadAfter`, `prune`, `AlreadyConfirmed`, and the private log in `src/log.rs`. The crate's doc, each doc comment and the `Cargo.toml` description use the decision's words, call a `weir-handover/1` a handover record (design D2), and cite the design's claims by the names design.md gives. The test modules are `pending`, `deliver`, `read_after` and `prune`, each test named for its scenario in snake case. True when `devenv shell -- moon run delivery:test delivery:lint` passes.

## 2. The pack's delivery cases

- [x] 2.1 In `crates/weir-pack/src/delivery.rs`, a case calls `[call.pending]`, `[call.deliver]`, `[call.read_after]` or `[call.prune]`, and expects `[[pending]]` with `[[pending.delivery]]` and its `delivered` ways, or `[read_after]`; a field of an old name fails the read, naming it (design D3). `src/tests/delivery_cases.rs` holds "A case that calls read_after" in `a_case_that_calls_read_after`. True when `devenv shell -- moon run pack:test -- tests::delivery_cases` passes.
- [x] 2.2 Every case under `pack/delivery/` takes the decision's words, and the cases named for an old word take the names design D3 gives, `THE_CASES` and `THE_THINGS` following them. `the_cases_named` holds "The cases named", and `the_cases_through_a_store_of_each_spelling` holds "Every case through weir's crate". True when `devenv shell -- moon run pack:test pack:lint` passes.

## 3. The change as it would archive

- [x] 3.1 The change archives into `openspec/specs/` with each spec it writes passing `openspec validate --strict` (`open-changes-archive-cleanly`). True when `devenv shell -- moon run root:changes delivery:format pack:format` passes.
