# Design

## Context

See proposal.md for why. Four parts of the code decide what a host does
with an event that holds a property its pinned set lacks:

- `weir_instance::check` holds a value to its file, closed. It is the one
  check of a value against its version
  (`weir-instance-holds-the-one-check-of-a-value-against-its-version@a811e75b8816`).
- The generated `Event::read` calls it before it reads the arguments into
  the type, so it refuses the event.
- LiveStore fills a store's tables through the event's type alone:
  `EventDef::decode` in `livestore-schema` is `serde_json::from_value`.
  typify writes `deny_unknown_fields` on each struct and each tagged enum
  of a closed schema, so a pulled event with such a property fails its
  materializer and stops the store's leader.
- `weir_resident::check::check` holds each event of a commit to `Spoken`,
  whose `versions` are numbers.

A store's tables file is named by the tool's build, through the default
of the table `build`, and a tool's build names its root tree, which holds
the pin of its set
(`a-copy-names-its-build-by-the-default-of-an-empty-build-table@b6f5af0b5944`,
`a-stores-build-is-a-digest-of-the-code-that-fills-its-tables@ea34c670557c`).
So a tool that takes a new set opens its stores with a new build, and
LiveStore builds their tables again from the log.

The claims that bind the files this change touches, beside those named
above and in each decision:
`a-stores-generated-event-is-checked-and-names-a-later-version-in-its-variant@53fa238b6479`,
`every-pushed-event-is-checked-against-its-schema-version@744239aea589`,
`no-crate-keeps-state-or-outlives-its-call@b1554fa01d59`,
`a-capability-is-built-once-in-the-context-responsible-for-it@978c1dd5fda6`,
`a-code-comment-says-its-point-or-names-a-claim@78105795d12c`,
`weirs-code-names-no-tool-of-the-family-and-no-source@3e9d1926a474`,
`weirs-test-code-names-no-tool-either@eefaa714b65f`,
`logic-is-tested-as-units-and-few-tests-run-the-binary@85a7e3da7f26` and
`a-rule-over-every-input-is-one-property-test@e907c4f925b9`.

## Goals / Non-Goals

**Goals:**

- Each way that a host reads a store's event ignores a property that its
  set lacks: `Event::read`, the written form of an `Event`, and
  LiveStore's decode for a materializer.
- Each way that a host commits an event stays closed, weir's own loss
  entry among them.
- One list of event names says what the cloud speaks.

**Non-Goals:**

- An event whose name the set lacks. A reader meets it as
  `each-event-is-critical-unless-its-schema-marks-it-skippable@1784b1d74f9f`
  says, and this change alters nothing of it.
- The TypeScript. The emitter's Effect Schema drops a property that it
  does not name unless its caller asks for an error, so a
  reader decodes with its default and a check asks for the error, as the
  emitter's tests do. The emitter writes the same bytes.
- A schema of calls. Its bodies stay closed at each end, and the spec
  `call-schema` holds that.
- `Entry::read` in `restored.rs`, the read of a loss entry. weir alone
  spells the entry's fields, so no store's set adds one.
- `weir-delivery`'s reads of its records. A tool gives them what its
  generated read gave, which holds only properties that its set has.

## Decisions

### D1. weir-instance gives the read beside the check

`weir_instance::read(versions, name, value: Value) -> Result<Value,
Refused>` finds the file as `check` does, leaves out each property that
the file lacks, checks what remains with the same validator, and gives
it. `check` and `read` share the lookup and the build of the validator,
so the two refuse alike.

The walk that leaves properties out follows the forms that a store's
schema may use (the spec `store-schema`), from the file's root with the
value:

- `$ref`: the definition it names, in the version's
  `shared.schema.json`, whether the reference stands in the event's file
  or in the shared file itself. The other keywords beside it are walked
  too.
- `properties` with `additionalProperties: false`: an object loses each
  property not named, and each property that remains is walked with its
  own schema.
- `additionalProperties` as a schema: each value of the map is walked,
  and no key is lost.
- `items`: each item is walked.
- `oneOf`: the one object whose every `const` property equals the
  value's is walked. Where none does, the value stays as it is, and the
  check refuses it.

A place that has another form, or a value of another kind than its
schema's, stays as it is. The check of the rest then decides, so the walk
can never make an event pass that the closed file refuses for more than a
property it lacks. The generator refuses a shared definition that refers
to itself, so the walk ends.

- Not taken: read the arguments into the open type, write them back and
  check that. A missing or a wrong field then fails in serde, whose words
  quote the value and name no place, and the spec asks for each failure
  of the check.
- Not taken: the check's own `additionalProperties` failures, taken out
  one by one. Inside a `oneOf` the validator gives one failure for the
  whole union.
- Not taken: the walk in `weir-schema`, written into each tool's Rust. It
  puts a second reader of the schema's form in each tool.

### D2. A store's generated types ignore what they do not name

`module` in `rust.rs` takes `deny_unknown_fields` out of the `serde`
attribute of each struct and each enum that typify wrote, for a store's
schema alone, on the parsed file where `derive_first` runs. The
attribute goes whole where nothing else is in it, and
`tag = "<tag>"` stays. serde then ignores a field that the type does not
name, so LiveStore's decode of a pulled event reads it.

The types carry no limit, as today, so LiveStore's decode checks a
property's shape and no limit. The object checked the event at its push
(`every-pushed-event-is-checked-against-its-schema-version`).

- Not taken: leave `additionalProperties: false` out of what typify
  reads. typify chooses between a struct and a map by that keyword, so
  the shape of a type could change with it.
- Not taken: a decoder of weir's own between LiveStore and the type.
  LiveStore's `EventDef` takes no decoder.

### D3. Event reads through the read, and commits through the check

`Event::read` calls `weir_instance::read` with the module's `SCHEMA` and
matches the name over what it gives. The written form reads through
`Event::read`, and its own two fields stay closed: a third field beside
`name` and `args` is no property of an event. `Event::check` and
`Event::input` stay as they are.

An `Event` holds no property that its version lacks, so its input holds
none. A tool that makes an event from another program's JSON to commit it
must not drop a property that the writer meant. So the doc of `read` says
that it is for an event that a store gave, and that a writer holds its
JSON to `check` first.

- Not taken: a second maker on `Event` for a writer. `check` is there,
  and no tool needs two calls to become one.

### D4. The loss entry is checked before the tool makes it

A tool gives weir its maker of a loss entry's input,
`Event::read(name, args)` and then `input` (`Lost::input`). With an open
read, an event that lacks `ledger` would drop the field and commit an
entry that names no ledger head, which the closed check then takes. So
`recorded` in `restored.rs` holds `entry.args()` to the store's
`spoken.check` before it calls the maker, through a `pub(crate)` method
of `OpenStore`, and refuses with `OpenError::Entry` as it does for a
refused commit. The commit then checks the input again, as it does each
event.

### D5. Spoken lists event names

`Spoken { names: &'static [&'static str], check, makers }`. A tool gives
`NAMES` of its generated Rust, the names of the set that it pins, which
its gate holds to the cloud's
(`weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store@af7d6c0dd600`,
`each-tool-offers-only-schema-versions-the-cloud-speaks@b31e31f4711e`).
The commit checks the size, then that `names` holds the event's name,
then the arguments, then the maker. `version_of` goes, since a name of
another form is simply not in the list.

`Unfit::Unspoken` holds nothing: the refused commit already names the
event. Its words are that the event's name is none of the event names
that the cloud speaks for the store. An event that the set lacks is now
refused there, before the check of its arguments.

- Not taken: `versions` kept beside `names`. A number that names no fixed
  set of events would stand for a check that it does not make.
- Not taken: `names` read from the generated check. `check` answers for a
  value, and the tests of `weir-resident` give a check of their own.

`weir_ledger::spoken` gives `events::NAMES`, and `SPOKEN` goes. The test
that held `SPOKEN` to the pinned copy's marks holds the names to them:
each event of each version marked stable, and no other. A pinned copy
that holds a beta version then fails the test, as it does today.

### D6. A new set needs no code, and one test proves it

A tool's new set comes with a new build (Context), and one leader holds a
store on its host, so no process reads tables that another set filled
while they are open. The change adds the proof in weir-resident: a copy
pulls an event with a property from the kit's fake cloud, whose log is
the test's own, and is opened again with a new build whose schema holds
the property.

- Not taken: the set's digest in the build's name. A tool cannot take a
  new set without a new root tree, and the build's name has one form for
  each store (`a-stores-build-is-a-digest-of-the-code-that-fills-its-tables`).

### D7. What this change shares with the change of the record shapes

`weir-schema-holds-each-copy-of-a-weir-record-shape-to-one-definition` is
built on the same bolt. The two touch no spec in common and no source
file in common but these:

- `crates/weir-schema/src/lib.rs` and `crates/weir-schema/Cargo.toml`:
  that change adds the module `records`, a paragraph of the crate's doc
  and words of the description. This one changes the sentence of the doc
  about `Event`, and leaves `Cargo.toml` alone.
- `Cargo.lock`: each adds a line to a crate's dependencies.

They meet at a tool that takes this weir. That change refuses to generate
from a set whose newest copy of a weir record differs from weir's
definition, and the cloud answers it with a new version of flume's store.
This change makes each tool generate its Rust again. So flume generates
only from a set that holds that new version. Nothing here depends on the
version: flume's `Spoken` takes the new names with its new `NAMES`, and a
host on an older set meets the new version's events as unknown events, by
their names, and not through this read.

## Risks / Trade-offs

- [A reader acts on an event without knowing of a property that changes
  its meaning] → A stable version gains only a property that no event
  requires, and a change of meaning takes a new version
  (`a-released-schema-version-only-grows@7420e75352dd`). The ledger's
  reader computes each entry's digest, and the head's root, over the
  event as the log holds it.
- [A tool commits what it read through `Event::read` and drops a
  property] → D3's doc says which call a writer makes, and weir's own one
  case holds to it (D4).
- [Each tool's build breaks at `Spoken`] → The compiler names the field,
  and `NAMES` stands in the module where `VERSIONS` does.
- [The read walks the schema as well as checking it] → A file is small,
  and the check builds its validator at each call already.

## Migration Plan

1. The bolt lands both changes, and timber publishes weir's version.
2. Each tool that opens a store moves its weir pin, runs `weir schema
   gen` on its pinned set, and gives `NAMES` in its `Spoken`, in one
   change. flume does so with a set that holds the new version of its
   store (D7).

To roll back, a tool pins the revision of weir before the bolt. Its log
is the same in both, and its tables are built again for its build.
