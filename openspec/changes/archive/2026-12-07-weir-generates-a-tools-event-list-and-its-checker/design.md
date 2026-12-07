# Design

## Context

See proposal.md, "Why". The tree as it stands:

- `weir-schema` reads a schema (`src/tree.rs`, `src/check.rs`) and
  writes its Rust (`src/rust.rs`): `mod.rs`, which declares
  `pub mod v<N>;` for each version, and `v<N>.rs`, typify's types with
  no limit. `src/compare.rs` holds a folder to what the generator
  writes, byte for byte, for `mod.rs` and each `v<N>.rs` alone.
- Nothing in weir checks a value against its version at run time. Four
  hand-written copies of that check stand: `weir-attach`'s
  `src/bodies.rs`, `weir-schema`'s test helper `holds_its_instances` in
  `src/tests/notes.rs`, and two in the first store's tool, one for its
  events and one for its socket's messages. Each embeds the schema's
  files by `include_str!`, lists them by hand, and resolves
  `shared.schema.json` in its own way. One checks `format`; the others
  do not.
- The tool's list of events is a hand-written enum with a variant for
  each event of each version, its names, its reader by name, and its
  LiveStore input. Its later version's `StageEnded` is the variant
  `V2StageEnded`.
- `tests/fixtures/notes` (a store's schema, versions 1 and 2) and
  `tests/fixtures/greetings` (a schema of calls) each hold a
  `refused.json` of instances that the JSON Schema refuses, by name.
  `tests/livestore.rs` and `tests/greetings.rs` build the committed Rust
  of each.

The claims this design relies on:

- `each-stores-events-have-one-schema-and-one-generator@6d8c3ff23647`
- `each-stores-schema-is-closed-json-schema-one-folder-per-version@88a1a1859a0b`
- `a-stores-schema-holds-one-file-for-each-event-with-its-permission@75985c6e943b`
- `weir-schema-gen-builds-on-typify-and-effects-own-json-schema-import@09c7b915409a`
- `a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins@ba7d2c17c5b7`
- `every-pushed-event-is-checked-against-its-schema-version@744239aea589`
- `a-refused-push-waits-on-its-copy-and-is-shown@9d364b2a05c5`, whose
  "each tool checks before it commits an event what the object checks"
  the generated `Event` keeps
- `a-stores-schema-gives-only-limits-both-ends-check@13533e9c8771`,
  proposed: the check holds `date-time` as the object does
- `no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1` and
  `a-builds-table-of-fixed-bytes-is-no-state@35765814e0d7`
- `no-record-of-weirs-holds-a-secret@7e353b9f1b8d`
- `each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision@ac0289e9480d`
- `each-part-is-a-moon-project@561ca40fb85c`,
  `one-task-per-check@1c550fb50c1d` and
  `every-gate-task-leaves-out-what-git-ignores@86a18985a610`
- `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`
  and `weirs-test-code-names-no-tool-either@eefaa714b65f`
- `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`
  and `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`

This design proposes two decisions to Boom, each caused by
`each-stores-events-have-one-schema-and-one-generator`:
`weir-instance-holds-the-one-check-of-a-value-against-its-version`
(decisions 1 to 3) and
`a-stores-generated-event-is-checked-and-names-a-later-version-in-its-variant`
(decisions 5 and 6).

## Goals / Non-Goals

**Goals:**

- A tool that regenerates its Rust gets its list of versions and events,
  its `Event`, and the check of a value against its version, and keeps
  no file list and no checker of its own.
- weir holds one check of a value against its version, and its own
  callers, `weir-attach` and `weir-schema`'s tests, use it.

**Non-Goals:**

- The TypeScript. The cloud's end already reads `events` and
  `permissions`, and Effect Schema checks there.
- Each tool's move to the generated Rust. That is the tool's change
  when it takes weir's revision.
- A check inside `weir-resident`'s `commit`, which takes LiveStore's
  `EventInput` and knows no schema. The check sits where the tool
  makes the input, in the generated `Event`.
- The rules of `a-stores-schema-gives-only-limits-both-ends-check` on
  which formats and integers a schema may give. Their fix is apart.
- The meaning of an event, such as the place it names. A tool writes it
  in its own `impl Event`, beside the generated module in its crate.

## Decisions

### 1. One checker, in a new crate `weir-instance`

`weir-instance` holds the check of an instance against its version,
"instance" as JSON Schema names the value it checks. Its surface:

```rust
pub struct Version<'a> {
    pub number: u32,
    pub shared: Option<&'a str>,        // shared.schema.json's text
    pub files: &'a [(&'a str, &'a str)], // (<Name>, its file's text)
}
pub fn check(versions: &[Version<'_>], name: &str, value: &Value)
    -> Result<(), Refused>;
pub enum Refused {
    Unknown { name: String },                        // no such file
    Failed { name: String, failures: Vec<Failure> }, // the file refuses
    Unbuilt { name: String, why: String },           // the file does not build
    Unread { name: String },                         // see decision 6
}
pub struct Failure { pub at: String, pub keyword: String }
```

`check` builds the named file's validator with draft 2020-12, format
checks on, and a registry that holds the version's
`shared.schema.json` at `json-schema:///v<N>/shared.schema.json`, the
file's own base being `json-schema:///v<N>/<Name>.schema.json`, as
`holds_its_instances` does today. jsonschema is built with no default
feature, so no reference is fetched. Failures are sorted by place and
then keyword, each once. `Refused`'s `Display` and `Debug` give names,
places and keywords alone: `Unbuilt`'s `why` is jsonschema's words on
the file, never on the value. The crate depends on `jsonschema` and
`serde_json`, and on no other crate of weir.

Options not taken:

- The generator inlines a checker over `jsonschema` into each tool.
  Each tool would build the generated code against its own jsonschema,
  and the check would be copied into every tool's tree.
- The checker in `weir-schema` behind a feature. A tool would take a
  crate whose default build holds typify, syn and the generator, and
  each feature set is one more build to check.

### 2. The check builds its validator at each call and keeps nothing

`check` is a function of its versions, its name and its value
(`no-crate-keeps-state-or-outlives-its-call`). It builds one validator
for the one file it needs, at each call. The generated Rust holds no
static and no cache.

Option not taken: a `OnceLock` of built validators in the generated
module. In `weir-attach`, that is a weir crate keeping state at run
time, which `a-builds-table-of-fixed-bytes-is-no-state` does not cover:
that decision is about bytes a build writes, not a table built at run
time. One small schema built per check costs little against the rates
at which a tool commits events, sends calls and reads its socket.

### 3. Each version's module holds its files' text

Each `v<N>.rs` ends with
`pub const SCHEMA: ::weir_instance::Version<'static>`, whose `files`
hold each event's or body's `<Name>` and file text, ordered by name,
and whose `shared` holds `shared.schema.json`'s text. Each text is the
file's bytes as the folder holds them, written as an escaped Rust
string literal. The name `SCHEMA` cannot meet a type of typify's,
which are in camel case.

Options not taken: `include_str!` of a path back to the schema, which
puts a path in the file and ties the bytes to the tool's layout; and a
compact form of each file, which gains nothing, since the check
compares bytes.

A version's text in `v<N>.rs` makes the existing check fail where any
file of the version changed, a limit alone among them. No new file is
written, so `compare`'s rule of which files are the generator's is
unchanged.

### 4. What `mod.rs` holds

After its comment and `pub mod v<N>;` lines, `mod.rs` holds, for both
forms:

- `#![allow(dead_code, missing_docs, clippy::all, clippy::pedantic,
  clippy::nursery)]` at its top, after the comment, since a tool uses
  some of what it holds;
- `pub const VERSIONS: &[u32]`, in order;
- `pub const NAMES: &[&str]`, each `v<N>.<Name>` by version and then by
  name;
- `const SCHEMA: &[::weir_instance::Version<'static>]`, each version's
  `SCHEMA`;
- `pub fn check(name: &str, args: &::serde_json::Value) ->
  Result<(), ::weir_instance::Refused>`, which calls
  `::weir_instance::check(SCHEMA, name, args)`.

A store's `mod.rs` holds `Event` too (decisions 5 and 6). The parts are
written by weir's own tokens through `quote` and `prettyplease`, as
`mod.rs` is written today.

### 5. A later version's event takes its version in its variant

`Event`'s variant is `<Name>` in the lowest version that holds
`<Name>`, and `V<N><Name>` in each later version `<N>` that holds it.
Adding a version never renames a variant, and the tool's own variants
keep the names its code uses today. `check_schema` refuses a store's
schema where two events take one variant, such as `v1.V2NoteWritten`
beside `v2.NoteWritten`, so the generator never writes an enum that
does not build. The refusal is a schema's refusal like the others: its
file is the later event's, and it names both events.

Option not taken: `V<N><Name>` for every event. No two could meet, but
each tool's code would rename every variant, and `V1` would stand on
each event of the version that most code reads.

### 6. `Event` reads and gives LiveStore's input only once checked

A store's `mod.rs` declares:

- `pub enum Event { <Variant>(v<N>::<Name>), ... }`, deriving `Clone`
  and `Debug`, and `From<v<N>::<Name>> for Event` for each event;
- `Event::NAMES`, the same list as `NAMES`;
- `name(&self) -> &'static str`, `version(&self) -> u32` and
  `args(&self) -> Value`, the JSON that the event's type writes;
- `check(&self) -> Result<(), Refused>`, its args held to its version;
- `read(name: &str, args: Value) -> Result<Event, Refused>`: `Unknown`
  for a name of no event, the check's refusal where it refuses, and
  only then serde's read into the type. A read that fails after the
  check passes is `Unread`, a fault of weir's generator, and gives no
  word of serde's, since serde's words quote the value;
- `input(&self) -> Result<::livestore_schema::EventInput, Refused>`,
  the check and then LiveStore's input;
- `PartialEq` and `Eq` by name and args;
- `Serialize` as `{"name": ..., "args": ...}`, and `Deserialize` of the
  same form through `read`.

A type made in Rust can break a limit, since the types carry none.
`input` is where a tool's commit gets its input, so a tool checks
before it commits what the object checks
(`a-refused-push-waits-on-its-copy-and-is-shown`).

Option not taken: a separate `checked_input` beside an unchecked
`input`. A tool would keep a way to commit an event the object will
refuse for good.

### 7. weir's own callers use the check

- `weir-attach`'s `Body` stays the crate's choice of a body, with its
  `name`. `Body::schema` and the hand-written `check` go:
  `bodies.rs`'s `check(body, value)` calls the generated
  `written::check` with `v1.<Name>`, and turns a refusal into the words
  it gives today, `<Name> is not of its schema of version 1: <place>
  fails `<keyword>`, ...`, so no call's words change.
- `weir-schema`'s `holds_its_instances` holds each example and each
  refused instance through `weir_instance::check`, with the versions
  read from the fixture's folder. Format checks are then on for the
  fixtures too.
- `weir-schema` takes `weir-instance` as a dev-dependency, to build the
  fixtures' Rust and to hold their instances. The generator itself
  writes `::weir_instance` as text and does not depend on it.
- `weir-resident`'s test store, `tests/fixtures/test-store/rust`, is
  written again, and `weir-resident` takes `weir-instance` as a
  dev-dependency to build it.

### 8. The new crate in the tree

`crates/weir-instance` joins `members`, the crate list at the top of
`Cargo.toml`, and README's table of crates. Its moon project,
`instance`, has `format`, `lint`, `typecheck`, `test` and
`test-files`, as `weir-bounded`'s are. The `format`, `lint`,
`typecheck` and `test` tasks of `schema`, `attach` and `resident` add
`/crates/weir-instance/**/*` to their inputs. Its tests are unit tests
in `src/tests/`, with small versions written in the test, and one table
of refused values (`wrong-input-is-one-table-of-cases-for-each-input`),
and `src/tests/names.rs` reads its whole source for a tool's name.

## Risks / Trade-offs

- [A tool's build breaks when it takes weir's revision: the generated
  Rust needs `weir-instance` and `serde_json`] → The proposal marks it
  **BREAKING**. The tool adds both when it regenerates, and its check
  of the generated Rust fails until it does.
- [A check builds its validator at each call] → A schema's file is
  small, and no caller checks in a tight loop. A caller that does
  can keep a validator of its own; weir's check stays a function.
- [Format checks turn on where they were off: the fixtures' instances]
  → `weir-attach`'s schema gives no `format`. The notes fixture gives
  `date-time`, `uri` and `email`, and its examples' values are of each
  format; the task that moves `holds_its_instances` runs those tests,
  and an example that a format refuses is a fixture to fix there.
- [`mod.rs` and each `v<N>.rs` grow by the schema's text] → They are
  generated, never read by hand, and compared byte for byte.
- [The variant rule refuses a schema that some tool holds] → It refuses
  only a `V<N><Name>` event beside `<Name>` in version `<N>`, which no
  schema in the family holds.

## Migration Plan

A tool that takes this weir revision runs `weir schema gen` again,
adds `weir-instance` and `serde_json` to its crate, replaces its
hand-written list, file table and checker with the generated `Event`,
`NAMES` and `check`, and keeps its own `impl Event` for what its events
mean. A rollback of weir is a revert of its commits; a tool on an older
revision is unaffected.
