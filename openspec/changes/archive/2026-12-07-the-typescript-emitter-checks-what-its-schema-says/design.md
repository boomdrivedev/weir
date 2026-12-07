# Design

## Context

See proposal.md, "Why". The tree as it stands:

- `crates/weir-schema/src/check.rs` holds a schema's files to the form:
  the keywords both sides write, one kind of value, closed objects,
  references within the version. It lets `format` name any format and an
  integer give no bound.
- `packages/schema-effect/src/emit.ts` writes each version's TypeScript
  through Effect's `SchemaRepresentation.fromJsonSchemaMultiDocument`
  and `toCodeDocument`. Effect's import keeps `format` as an annotation
  alone, so `format: "date-time"` checks nothing. It reads `integer` as
  `Schema.Int`, which takes safe integers alone.
- `crates/weir-schema/src/tests/notes.rs` holds the test schema's
  examples and refused cases to `jsonschema`'s validator, which checks no
  format under draft 2020-12 unless it is told to. A Rust end's check of
  an event builds its validator with `should_validate_formats(true)`.
- Every format that a store's schema gives today is `date-time`. Each
  store's schema has integers with no `maximum`. weir-attach's schema of
  calls has one, `size`.

The claims this design relies on:

- `a-stores-schema-gives-only-limits-both-ends-check@13533e9c8771`, the
  rule this change proposes
- `every-pushed-event-is-checked-against-its-schema-version@744239aea589`
- `each-stores-schema-is-closed-json-schema-one-folder-per-version@88a1a1859a0b`
- `each-stores-events-have-one-schema-and-one-generator@6d8c3ff23647`
- `weir-schema-gen-builds-on-typify-and-effects-own-json-schema-import@09c7b915409a`
- `a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins@ba7d2c17c5b7`
- `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it@37ee35a78192`,
  which the risks below name
- `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`
  and `weirs-test-code-names-no-tool-either@eefaa714b65f`
- `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`

## Goals / Non-Goals

**Goals:**

- Each end takes and refuses the same instances of an event, for each
  format and each integer that a schema may give.
- A schema that the TypeScript cannot check alike is refused, by weir's
  check and by the emitter, naming its place.
- One table of cases shows each end's reading of a date-time.

**Non-Goals:**

- A check that a tool's schema is byte for byte the version that the
  cloud speaks: the review's third point of finding 6, a tool's change.
- A bound on an integer's least value. The finding names the greatest.
- Formats other than `date-time`.

## Decisions

### 1. The rule stands in weir's check of a schema and in the emitter

`check_schema` refuses a format other than `date-time`, a format beside
a `type` that is not `string`, and an integer whose `maximum` is missing
or past 9007199254740991. Each refusal names the file and the JSON
Pointer of the field, and its reason names the format. So
`weir schema check` gives these refusals with every other refusal of the
form, and the generator never meets a schema that it cannot write alike.

The emitter refuses the same, by the event's or body's name, or the
shared definition's, and the field's JSON Pointer. The emitter is what
knows which formats its TypeScript checks, and a document can reach it
by another way than `check_schema`, as its own tests do.

Only `maximum` bounds an integer. `exclusiveMaximum` alone does not: one
keyword to read keeps the rule exact at 2^53, where a number past it
loses its last digit in JavaScript.

Rejected: the emitter alone. A schema that `weir schema check` accepts
would then fail `weir schema gen`, a fault the crate gives as the
generator's own.

### 2. The TypeScript checks a date-time by a filter that the file declares

The emitter walks Effect's representation of each version before it
prints it. Each text whose annotation names `date-time` gains a filter,
whose `toCode` prints `isDateTime`. Where the format stands on a text or
null, Effect puts it on their union, and the union's text gains the
filter. The file then declares `isDateTime` before its shared
definitions, through `Schema.makeFilter`.

`isDateTime` reads a text as `jsonschema`'s `date-time` does: RFC 3339's
form, with `T` or `t`, a fraction of any length, and `Z`, `z` or an
offset of hours to 23 and minutes to 59; a day that its month holds in
the Gregorian calendar; and a second of 60 only where the time, less its
offset, is 23:59. Its words are JavaScript alone, so the cloud and the
page run it with what each file imports.

Rejected: a `pattern` in place of the format. A regular expression
cannot hold a leap second to 23:59 in UTC across each offset, so the two
ends would read such a text otherwise. It also collides with a `pattern`
that the same text gives.

### 3. weir-schema's test checks formats, as each end's check does

`validators` in `src/tests/notes.rs` builds each event's validator with
`should_validate_formats(true)`. The shared refused cases gain
`v1.NoteWritten` with `written_at` `soon` and `v2.NoteWritten` with
`revision` 9007199254740992. The new `tests/fixtures/notes/date-times.json`
lists date-times that each end takes and texts that each refuses. The
Rust test and the emitter's test each put each text in `written_at` of
the first example of `v1.NoteWritten`, and hold it to their end.

### 4. The schemas that weir keeps meet the rule

The test schema gives `author.email` the `pattern`
`^[^@\s]+@[^@\s]+$` and the link's `url` the `pattern` `^https?://`,
in place of the formats `email` and `uri`. Its version 2 gives
`revision` and `moved_from` a `maximum` of 9007199254740991.
weir-attach's `size` gains a `maximum` of 9007199254740991. The cloud
keeps no tree of the schema of calls: it compares its `host-api/v1.ts`
with what weir writes, and its TypeScript already takes no larger size.
The crate's Rust bodies carry no limit, so they do not change.

## Risks / Trade-offs

- Each tool's store schema has integers with no `maximum`, and the cloud
  marks each of their versions spoken. `weir schema check` refuses them
  once a tool moves its pin of weir. Giving a spoken version a `maximum`
  changes its tree, which
  `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`
  rules out. The `maximum` refuses nothing that the cloud's TypeScript
  takes today. How each tool's spoken versions meet the rule is a
  decision for the person, outside this change.
- An integer below −(2^53 − 1) still reads otherwise at each end where
  its schema gives no `minimum`. In the stores' schemas today, each
  `priority` gives no `minimum`, and each other integer gives one of 0
  or more.
- The emitter walks Effect's representations by their `_tag`,
  `annotations` and `checks`. A release of `effect` that moves where the
  format's annotation stands would leave a date-time unchecked. The
  committed TypeScript, which the emitter's test holds byte for byte,
  and the refused date-times would both fail.
