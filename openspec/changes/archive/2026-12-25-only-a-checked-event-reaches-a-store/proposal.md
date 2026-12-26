# Proposal

## Why

weir checks each event of a commit for its size, its version and its maker.
It does not look for a path of the computer or for a secret, and it gives a
tool LiveStore's own store and leader, through which an unchecked event can
be written. One tool wrote the missing checks for itself, and the next one
would write them again. A decision for two stores is also checked one store at
a time, so the host's store can keep the events of a decision that the other
store refuses. And a request that comes twice is done twice.

`weir-resident-gives-each-tool-its-queues-and-runs-its-acts@3b29720a7352`
puts the way from a request to the store in weir. This change puts the checks
on that way, once for each tool.

## What Changes

- **All or none.** weir checks every event of a decision, for both stores,
  before a store takes one. One that fails refuses them all.
- **By type.** Only a checked event can be written. The writes inside weir take
  a type that only the check makes. **BREAKING**: an open store no longer gives
  LiveStore's store or leader. It gives reads of the tables, of the log and of
  the sync's state in their place.
- **Paths and secrets.** weir refuses an event that holds a path of the
  computer or a secret. One set of patterns finds both, and the same set
  cleans words that come from outside, so cleaned words always pass.
- **A tool's own part.** A tool names the fields of the computer's own store
  that may hold a path, the fields that hold an identifier shaped like a token,
  and the folders of the computer that it knows. It adds its own checks beside weir's.
- **Refusals** name the event, the field and the reason, never the value.
- **A request that comes twice.** **BREAKING**: a request carries the id of its
  cause. A second one with that id gets the first one's events, writes nothing
  and starts nothing.
- **Each event to its own store.** weir refuses an event that a decision gives
  to the store that does not speak it.
- **A writer's way in.** The generated Rust gets a way to make an event from
  JSON, `Event::write`, that refuses each field that the event's version does not have, by name.
  The read that leaves such a field out stays, for readers.
- **A truer refusal.** The words for an act that begins twice are true also where
  its end is recorded and waits for the order.
- **One position for each writer.** **BREAKING**: a delivery's event comes with
  its writer, the LiveStore client that committed it, and a reader has one
  position for each writer. So a delivery of one writer that settles before a
  confirmed one of another stays pending.
- **The restart cases** make their request a second time, so each tool proves
  its own part.

## Capabilities

### New Capabilities

- `clean-words`: the one set of patterns for a path of the computer and for a
  secret, and the cleaning of words by it.
- `checked-events`: the check of an event for a path, a secret and what its
  tool adds, what a tool says of its fields, and that no write goes past it.

### Modified Capabilities

- `commit-checks`: the order of the checks and what the check reads.
- `resident-queues`: the check of a whole decision, each event's own store, and
  a request's id and its repeat.
- `restart-cases`: a request is made again with its id.
- `schema-generation`: the generated Rust makes an event from JSON for a writer.
- `instance-check`: a check for a writer that names each field that the file
  lacks.
- `resident-test-kit`: a kit opens a store with what a tool says of its fields,
  and writes events as a store's sync brings them.
- `delivery-calls`: a reader's position is of one writer's deliveries, and a key
  that two writers recorded is confirmed alone.
- `tool-stores`: a tool reads the log and the sync's state with no way to write.

## Impact

- `crates/weir-words`, new, with no dependency: the patterns and the cleaning.
- `crates/weir-resident`: the check, the opening, the commit, the queues, the
  reads and the kit.
- `crates/weir-decide`: a request's message holds its id.
- `crates/weir-instance` and `crates/weir-schema`: the writer's way in, and the
  generated Rust of the fixtures and of `weir-ledger`.
- `crates/weir-testing`: the restart cases.
- `crates/weir-ledger`: its opening names the fields of the ledger's events that
  hold a key, a signature or a digest.
- `crates/weir-delivery`: the writer of an event and of a position; the stores of
  the tests of `crates/weir-pack` give one.
- Every part of the brief is in this change. The move of each tool onto it is
  that tool's own work; design.md, "Migration Plan", says what a tool changes.
