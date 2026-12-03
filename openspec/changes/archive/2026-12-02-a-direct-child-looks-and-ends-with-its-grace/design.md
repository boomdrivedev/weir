# Design

## Context

See proposal.md, "Why". The skeleton's design is the archived change
`2026-12-02-the-residents-skeleton-gives-its-waits-children-tasks-and-test-kit`.
On the edge, an owner task holds each child. To end one, it sends
`SIGTERM` to the group, waits for the leader for the grace on tokio's
clock, sends `SIGKILL`, and waits at most weir-bounded's `KILLED_FOR`.
Where the leader ends, its guard sends `SIGKILL` to what is left of the
group at once, with no wait, and the owner removes the record.
`DirectChild` holds its leader through process-wrap's std form, with
`ProcessGroup::leader()` and `KillOnDrop`. Its wait blocks. Its drop kills
the group with no grace.

`boom query --path weir:<file>` names no claim of these files' own. The
change relies on these:

- `each-process-a-tool-starts-goes-through-weir-residents-child-call`,
  proposed with the skeleton: each process goes through the one child
  call, and its owner ends it with its grace. This change gives the form
  with no runtime the same end.
- `each-worker-starts-through-process-wrap`,
  `workers-end-with-their-owner` and `nothing-detached`: the end and the
  look kill the whole group.
- `a-try-waits-a-bounded-time-for-its-group-after-the-kill`: the end
  waits at most 5 seconds after the kill.
- `an-agent-ends-only-the-processes-it-started`: each signal goes to the
  child's own group, by its id.
- `logic-is-tested-as-units-and-few-tests-run-the-binary`: the count is
  proved as a unit, and each part with a real child in `end_to_end`.
- `weirs-code-names-no-tool-of-the-family-and-no-source` and
  `weirs-test-code-names-no-tool-either`: no doc or test names a tool.

## Goals / Non-Goals

**Goals:**

- A process with no runtime looks at its child with no wait, and ends it
  with the call's grace, through the skeleton alone.
- A resident's idle check reads the count of its live children from the
  skeleton.

**Non-Goals:**

- The resident's end when idle. A change of its own designs it, as the
  skeleton's design says.
- A supervisor's log of its children's output. The supervisor takes each
  child's output, as it takes it now.
- Any check of a pattern.

## Decisions

### The look kills what is left at once, as the edge's owner does

`DirectChild::try_wait` asks process-wrap's `try_wait`, which does not
block. Once the leader has ended, the look sends `SIGKILL` to the group
with nix's `killpg`, through the owner task's own signal of a group, and
removes the record. It does not wait for the group to go. So a look never
blocks, and no timer lies between the leader's reaping and the kill, as
on the edge. The look first takes the child out of process-wrap's
`KillOnDrop`, so that no later drop signals the group's number again.

`DirectChild::wait` kills what is left the same way, after its wait.
Both share one step, so the form with no runtime ends what is left of a
group in one place.

Other option: weir-bounded's `end_group` with no grace, as `wait` did.
It waits up to 5 seconds for the group to go, so a look would block.

### The end runs weir-bounded's end of a group with the call's grace

`DirectChild::end` calls weir-bounded's `end_group` with the call's
grace. `end_group` sends `SIGTERM` to the group, waits the grace, sends
`SIGKILL`, and waits at most `KILLED_FOR`. Its reap step looks at the
leader with process-wrap's `try_wait`. Once the leader has ended, the
reap step kills what is left of the group at once, as the edge does. So
the end waits for the leader within the grace, as the edge's end does,
and writes no loop of its own. Where the leader is still there after
`KILLED_FOR`, the end fails, naming the wait, as the edge's end does, and
takes the leader out of `KillOnDrop`, so that no drop waits on it.

`Direct::start` keeps the call's grace in the child: the call's own,
else weir-bounded's `GRACE`, as on the edge.

Other options:
- process-wrap's `kill`. It sends `SIGKILL` with no grace, then waits
  with no limit.
- A loop of `SIGTERM`, a sleep and `SIGKILL` in `DirectChild`. It would
  be a second copy of weir-bounded's end.

### The child keeps its exit

Once the leader has ended, `DirectChild` keeps its exit. Each later look,
wait or end gives the same exit, as process-wrap asks of each wait. So a
caller that looks until the child ends can then wait or end it, and gets
the exit again.

### The count is a watch beside the groups held

`Children` keeps the groups that it holds in one set, under one lock. A
tokio `watch` of their number sits beside the set. Each change of the
set sends the new number under the same lock, with `send_if_modified`.
So the watch moves in the order of the changes, and only where the
number changes. The owner task adds a child's group when it holds the
leader, and lets it go when the group has ended and the record is gone.
A child of an earlier image is held the same way, so it counts.
`Children::count` gives a receiver. An idle check waits on it with
`wait_for`.

Other options:
- A watch of the set itself. It gives each child's pid to a tool that
  needs only the number.
- tokio's `Notify`. It loses a wake between a read and its wait.

## Risks / Trade-offs

- [A process with no runtime that looks at a child after its leader has
  ended, but before its leader is reaped, kills what is left only at that
  look.] → The look is the caller's. A caller that needs the group gone
  sooner waits or ends the child.
- [A look sends `SIGKILL` to the group's number just after the leader is
  reaped.] → The group's other processes keep the number in use. Where
  none is left, the signal finds no group, as on the edge.
