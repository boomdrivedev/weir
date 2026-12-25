# Proposal

## Why

A resident decides on many things at once, such as places or branches, and
acts on the world for each. weir-resident gives its tasks, its stop and its
bounded calls, but not the queue of a thing, nor the way that an act runs
beside it. Two tools wrote both for themselves, in two ways, and in both a
slow call held the queue that started it.
`weir-resident-gives-each-tool-its-queues-and-runs-its-acts@b5a1fe513521`
puts them in weir-resident, once for each tool.

## What Changes

- **A queue for each thing.** A tool gives the function that decides, and
  asks. weir takes one message at a time for each thing, reads the thing's
  state from the store, asks the function, writes the events that it
  answers as one commit, and answers the asker. The queues of different
  things run side by side.
- **Acts beside the queue.** Each call to the outside runs in a task of its
  own, started only after its event is written, with a time limit and a
  halt. Its end comes back to the queue as a message: the tool's outcome,
  the limit reached, or a panic. An end whose write fails is tried until it
  is recorded.
- **Acts with no end.** When a tool's queues open, weir hands back each act
  that began and has no end. A repeat of an act first looks at whether the
  act happened, and weir makes the call again only where it did not.
- **Rooms.** An act counts against a limit only where it names one, such as
  a limit on agents or on runs of checks. Its queue goes on while it waits.
- **Settled events.** A tool can wait until the events that its store holds
  have their place in the cloud's order, and an act can start only then.
- **The test kit.** A kit opens a tool's queues over a fake of the outside,
  whose calls the test makes slow, failed or late, and restarts the tool in
  the middle of a call, before or after the call took effect.

Nothing that a tool calls today changes.

## Capabilities

### New Capabilities

- `resident-queues`: the queue of each thing that a resident decides on, and
  the acts that run beside it: their start, limit, end, room and repeat.

### Modified Capabilities

- `resident-test-kit`: a kit opens a tool's queues over a fake of the
  outside, and restarts them in the middle of a call.
- `store-sync-health`: a tool waits until its store's events are settled.

## Impact

- `crates/weir-resident`: a new public module `queues`, a wait on
  `OpenStore`, a new kit module, their tests, and the crate's own words. No
  new dependency and no new crate.
- Each tool of the family moves its own queues onto the module in a change
  of its own, once its weir pin moves past this one.
