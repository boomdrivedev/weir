# Design

## Context

See proposal.md, "Why". The skeleton's tasks are the archived change
`2026-12-02-the-residents-skeleton-gives-its-waits-children-tasks-and-test-kit`.
`Tasks::core` runs a synchronous core call on the runtime's blocking
pool, as a task of the resident's tracker, held by each scope until it
ends, and resumes the call's panic in the caller.

`boom query --path weir:crates/weir-resident/src/tasks.rs` names no
claim of the file's own. The change relies on these:

- `a-residents-core-stays-synchronous-behind-a-tokio-edge`: each core
  call runs on the bounded blocking pool through the edge, so the
  skeleton's tasks are the one place for the form.
- `a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate`:
  a caught call is a task of the resident's tracker, so a stop waits for
  it. A resident keeps no state that its records do not hold, so a panic
  that ended one call leaves nothing that a later call reads.
- `the-residents-skeleton-is-the-one-weir-crate-that-keeps-state`: the
  tasks are the skeleton's, and each tool takes them from it.
- `weir-residents-kit-makes-a-unit-test-the-easy-test`: the tests run in
  the kit, on its paused clock.
- `weirs-code-names-no-tool-of-the-family-and-no-source` and
  `weirs-test-code-names-no-tool-either`: no doc or test names a tool.

## Goals / Non-Goals

**Goals:**

- A resident that serves clients ends the one request whose core call
  panicked, answers it a refusal with the panic's words, and serves on.
- No tool writes its own wrapper around `Tasks::core`.

**Non-Goals:**

- A change to `Tasks::core`. A task whose panic must end the resident
  still uses it.
- The words of the refusal that a tool sends its client. The tool says
  them with its own, from `Panicked`.
- Any check of a pattern.

## Decisions

### A second call beside `core`, not a flag on it

`Tasks::core_caught` sits beside `Tasks::core`, and both run the call
through one private call, which gives the call's answer or the payload
of its panic. `core` resumes the payload, and `core_caught` gives it
back as `Panicked`.

Other options:
- A flag on `core`. Its answer would be a `Result` for each caller,
  though most callers want the panic to end the task.
- A function of each tool's own. Each tool would write the same
  wrapper, and a tool that forgot it would end a connection's task with
  no answer.

### The pool's own catch, not a second one in the call

tokio's blocking pool already catches a call's panic and gives its
payload through the task's `JoinError`. `core_caught` reads the payload
there. It wraps the call in no `catch_unwind` of its own, so the call
needs no `AssertUnwindSafe`, and both forms run the call the same way.

Other options:
- `catch_unwind` inside the call, around the tool's closure. It catches
  the same panic a second time, and it asks the caller to assert that
  the closure is unwind safe.

### `Panicked` holds the words, or says there were none

A panic's payload is a `String` where its message was formatted, and a
`&str` where it was a literal. `Panicked` keeps the words of either. For
any other payload it keeps no words, and its `Display` says that the
core call panicked with no words, so a refusal never reads as empty.
`Panicked` is an error, so a tool can carry it with `?` into its own.

Other options:
- An empty string where the payload held no words. A refusal would then
  say that the core call panicked, and nothing after it.
- `Panicked` holding the payload itself. The payload is not `Sync`, so
  the error could not cross a task or a thread as a tool's error does.

## Risks / Trade-offs

- [A core call that panics while it holds a lock of the core's poisons
  that lock for the next call.] → A resident's core keeps no state that
  its records do not hold, and builds its core afresh for each call. A
  tool whose core keeps a lock across calls keeps such calls on `core`.
- [The runtime's panic hook still prints each caught panic.] → The hook
  is the tool's to set. The skeleton sets none.
