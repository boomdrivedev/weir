# Tasks

One agent works these in order, reading this change (proposal, design,
specs). The crate's unit tests are in `crates/weir-resident/src/tests/`,
and its tests that start a real child are in
`crates/weir-resident/tests/end_to_end/`, each through the kit. A test
named for a scenario holds the resident-children spec's scenario of that
name. Each check runs through the resident project's moon task, which
passes what follows `--` to `cargo test -p weir-resident`. No doc or test
names a tool (`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`).

## 1. A child of a process with no runtime looks and ends with its grace

- [x] 1.1 `Direct::start` keeps the call's grace in `DirectChild`, and `DirectChild::grace` gives it. `DirectChild` keeps the leader's exit once it has ended. One step, `ended`, takes the leader out of process-wrap's `KillOnDrop`, sends `SIGKILL` to the group through the owner task's `signal_group`, removes the record and keeps the exit. `DirectChild::try_wait` looks with process-wrap's `try_wait` and takes `ended` once the leader has ended. `DirectChild::wait` takes `ended` after its wait. Each gives the kept exit where there is one. True when `devenv shell -- moon run resident:typecheck` passes.
- [x] 1.2 `DirectChild::end` calls weir-bounded's `end_group` with the child's grace. Its reap step looks with process-wrap's `try_wait`, and sends `SIGKILL` to the group once the leader has ended. The end takes `ended` with the leader's exit. Where the leader is still there after `KILLED_FOR`, it takes the leader out of `KillOnDrop`, removes the record and fails, naming the wait. True when `devenv shell -- moon run resident:lint` passes.
- [x] 1.3 Add `a_look_before_and_after_the_leader_ends`, `a_child_of_a_process_with_no_runtime_that_ends_on_sigterm` and `a_child_of_a_process_with_no_runtime_that_ignores_sigterm` to `tests/end_to_end/children/direct.rs`. True when `devenv shell -- moon run resident:test -- no_runtime` and `devenv shell -- moon run resident:test -- a_look_before_and_after_the_leader_ends` pass.

## 2. A resident counts its live children

- [x] 2.1 `Groups` in `children/mod.rs` holds the set of the groups held under one lock, and a tokio `watch` of their number. `hold` and `let_go` change the set and send its number under the same lock with `send_if_modified`. `Children` holds its groups through it, and `Children::count` gives a receiver. True when `devenv shell -- moon run resident:typecheck` passes.
- [x] 2.2 Add `a_count_that_moves_only_when_the_number_changes` to `src/tests/children.rs`, through the kit, with pids that name no process. True when `devenv shell -- moon run resident:test -- a_count_that_moves_only_when_the_number_changes` passes.
- [x] 2.3 Add `a_count_that_follows_the_children` in `tests/end_to_end/children/count.rs`, and `a_child_of_an_earlier_image_counts` to `tests/end_to_end/children/sweep.rs`. True when `devenv shell -- moon run resident:test -- count` passes.

## 3. The checks of the projects the change touches

- [x] 3.1 Run the checks of the resident project and of root's specs and changes. True when `devenv shell -- moon run resident:format resident:lint resident:typecheck resident:test root:specs root:changes root:changes-cases` passes.

## Workflow follow-up

- Archive the change with `openspec archive`, so that resident-children holds the three added requirements, and `devenv shell -- moon run root:specs` passes on the archived result.
