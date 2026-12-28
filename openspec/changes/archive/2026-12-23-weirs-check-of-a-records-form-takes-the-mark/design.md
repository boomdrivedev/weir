# Design

## Context

See proposal.md for why. What the code does with an event's file today:

- `check.rs` holds each file to the keywords of `KEYWORDS` and those that
  stand at its root, `x-permission` and `$defs` for an event. It refuses
  `x-skippable`.
- `document.rs` makes each version's document, which typify and the
  TypeScript emitter read. It takes `x-permission` out of each event and
  gives `permissions` beside them.
- `rust.rs` writes `NAMES` and each file's text. `emit.ts` writes
  `permissions`.
- `stable.rs` compares each member of a schema but `properties` and
  `items` for equality, its notes taken out. So it refuses a mark put on
  or taken off already, and no test holds it to that. The set compare and
  the publish onto `stable` run the same code.
- `set.rs` publishes a set's files byte for byte.
- `records.rs` compares a store's copy of a weir record without `$schema`
  and `x-permission`. A mark on the copy would differ.

Beside the claims that proposal.md names, these bind the change:
`each-stores-events-have-one-schema-and-one-generator@2a5befe0d29a`,
`each-stores-copy-of-a-weir-record-shape-is-held-to-weirs-one-definition@6ae524ec1f3f`,
`a-reader-names-each-event-by-its-stores-generated-definition@0f28ed886071`,
`a-code-comment-says-its-point-or-names-a-claim@78105795d12c`,
`weirs-code-names-no-tool-of-the-family-and-no-source@3e9d1926a474`,
`weirs-test-code-names-no-tool-either@eefaa714b65f`,
`logic-is-tested-as-units-and-few-tests-run-the-binary@719ad2373a73` and
`a-rule-over-every-input-is-one-property-test@e907c4f925b9`. The change
departs from none of them.

## Goals / Non-Goals

**Goals:**

- One place says that an event is skippable: its own file. All that weir
  writes about it comes from there.
- A test holds each check of a stable version to the rule of the mark.

**Non-Goals:**

- What a reader does at an event that it does not know. `weir-ledger`'s
  reader and `weir-resident` stop as they do today.
- How an older host learns the mark of an event that its set lacks. The
  cloud's answer to a host's call carries it, and that call's schema is
  the cloud's.
- A mark on any event of a real store. The cloud defines those schemas.

## Decisions

### D1. The mark has one spelling, `true`

`check.rs` reads `x-skippable` from an event's root beside
`x-permission`, and gives `Event::skippable`, a `bool`. Absent is
`false`. Any other value than `true` is refused at `/x-skippable`. The
keyword joins those that stand at the root of a store's event alone, so
the walk of the keywords refuses it in every other place and in a body.

- Not taken: `false` as a second way to say critical. An event would then
  have two spellings of one meaning, and the stable check would refuse a
  change from one to the other, which changes nothing.
- Not taken: a list of the skippable events in a file of the version. It
  can drift from the events' files, and the claims put the mark in the
  event's file.

### D2. The Rust gives a list, the TypeScript a map

The `mod.rs` of a store gives `SKIPPABLE: &[&str]` beside `NAMES`, in the
order of `NAMES`. Each `v<N>.ts` gives `skippable`, a map from each event
of the version to `true` or `false`, beside `permissions`. Each follows
what its side has for the same need, and a caller finds both in each
store's code, whether or not the store marks an event. A schema of calls
gives neither.

The document of a store's version gives the emitter `skippable`, a map
from each event's name `v<N>.<Name>` to its mark. `x-skippable` is taken
out of the event's schema there, as `x-permission` is, so neither typify
nor Effect reads it.

- Not taken: the list written only where an event is marked. A caller
  that names it would stop building when the last mark goes.
- Not taken: a method on the generated `Event`. A reader asks about an
  event that it has no `Event` for, and one that lists what a store
  speaks has names, not events.

### D3. The stable check keeps its code and its words

No code of `stable.rs` or `set.rs` changes. The difference is said as
every change of an event's file is, `v1.NoteWritten: changed since the
stable release v0.1.0`. The tests gain what the code lacks: a case for
each way that a mark changes, and the mark in the model that both
property tests read, with an edit that changes it and an oracle that
calls that edit a change.

- Not taken: words of its own for the mark. The check gives one line for
  a file, whatever changed in it, and a mark's line would be the one
  exception.

### D4. A copy of a weir record is compared without the mark

`records.rs` leaves `x-skippable` out of a root's shape, as it leaves out
`x-permission`. Whether an older reader of a store may pass over its
event is the store's to say. weir's definitions hold no mark.

### D5. The test schema marks `v1.NoteArchived`

One event of the notes' schema holds the mark, so the committed Rust,
documents and TypeScript show both answers. The generated Rust of
`weir-ledger` and `weir-resident`'s test store gains an empty list. The
Rust of calls does not change.

## Risks / Trade-offs

- [Each tool's committed code differs from what this weir writes] → The
  tool's own `weir schema check` names the files, and one run of
  `weir schema gen` writes them.
- [A tool on an older weir reads a set that holds the mark, and its check
  refuses the schema] → The pinned set marks no event today. A store
  marks its first event once the tools that generate from it have taken
  this weir.
