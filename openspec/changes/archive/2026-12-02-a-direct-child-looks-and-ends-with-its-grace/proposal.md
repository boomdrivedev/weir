# Proposal

## Why

The resident's skeleton landed without three parts that a run's
supervisor needs. Such a supervisor has no runtime. On one thread it
looks at its checks and its watch beside them, ends its checks with the
run's grace at the run's limit or when its resident asks, and writes
their output as they print. `DirectChild` gives only a wait that blocks
and a drop that kills with no grace. So the supervisor cannot look at a
child without a wait, and cannot end one with its grace. A resident's
idle check needs to know how many children run. `Children` keeps the
groups it holds, but gives no count. A tool would then write each part
around the skeleton, and the skeleton's design rules that out
(`each-process-a-tool-starts-goes-through-weir-residents-child-call`).

## What Changes

- `DirectChild::try_wait` looks at the leader with no wait. Once the
  leader has ended, the look kills what is left of the group at once and
  removes the record, as the edge's owner does. It gives the leader's
  exit then, and the same exit at each later look.
- `DirectChild::end` ends the child with the call's grace, as the edge's
  `Child::end` ends one. It sends `SIGTERM` to the group, waits the
  grace, then sends `SIGKILL` and waits at most 5 seconds more, through
  weir-bounded's end of a group. Once the leader ends, it kills what is
  left of the group, removes the record and gives the exit.
- `DirectChild` keeps the call's grace, and keeps the leader's exit once
  it has ended. `DirectChild::wait` gives the kept exit, and kills what
  is left of the group as the look does.
- `Children::count` gives the count of the live children as a tokio
  watch. It moves when a child starts and when a child's group ends. A
  child of an earlier image that the resident owns again counts.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `resident-children`: a process with no runtime looks at its child
  with no wait and ends it with its grace, and a resident counts its live
  children.

## Impact

- `crates/weir-resident/src/children/direct.rs`: `DirectChild` and
  `Direct::start`.
- `crates/weir-resident/src/children/mod.rs`: the groups that `Children`
  holds, and `Children::count`.
- `crates/weir-resident/src/children/owner.rs`: its signal of a group,
  which `DirectChild` takes.
- The tests in `crates/weir-resident/src/tests/children.rs` and
  `crates/weir-resident/tests/end_to_end/children/`.
- No tool takes these parts yet. A tool's move onto the skeleton takes
  them.
