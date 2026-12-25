# Proposal

## Why

A resident decides on many things at once, such as places or branches, and
acts on the world for each. weir-resident gives its tasks, its stop and its
bounded calls, but no queue for a thing and no way to run an act beside it.
Two tools wrote both for themselves, in two ways, and in both a slow call
held the queue that started it.
`weir-resident-gives-each-tool-its-queues-and-runs-its-acts@3b29720a7352`
puts them in weir-resident, once for each tool.

## What Changes

- **A queue for each thing.** A tool gives a function that decides. For
  each thing, weir takes one message at a time, reads the thing's state from
  the store, asks the function, and writes the events that it answers.
  Queues of different things run side by side.
- **Acts beside the queue.** Each call to the outside runs in a task of its
  own, after the event that begins it, with a timeout. Its end comes back
  as a message: an outcome, a failure, a timeout or a panic. An end is tried
  until it is recorded.
- **Restarts.** weir hands back each act that began and has no recorded end.
  It repeats one only after it asks the tool whether the act happened. It
  also wakes each thing once, so the tool reads the outside again.
- **Events of other writers.** An event that another host wrote reaches the
  function as a message of its thing's queue.
- **News.** News of an outside change wakes a thing's queue and carries no
  fact. Many pieces of news that wait are one message.
- **Stores that sync.** A tool says for each thing whether its events stand
  once written on the host or once the cloud has ordered them. In the second
  case weir answers, refuses and acts only then, also where a decision wrote
  nothing but rests on an event that has not stood. It decides a message again
  where another writer's event came first.
- **One feed.** A tool gets each event that stood, its own and other writers',
  in the order that they stood, to tell its own readers.
- **Limits.** Only an act that names a limit counts against one.
- **The test kit** runs the same queues on the paused clock, with acts that
  a test makes slow, failed or late.
- **Four restart cases**, in a crate of test helpers. Each tool gives its own
  function and acts, and the helper stops it at four points and starts it
  again.

Nothing that a tool calls today changes.

## Capabilities

### New Capabilities

- `resident-queues`: the queue of each thing that a resident decides on, and
  the acts that run beside it.
- `restart-cases`: the four cases that stop a tool at a point, start it again
  and compare it with a run that never stopped.

### Modified Capabilities

- `resident-test-kit`: a kit runs a tool's queues with fake acts, and kills
  and opens them again.
- `store-sync-health`: a tool waits until its store's events have their
  place in the cloud's order.

## Impact

- `crates/weir-decide`, new: the types of a decision, with no dependency.
- `crates/weir-resident`: the module `queues`, a wait on `OpenStore`, and the
  kit's part.
- `crates/weir-testing`, new: the restart cases, which only tests take.
- Every part of the claims named in the design is in this change. The move of
  each tool onto the queues is planned, as that tool's own work.
