# Proposal

## Why

`Tasks::core` resumes a core call's panic in the task that awaits it. A
resident whose task must end on a panic needs that form. A resident that
serves clients needs another form: one request's panic ends that request
alone, the client gets a refusal, and the resident serves on. The
skeleton gives no such form, so each tool that serves clients writes its
own wrapper around `Tasks::core`, or leaves its core calls on `core`. A
tool that left them there ends a connection's task on a core call's
panic. That task answers nothing, stays counted, and leaves a shared
read never finished. Each tool's core calls run through the skeleton
(`a-residents-core-stays-synchronous-behind-a-tokio-edge`), so the form
belongs in the skeleton, and each tool calls it.

## What Changes

- `Tasks::core_caught` runs a core call as `Tasks::core` does: on the
  blocking pool, as a task of the resident's tracker, and a stop waits
  for it. It gives `Result<T, Panicked>`.
- `Panicked` holds the words of a panic whose payload is a `String` or a
  `&str`, or says that the panic had no words. Its `Display` says that
  the core call panicked, with those words.
- `Tasks::core` stays as it is, for a task whose panic must end the
  resident.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `resident-tasks`: a caught core call gives its panic back to its
  caller as the panic's words, and the caller's next core call runs.

## Impact

- `crates/weir-resident/src/tasks.rs`: `Tasks::core_caught` and
  `Panicked`. `Tasks::core` and `Tasks::core_caught` share one private
  call that runs the call on the pool.
- The tests in `crates/weir-resident/src/tests/tasks.rs`, through the
  kit.
- A tool that wrote its own wrapper around `Tasks::core` can call
  `Tasks::core_caught` in its place.
