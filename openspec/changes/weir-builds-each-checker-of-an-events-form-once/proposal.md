# Proposal

## New names

- **checker**: the file of one event kind, built once, which holds any number of values to it. An event kind is one name `v<N>.<Name>`.
- **held checkers**: the checkers that one reader keeps, each built at the first use of its event kind. An open store has its own.

## Why

weir builds the checker of an event's schema anew for each event that is read or written, and throws it away. boomdrive-ops found it on 2026-12-26, in six samples on the Mac Studio. Every tool that reads its events by weir's code pays for it, and one tool's tests take twelve times the processor time since its rebuild on that code.

## What Changes

- weir-instance gives the checker of an event kind as a value, and its caller holds it. It checks, reads and holds a writer's value as the calls for one value do, and refuses with the same words.
- An open store holds the checker of each event kind, built at the first use of the kind. Its commits use them, and a tool that reads the store's events uses the same ones.
- The Rust that weir generates for a store builds a checker by name. Its `Event` reads, writes, checks and gives its input by held checkers, beside the calls that it has.
- Each of weir's own reads of a ledger's copy builds a kind's checker once for the whole read.
- The calls that check one value stay as they are. No crate gains a static, and weir-instance keeps nothing between calls.
- **BREAKING**: a tool gives a store's opening the generated builder of checkers in place of the generated check. That is one line for each store, after the tool generates its Rust again.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `instance-check`: a checker is a value that its caller holds, and it answers as the calls for one value do.
- `schema-generation`: a store's Rust builds a checker by name, and its `Event` works by held checkers.
- `tool-stores`: an open store builds the checker of each event kind once and gives its checkers to its tool, which gives the builder at the opening.
- `ledger-read`: one read of a ledger's copy builds each kind's checker once.

## Impact

- Code: `weir-instance`, `weir-schema`'s generator, `weir-resident` and `weir-ledger`, and the generated Rust of three stores in this tree. `weir-testing`'s one test store gives its builder.
- Tools: each tool takes this alone, when it moves its pin of weir. It generates its Rust again, changes the line of each opening, and reads its events by the store's checkers. Until it changes its reads, its commits gain and its reads stay as slow as they are.
- Data: no event, no schema and no refusal changes.
