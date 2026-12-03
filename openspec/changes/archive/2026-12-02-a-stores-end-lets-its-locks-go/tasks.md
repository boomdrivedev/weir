# Tasks

One agent works these in order, reading this change (proposal, design,
specs). The crate's unit tests are in `crates/weir-resident/src/tests/`.
A test named for a scenario holds the tool-stores spec's scenario of that
name. Each check runs through the resident project's moon task, which
passes what follows `--` to `cargo test -p weir-resident`. No doc or test
names a tool (`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`).

## 1. The store's end lets its locks go

- [x] 1.1 `EVENT_LOG_LOCK` names LiveStore's lock. The end task takes the tool's tracker and the store's folder. After its wait for the store's databases, under the same `RELEASED_WITHIN`, it looks at LiveStore's lock on the blocking pool, one task of the tracker for each look, until the lock is free. A look takes the lock with no wait and unlocks it, or pauses 10 milliseconds where it is held. Then the end unlocks `leader.lock` and closes it. True when `devenv shell -- moon run resident:typecheck` passes.
- [x] 1.2 `EndError::Held` names the store's folder and the bound. The end keeps its result in its `watch`, and `OpenStore::shut` gives it. Each test that shuts a store checks the result. True when `devenv shell -- moon run resident:lint` passes.
- [x] 1.3 Add `a_store_opened_again_right_after_its_end`, `a_forked_child_holds_the_stores_locks_across_its_end` and `livestores_lock_still_held_at_the_bound` to `src/tests/end.rs`, through the kit, with forked children held on the kit's blocking pool. True when `devenv shell -- moon run resident:test -- tests::end` passes, and each fails where the end does not wait for LiveStore's lock or does not unlock `leader.lock`.

## 2. The checks of the projects the change touches

- [x] 2.1 Run the checks of the resident project and of root's specs and changes. True when `devenv shell -- moon run resident:format resident:lint resident:typecheck resident:test root:specs root:changes root:changes-cases` passes.

## Workflow follow-up

- Archive the change with `openspec archive`, so that tool-stores holds the two added requirements, and `devenv shell -- moon run root:specs` passes on the archived result.
