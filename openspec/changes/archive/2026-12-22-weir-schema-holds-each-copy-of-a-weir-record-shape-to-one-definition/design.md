# Design

## Context

See proposal.md for why. The cloud defines each store's schema, and
weir's one generator reads it
(`each-stores-events-have-one-schema-and-one-generator@2a5befe0d29a`).
`check_schema` in `crates/weir-schema/src/check.rs` reads a store's
tree whole and gives every refusal at once. `generate` and `check`
read every schema through it, and so do `weir schema gen`,
`weir schema check` and each tool that calls `weir-schema` in-process
from its gate. `stable` and `compare_sets` hold each stable version to
growth, over the parsed files with their notes taken out
(`weir-checks-and-publishes-each-schema-set@e9b201b3e2d8`).
`beta_check` compares the files' bytes, and `publish` runs
`compare_sets` and `beta_check`. None of them runs `check_schema`.

`weir-delivery` alone gives the fields of a delivery's four events
(`weir-delivery-alone-spells-a-deliverys-records@714e5d3e55eb`,
`a-deliverys-records-name-four-formats@007c702ce988`). It spells them in
JSON through private serde structs, and its parse functions hold each
value's rule: a key, a reader and a way each one line, a message never
empty, a time RFC 3339 with its offset, and a delivery's readers at
least one and none named twice. No JSON Schema of the records is in
weir.

The cloud's stores of flume and sluice each hold the four events in
`v4`, a released version of each. sluice's copies, read with their
references in place and their notes left out, give the rules that
`weir-delivery` reads. flume's give `maxLength` to `key`, `reader` and
`message`, a pattern of its own to `by`, and no one-line pattern.

The claims that bind the files this change touches, beside those named
in each decision: `a-capability-is-built-once-in-the-context-responsible-for-it@978c1dd5fda6`,
`a-code-comment-says-its-point-or-names-a-claim@78105795d12c`,
`no-crate-keeps-state-or-outlives-its-call@b1554fa01d59`,
`weirs-code-names-no-tool-of-the-family-and-no-source@3e9d1926a474`,
`logic-is-tested-as-units-and-few-tests-run-the-binary@85a7e3da7f26`,
`each-part-is-a-moon-project@561ca40fb85c`,
`one-task-per-check@1c550fb50c1d`,
`every-gate-task-leaves-out-what-git-ignores@86a18985a610` and
`a-tools-dependencies-leave-its-license-free@2803a3e46579`.

## Goals / Non-Goals

**Goals:**

- One definition of each of `weir-delivery`'s four records, in
  `weir-delivery`, proved to agree with its reads.
- `check_schema` holds each store's newest copy of a weir record to
  that definition, and names each difference by file, place, format
  and keyword.
- Each rule proved as a unit, over trees in memory.

**Non-Goals:**

- The cloud's fix of flume's copies, and each tool's move to this weir.
  Each is a change in its own repository.
- A version's names of the events it replaces or drops
  (`each-schema-version-holds-only-what-it-adds-replaces-or-drops@e6fc32f2c279`).
  The check reads the newest version that holds a name, and takes no
  list of replaced events.
- The set compare, the stable check, the beta check and the publish.
  Each holds a version to an earlier state of itself and runs no
  `check_schema`, so a released copy that differs stays comparable and
  publishable.
- A schema of calls. The invariant binds a store's schema.
- A reader named twice, or a leap second on a day that ends no month,
  in a definition. No keyword both sides write gives either rule, so
  `weir-delivery` alone refuses each, as it does today.
- The TypeScript emitter. It writes only from a schema that
  `check_schema` accepted.

## Decisions

Each decision rests on
`each-stores-copy-of-a-weir-record-shape-is-held-to-weirs-one-definition@6ae524ec1f3f`,
proposed. It amends
`each-stores-copy-of-a-weir-record-shape-is-held-to-weirs-one-definition@7eace0ca9bce`
so that the check holds each event's newest copy (D4). Each doc comment
of the change names the claim by its name.

### D1. The definitions are JSON Schema files of weir-delivery

`crates/weir-delivery/definitions/` holds `Delivery.schema.json`,
`Handover.schema.json`, `Confirmation.schema.json` and
`Known.schema.json`, each named for its event's name in a store. Each
is closed JSON Schema of draft 2020-12: `type: "object"`,
`additionalProperties: false`, each field of its format in `properties`
and in `required`, in the order that `json.rs`'s `fields_of` gives, and
`format` fixed by `const`. Each field is given in place, with no `$ref`
and no `$defs`, and no `x-permission`, which is each store's own. Notes
are free.

- A key, a reader and a way: `{"type": "string", "pattern":
  "^[^ \\t\\r\\n]([^\\r\\n]*[^ \\t\\r\\n])?$"}`, one line, never empty,
  with no space or tab at either end, as `text.rs`'s `line` reads it.
- A message: `{"type": "string", "minLength": 1}`.
- A time: `{"type": "string", "format": "date-time"}`.
- A delivery's readers: `{"type": "array", "minItems": 1, "items": <a
  reader>}`.

`src/definitions.rs` exports `DEFINITIONS: [&str; 4]`, the text of each
file by `include_str!`, and its doc says that each names its format in
`properties.format.const`. `lib.rs` re-exports it.

- Not taken: the files in `weir-schema`. Delivery's fields would then
  be spelled in a second crate, which
  `weir-delivery-alone-spells-a-deliverys-records` forbids.
- Not taken: a schema derived from the Rust by `schemars`. The line
  structs hold `String`, and the one-line rule lives in parse
  functions, so a derived schema carries no pattern.
- Not taken: a crate of records of its own. It splits a record's fields
  over two crates, and adds a project and a pin for four files.

### D2. weir-delivery's tests hold its reads to its definitions

`src/tests/definitions.rs` holds each scenario of delivery-records'
two new requirements. It checks each value through `weir-instance`,
weir's one check of a value against its version
(`weir-instance-holds-the-one-check-of-a-value-against-its-version@a811e75b8816`),
giving each definition as the one file of a version 1. `weir-instance`
joins the crate's dev-dependencies. A property test of `proptest`
gives any text as a key, a reader and a way, and holds that the parse
of `Key`, `Reader` and `Way` accepts it exactly where the definition's
field accepts it. Another test holds each definition's `required` and
property names to `fields_of` of its format.

Property tests hold a time the same way. The `time` crate reads other
characters than `T` between a date and a time, such as a space, and
`date-time` refuses them, so an event spelled with such a time would fail
its definition. `Time::parse` refuses them, as RFC 3339's grammar does.
`date-time` passes a leap second at the end of any day in UTC, and
`Time::parse` reads one only at the end of a month. No keyword both sides
write gives that rule, so `weir-delivery` alone refuses it.

The scenario "A store can hold each definition" is proved in
`weir-schema`'s tests, since `weir-delivery` cannot build `weir-schema`
without a cycle.

### D3. weir-schema reads the definitions from weir-delivery

`weir-delivery` joins `weir-schema`'s dependencies.
`crates/weir-schema/src/records.rs` gives the definitions by format,
read from `weir_delivery::DEFINITIONS`, each in its shape (D5). The list
holds every crate of weir whose records a store holds. A record of
another crate joins it with that crate's own definitions. A definition
that is no JSON, or names no format, is a fault of weir, and the tests
of D6 hold each to read.

- Not taken: the caller passes the definitions to `check_schema`. A tool
  that calls `weir-schema` in-process could pass none, and the invariant
  gives the hold to weir-schema's check itself
  (`a-capability-is-built-once-in-the-context-responsible-for-it`).

### D4. The check holds each event's newest copy

For each event's name in a store's schema, the copy is the event in
the highest version that holds the name: the copy that a host writes. A
copy names a weir format where its `format` property, read in place
(D5), gives `const` a text `weir-<record>/<major>`: `<record>` one or
more words of lowercase letters joined by hyphens, `<major>` a whole
number from 1, with no leading zero
(`every-record-names-its-format-and-major@ee7b4c0dedc1`). Such a copy is
held to weir's definition of the format, and refused where weir defines
none. An event in a lower version of the same name is not held.

The invariant's accepted version holds every copy, and two stores whose
copies differ break it. This design departs from it for an older copy.
A released version only grows
(`a-released-schema-version-only-grows@7420e75352dd`), and flume's `v4`
is released with copies that differ, so every copy held would refuse
flume's store for good. A store fixes a copy by a new version that
replaces the event
(`each-schema-version-holds-only-what-it-adds-replaces-or-drops@e6fc32f2c279`),
and the replaced copy stays for the events that the log holds. The
invariant's proposed version, named at the head of the decisions, says
so, and waits on the person.

- Not taken: every copy. No store could fix a released copy, so the
  check would refuse flume's schema whatever its next version holds.
- Not taken: only the versions that a stable set lacks, held at the set
  compare. flume's `v4.Delivery` is released, so its hosts write the
  copy that differs and the check never holds it.

### D5. A copy and a definition compare by their shape

`records.rs` reads a schema's shape, the same way for a copy and a
definition:

- Each subschema that gives `$ref` and only notes beside it is the
  definition it names, in its version's `shared.schema.json`, read in
  its shape. A shared definition's own `#/$defs/<name>` reads the same
  way. A `$ref` beside another keyword stays as written.
- Each note, `title`, `description`, `$comment` and `examples`, leaves
  each subschema. A subschema is a place where `check.rs`'s
  `subschemas` walks, so a property named `description` stays.
- The root's `$schema` and `x-permission` leave.
- Each `required` is its names in name order.

It then walks the two shapes together, from the root, and gives each
difference at the place of the subschema in the copy:

- a keyword that one gives and the other does not, naming it;
- a keyword whose values differ, other than `properties`, `items`,
  `additionalProperties` and `oneOf`, naming it with both values;
- a member of `properties` in one alone, at `/properties/<name>`;
- `items`, `additionalProperties` and each member of `properties`,
  walked where both give a subschema; and `oneOf` walked item by item
  where both give as many, and differing at `/oneOf` where they do not.

The place is the copy's own as it reads in place. A difference inside a
shared definition is named at the event's file and at the place of the
property that refers to it, such as `/properties/key`, since one shared
definition serves several events. Each refusal names the format, the
keyword or the property, and says which side gives what. Its words are
the code's, as each refusal of `check.rs` is.

### D6. check_schema holds the copies after the form

`check_schema` calls `records::hold` for a store's schema after
`one_variant_each`, with the versions read and the refusals so far. A
version's folder breaks the form where a refusal names the folder
`v<N>` or a file under `v<N>/`. `hold` compares no copy of such a
version, since its refusals stand already. The refusals of the copies
join the others and sort with them, so a schema is still refused once,
whole. A schema of calls is not held.

So `weir schema gen`, `weir schema check` and each in-process caller
refuse a store's schema whose newest copy differs, and generate nothing
from it. `weir`'s command and its usage change in no word.

The unit tests are in `crates/weir-schema/src/tests/records.rs`. Each
builds a store's tree in memory from weir's own definitions, through
`weir_delivery::DEFINITIONS`, with a permission and its notes, so no
test spells delivery's fields a second time. A copy that differs is the
definition with one keyword changed, such as `maxLength` 12000 at
`/properties/message`. No test names a tool of the family.

## Risks / Trade-offs

- [A tool whose pinned set's newest copies differ cannot generate with
  this weir] → The cloud's change adds the version that replaces them
  first, and the tool moves its weir pin with a pinned set that holds
  it (`a-tool-builds-each-schema-only-from-its-pinned-set@1efdfff8b3be`).
  sluice's copies match already.
- [One shared definition that differs gives a refusal at each event
  that refers to it] → Each names its file, its place, the format and
  the keyword, so the one cause reads at once.
- [The JSON Schema files and the parse functions of weir-delivery can
  drift] → Its tests hold them to each other, the one-line rule by a
  property test over any text.
- [weir-schema now builds weir-delivery, weir-capture, weir-policy and
  weir-cadence] → Each is a crate of the workspace, so no package joins
  the registry's list and `deny.toml` stays as it is.

## Migration Plan

1. weir lands the change, and timber publishes its version.
2. The cloud's change moves its weir pin, and adds a version of flume's
   store that replaces `Delivery`, `Handover`, `Confirmation` and
   `Known` with copies of weir's definitions. One change does both,
   since its gate's `weir schema check` refuses the store's folder of
   today.
3. The cloud publishes the set to `beta` and then `stable`, as each set
   goes.
4. flume moves its pinned set and its weir pin in one change.

To roll back, a tool or the cloud pins a revision of weir before this
change.
