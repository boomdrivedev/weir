# Proposal

## Why

Finding 6 of the design review
`design/research/2026-12-07-flume-store-pattern-review.html`, on
boomdrivedev/boomdrive-cloud's main at `abe9513a`: the two ends of a store
do not check an event alike before they copy it. weir's TypeScript
emitter writes `format: "date-time"` as a note and checks nothing, where
the Rust end's check of an event, its formats checked, refuses a text
that is no date-time. The emitter lets a format that it does not know
pass unchecked. Rust takes any 64-bit integer, and the TypeScript takes
none past 2^53 − 1. So a page can push an event that the cloud stores and
a Rust end refuses, and a host can write one that the cloud refuses.
weir's shared file of refused cases holds no bad date and no large
integer, so no test shows either. This departs from
`every-pushed-event-is-checked-against-its-schema-version@744239aea589`
and `each-stores-schema-is-closed-json-schema-one-folder-per-version@88a1a1859a0b`.

## What Changes

- A store's schema, and a schema of calls, gives `format` only as
  `date-time`, beside `type: "string"` or a text or null, and gives each
  integer a `maximum` of at most 9007199254740991 (2^53 − 1). weir's
  check of a schema refuses one that breaks this, naming the file and
  the place.
- The TypeScript emitter writes a check of each date-time, which reads a
  text as the Rust end's check reads it: RFC 3339's form, a day that its
  month holds, and a second of 60 at 23:59 in UTC alone.
- The emitter refuses a version that gives a format it does not check,
  naming the field and the format, and one with an integer whose
  `maximum` is missing or past 2^53 − 1, naming the field.
- The test schema's shared refused cases gain a text that is no
  date-time and an integer past 2^53 − 1. weir-schema's test holds them
  to the JSON Schema with its formats checked, as each end's check does,
  and the emitter's test decodes them. A shared table of date-times
  holds each end to the same reading of a date-time.
- The test schema gives `author.email` and the link's `url` a `pattern`
  in place of the formats `email` and `uri`, and its version 2 integers
  their `maximum`.
- **BREAKING** for a schema that weir held before: weir-attach's schema
  of calls gives `size` a `maximum` of 9007199254740991, so an ask for
  the upload of a larger file is refused before any call.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `store-schema`: a format is one that both ends check, given on a
  text, and each integer has a `maximum` that JavaScript holds exactly.
- `schema-generation`: the TypeScript checks each date-time, the
  emitter refuses a version whose format or integer the TypeScript cannot
  check alike, and the test schema's instances are held with formats
  checked.
- `host-calls-schema`: a file's `size` is at most 9007199254740991.
- `host-calls`: an ask for the upload of a file past that size is
  refused before any call.

## Impact

- `crates/weir-schema/src/check.rs`, the bundled emitter
  `crates/weir-schema/emitter/emit.mjs`, and
  `packages/schema-effect/src/emit.ts`, with their tests.
- The test schema of notes, its refused cases, a new table of
  date-times, and what is committed from them.
- `crates/weir-attach/schema/v1/shared.schema.json`. The crate's Rust
  bodies carry no limit, so they do not change.
- The cloud's TypeScript of a store's schema gains the date-time check
  and each integer's bound when it moves its pin of weir. Its hand-kept
  `host-api/v1.ts` gains `size`'s bound when it compares with weir's
  output.
- Each tool's store schema whose integers give no `maximum` is refused
  by `weir schema check` once the tool moves its pin of weir.
