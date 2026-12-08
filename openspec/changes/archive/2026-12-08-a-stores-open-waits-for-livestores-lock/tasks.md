# Tasks

One agent works these in order, reading this change (proposal, design,
specs). The crate's unit tests are in `crates/weir-resident/src/tests/`.
A test named for a scenario holds the tool-stores spec's scenario of that
name. A project's `test-files` task passes what follows `--` to
`cargo test -p weir-resident`, so `-- <name>` runs the tests whose path
holds `<name>`. Each doc that rests on a claim names it. No doc or test
names a tool (`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`).

## 1. The store's open waits for LiveStore's lock

- [x] 1.1 In `crates/weir-resident/src/store.rs`, `open_with`, once it holds `leader.lock`, waits for LiveStore's lock with `free` under `RELEASED_WITHIN`. At the bound it unlocks `leader.lock`, closes it, and fails with a new `OpenError::LiveStoreHeld`, holding the store's folder and the wait, whose text names `eventlog.db.lock`, the seconds and the folder. The docs of the module, `open`, `RELEASED_WITHIN`, `LOOKS_EVERY` and `free` say this, naming `a-stores-open-looks-at-livestores-lock-as-its-end-does` (design, decisions 1 and 2). True when `devenv shell -- moon run resident:lint` passes.

## 2. The tests keep the child that starts its program

- [x] 2.1 In `src/tests/end.rs`, `livestores_lock_still_held_at_the_bound` lets its child start its program with `release`, and opens the store again right after (design, decision 3; `code-behaves-correctly-under-load`). A `Forked` that its test did not release starts its program, as before. True when `devenv shell -- moon run resident:test-files -- tests::end::livestores_lock_still_held_at_the_bound` passes.
- [x] 2.2 Add `a_store_opened_while_a_child_holds_livestores_lock` and `livestores_lock_still_held_at_the_opens_bound` to `src/tests/end.rs`, through the kit, each with a held child that starts its program, and no sleep and no second opening on a refusal. The first fails before 1.1, every run. True when `devenv shell -- moon run resident:test-files -- tests::end` passes.
- [x] 2.3 In `src/tests/end.rs`, a held `Forked` child closes, right after its fork, its copy of each socket and pipe but its own two pipes, and still holds each file and starts its program (design, decision 4). `HOLDING`'s doc says what it keeps apart. True when `devenv shell -- moon run resident:test` passes, `tests::sync::a_server_that_never_answers_the_upgrade` among it.

## 3. The checks of the projects the change touches

- [x] 3.1 Run the checks of the resident project and of root's specs and changes. True when `devenv shell -- moon run resident:format resident:lint resident:typecheck resident:test root:specs root:changes root:changes-cases` passes.

## Workflow follow-up

- Archive the change with `openspec archive`, so that tool-stores holds
  the added requirement and the modified scenario, and
  `devenv shell -- moon run root:specs` passes on the archived result.
