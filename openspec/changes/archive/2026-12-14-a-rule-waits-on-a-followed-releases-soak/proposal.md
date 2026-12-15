# Proposal

## Why

A following drive's rule waits until the publisher has run a version on
an installation for a time. The family names that wait once, as a soak
of an installation and a `soak_time`, in timber's channels and in
weir's rules (`a-soak-names-an-installation-and-a-duration-in-timber-and-weir`).
weir reads a rule once, at the take, so a soak that has not passed then
answers the time the rule holds at, and the host keeps that wait and
offers the version again when it comes due
(`a-rules-soak-waits-as-a-row-in-millpond`). weir's rules cannot yet
name a soak, answer a time, or read the one rule that a capture waits
on.

## What Changes

- A rule's match holds a soak, `{ installation = "<name>",
  soak_time = "<span>" }`. It holds once the span has passed since the
  start of the installation's soak that the capture states, and holds at
  no time where the capture states no soak for that installation.
- An offer states its soaks, `soaks`: each installation where the
  publisher runs the version or a later one, with the start of its soak.
  The capture's record keeps them, one `soak` field for each
  installation.
- A match answers when it holds: now, at a later time, or at no time.
  Reading a policy gives the first rule, in order, whose match holds now
  or at a later time, and says which: a rule that moves, or a rule that
  waits until a time.
- A take hands the inbox a rule's wait, the rule, the signal and the
  time, in place of its move, with the capture's own signal, and the
  capture is not unread.
- An offer names the wait it answers, `wait`, the rule and the signal
  that waits. The take reads that rule alone. Where it holds, its move
  moves the waiting signal; where it holds later, the take hands a new
  wait; where it holds at no time, it drops the waiting signal and says
  why. The capture has no signal of its own and is not unread, and its
  record names the wait it answers.
- The inbox's layout keeps no wait, so `weir-signals` refuses a capture
  handed with a rule's wait or one that answers a wait, naming why.
- **BREAKING** for a caller of `weir-policy`: `Match::holds` answers
  when a match holds, over the facts, the soaks and the time given, in
  place of a yes or no over the capture's age; `Policy::for_signal` and
  `Policy::for_capture` give an answer that moves or waits; `Stated`
  holds the capture's soaks. For a caller of `weir-capture`: `Taken`
  holds a rule's wait, and `RuleMove` names the signal it moves.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `policy`: a rule's match holds a soak; a match answers when it holds;
  reading a policy gives a rule that moves or waits; a capture that
  answers a wait is read by that rule alone.
- `adapter-contract`: an offer may state its soaks and name the wait it
  answers.
- `capture-take`: the capture's record keeps its soaks and the wait it
  answers; a take hands a rule's wait; a capture that answers a wait
  moves the waiting signal or waits again.
- `inbox-signals`: the inbox refuses a capture handed with a rule's wait
  or one that answers a wait.

## Impact

- `crates/weir-policy`: `policy.rs` (the soak, its read and its
  refusals, the answer of a match), `reading.rs` (the soaks of `Stated`,
  the readings' answers, the reading of one named rule), a new module
  for the soaks in flight and at rest, `lib.rs`, and the tests under
  `src/tests/`. `proptest` joins its dev-dependencies from the
  workspace.
- `crates/weir-capture`: `line.rs` (the offer's `soaks` and `wait`),
  `capture.rs` (the record's `soak`, `wait_rule` and `wait_signal`),
  `take.rs` (the wait, the answer to a wait, the signal a move moves),
  `lib.rs`, and the tests.
- `crates/weir-signals`: `write.rs` refuses a wait and the answer to
  one; its tests build `Taken` and `Capture` with the new fields.
- Each other crate that builds a `Taken`, a `Capture` or a `RuleMove`
  in its code or tests gives the new fields.
- The family, each in its own change: the source of a followed release
  states `soaks` and, on a read again, `wait`; the host that keeps the
  inbox writes a rule's wait in the capture's write, runs that source
  for the one release when the wait comes due, and counts no waiting
  signal as unmoved.
