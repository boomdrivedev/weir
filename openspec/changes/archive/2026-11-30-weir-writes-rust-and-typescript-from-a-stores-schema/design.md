# Design

## Context

See proposal.md for why. This section holds what shapes the approach.

**LiveStore's Rust client.** It is experimental, in livestore-contrib
(`livestorejs/livestore-contrib`, Apache-2.0, `rust/crates`). This design
reads it at `a5346d4ac60f9046f39a10353dbe199e20703e39`, its main of
2026-11-25. No crate of it is on crates.io, so a caller takes it by git
revision. Its workspace is edition 2024 with `rust-version = "1.99"`.
An event is a serde struct that derives `livestore_schema::Event`, with
`#[event(name = "v1.TodoCreated")]` (`livestore-todomvc`, the examples
under `rust/examples`). The derive builds the event's definition from
each field's type through the trait `livestore_schema::SchemaType`.
`SchemaType` covers `String`, `bool`, the integers, `f32` and `f64`,
`DateFromString`, `serde_json::Value`, `Option`, `Vec`, and `HashMap` and
`BTreeMap` keyed by `String`. Any other field type needs its own impl.
The derive reads each field's wire name from `#[serde(rename)]` or the
struct's `rename_all`. The Rust client's event hashes stay on the device
and need not equal TypeScript's (its `01-schema` spec). So the Rust and
the TypeScript must agree on each event's name and wire form alone.

**LiveStore's TypeScript.** `@livestore/livestore` 0.5.1 defines an event
with `Events.synced({ name, schema })`, where `schema` is an Effect
Schema, and re-exports `Schema`. It takes `effect` `^4.1.4` as a peer,
so the project's own `effect` is the one it runs on.

**Effect's own import of JSON Schema.** `effect` 4 holds
`SchemaRepresentation.fromJsonSchemaMultiDocument`, which imports draft
2020-12 roots that share definitions, and, through 4.1.4,
`toCodeDocument`, which prints an Effect Schema's TypeScript source. From
4.1.5 its `Codegen` module prints that source in its place. The cloud's spike of 2026-11
(`design/research/effect-spike` in boomdrive-cloud) imported the runner's
protocol this way, and Effect's decoder agreed with Ajv on all 34 of its
cases. The import takes only local references, `#/$defs/<name>`. It
rejects a standard keyword that it cannot translate, naming it. It
refuses a `pattern` unless the caller passes `patterns: "apply"`.

**The cloud's pins.** boomdrive-cloud pins Node 26.13.0, pnpm 12.16.1,
TypeScript 7.0.2 and `effect` 4.1.2, and formats and lints its
TypeScript and JSON with Biome from devenv. It generates the runner
protocol's TypeScript with json-schema-to-typescript and Ajv's standalone
code, and fails its gate where the two differ from what it committed.
This change makes that pattern general, as the decision asks.

**weir today.** One Rust workspace at Rust 1.98.1, edition 2021, with no
TypeScript. Its crates take `jsonschema` 0.60 with no default features,
so no reference is fetched, and `tempfile`. The family's tools take weir's
crates by git revision.

This design relies on these claims:

- `each-stores-events-have-one-schema-and-one-generator`: the decision
  this change builds.
- `each-stores-schema-is-closed-json-schema-one-folder-per-version`: the
  schema's form, closed, one folder for each version (decisions 1, 2).
- `each-stores-schema-is-pinned-from-its-tools-repository`: the schema
  lives in the tool's public repository, and the cloud's gate checks what
  is generated from it (decision 9).
- `the-cloud-leads-each-stores-schema` and
  `each-tool-offers-only-schema-versions-the-cloud-speaks`: the generator
  writes every version its schema holds, and decides no version's fate.
- `every-pushed-event-is-checked-against-its-schema-version` and
  `a-store-has-one-audience-and-a-share-is-a-drive-or-an-item`: each
  event names one permission, and the generator hands the cloud the map
  (decisions 1, 7).
- `a-tools-store-carries-only-the-fields-its-schema-names`: every object
  is closed, and a Rust event refuses a field its schema does not name
  (decisions 2, 6).
- `the-shared-framework-is-livestore-and-effect` and
  `each-tool-keeps-its-own-store-for-each-drive`: the Rust is LiveStore's
  Rust client's, and the TypeScript is Effect Schema in LiveStore's
  `Events.synced` (decisions 5, 6, 7).
- `no-crate-keeps-state-or-outlives-its-call` and
  `a-builds-table-of-fixed-bytes-is-no-state`: the emitter is fixed bytes
  in the crate, and its `node` ends before the call returns (decision 8).
- `logic-is-tested-as-units-and-few-tests-run-the-binary`: reading,
  checking and the Rust are tested as units with no process. The
  TypeScript's emitter has unit tests of its own in its own language,
  and a few tests run `weir schema` (decision 11).
- `weirs-code-names-no-tool-of-the-family-and-no-source` and
  `weirs-test-code-names-no-tool-either`: the test store holds notes,
  and names no tool.
- `each-part-is-a-moon-project`, `one-task-per-check`,
  `each-tracked-file-has-a-formatter`, `tools-at-their-pinned-versions`,
  `a-tasks-key-names-only-files-the-commit-holds`,
  `every-gate-task-leaves-out-what-git-ignores` and
  `no-task-reads-markdown`: the new crate and the new TypeScript part are
  moon projects, each with a task for each check, each new file has a
  formatter or is left out by name, Node and pnpm are pinned and held to
  their pins, and `node_modules` stays out of every task's key
  (decision 10).
- `each-language-with-a-linter-has-a-lint-task-of-its-own`: it names
  Rust, shell, Nix, YAML and TOML. This change adds TypeScript and JSON,
  each linted by a task of its own (decision 10). It proposes a new
  version of the claim that names them both.
- `main-names-version-0-0-0`: the new crate and package name `0.0.0`.
- `the-gate-validates-specs-strictly` and `open-changes-archive-cleanly`:
  the change validates strictly and archives cleanly.

The design departs from none.

It proposes two decisions to Boom, each caused by
`each-stores-events-have-one-schema-and-one-generator`:
`a-stores-schema-holds-one-file-for-each-event-with-its-permission`
(decision 1) and
`weir-schema-gen-builds-on-typify-and-effects-own-json-schema-import`
(decisions 4 and 8).

## Goals / Non-Goals

**Goals:**

- One generator, reached as `weir schema gen`, that writes both sides
  from one schema, and its check, reached as `weir schema check` and as a
  function a tool's test can call.
- Every JSON Schema step done by a maintained library: the meta-schema
  check, the Rust types, the TypeScript types.
- Output that depends on the schema and weir's revision alone.

**Non-Goals:**

- Each end's check of an event against its version at run time. The
  cloud's object does it (C1), and a tool's store does it (W3).
- The cloud's pin of a tool's schema and its checks (C3).
- A tool's own schema (F1, S1).
- Opening a store, syncing it, materializers or tables. Each side keeps
  its own, and only events are shared.
- Which versions a release offers. The cloud leads them.

## Decisions

### 1. A store's schema: one file for each event, its permission at its root

```
<schema>/
  v1/
    NoteWritten.schema.json    the event v1.NoteWritten
    NoteArchived.schema.json   the event v1.NoteArchived
    shared.schema.json         $defs that v1's events share (optional)
  v2/
    ...
```

The folder lies where the tool chooses, and the generator takes its path.
Each event is one file, so a new event is one new file, and its
permission cannot drift from it. The permission is the keyword
`x-permission` at the file's root. JSON Schema 2020-12 lets an unknown
keyword stand as an annotation, and the `x-` prefix marks it as an
extension. Effect's import ignores an unknown extension keyword, and
weir lifts the permission out before either library reads the file.
A permission is words of lowercase letters, digits and hyphens joined by
dots, such as `note.write`, as the control plane spells its own
permissions (`fw.map.edit`). The cloud's roles give it its meaning. The
event's name is the version's folder and the file's stem, so the
version's number is in each event's name, as LiveStore's convention
(`v1.TodoCreated`) and the decision (`v1.QuestionAnswered`) write it.

Alternatives: a permissions file beside the events, one for each
version. It can drift from the events, and a missing line is found only
by a cross-check. A permission in the event's `title`. That mixes a note
with a rule. One file for each version that holds every event. Its
diffs are larger, and two changes to two events meet in one file.

### 2. weir reads a schema whole, then checks it as a tree

`read_schema(dir)` reads the folder's files into a tree, a map from each
file's path in the folder to its bytes. It is the one function that
touches the disk. `check_schema(tree)` reads that tree and gives a
`Schema` or every `Refusal` at once (`store-schema`, "A schema is checked
whole"). Each refusal names its file, its JSON Pointer and its reason. So
the checks run over trees built in tests, with no disk and no process.
Paths in the tree are relative, so no output holds where the folder lay.

`check_schema` holds each file to the draft 2020-12 meta-schema through
`jsonschema`'s meta-schema validation first. It then walks each file for
the form: closed objects, the keywords of the set, the types, the tagged
`oneOf`, the references and the names. The set is the JSON Schema that
both libraries translate, and no more. Effect's import rejects a
keyword it cannot translate, and typify reads some keywords into types
that LiveStore's `SchemaType` does not cover. weir refuses a keyword
outside the set first, with its file and place, so both sides take the
same schemas. The limits of the set reach typify not at all (decision
5).

### 3. One version, one document: weir's own bundling

Each version becomes one document: the events as roots, by name, and the
shared definitions under `$defs`. Each `shared.schema.json#/$defs/<name>`
becomes `#/$defs/<name>`, and `x-permission` moves into a map of
permissions. Effect's import takes only `#/$defs/<name>`, and typify
takes definitions by name. `jsonschema`'s `bundle` writes a compound
document, which keeps each embedded resource's `$id` and its references
by URI. Effect's import refuses references inside a resource that `$id`
starts, so its output fits neither library. The rewrite is weir's own,
over the two reference forms that decision 2 allows.

A version's document, with its permissions, is the input that the
TypeScript half reads (decision 7). weir writes the documents as JSON
with every object's keys in sorted order, by its own writing, so no
feature of serde_json that another crate turns on reaches the output.
typify reads properties into sorted maps too, so a Rust struct's fields
and an Effect struct's fields come in the same order. weir gives its
refusals in the order of their files and their places. The test schema's
documents are committed (decision 11), so both halves are held to one
input.

### 4. Libraries

| Library | Where | Why |
|---|---|---|
| `typify` `=0.10.2` (Oxide) | Rust | Writes serde Rust types from JSON Schema: names, `$ref` types, `Option` for a value not required, closed structs with `deny_unknown_fields`, string enums and tagged enums. Its `TypeSpacePatch` adds a derive and an attribute to one type by name. Its typespace model lists the types it writes. Maintained, and used by Oxide's progenitor. |
| `prettyplease` | Rust | Lays out typify's tokens and weir's own as source, with no `rustfmt` on the machine. typify's own examples use it. |
| `quote`, `syn`, `proc-macro2` | Rust | Write the `SchemaType` impls and the version modules as tokens, at the versions typify uses. |
| `jsonschema` 0.60, no default features | Rust | Holds each file to the draft 2020-12 meta-schema, and in tests checks each example instance against its event. weir already takes it, and fetches no reference with it. |
| `tempfile` | Rust | The folder the emitter runs from, removed when the call ends. weir already takes it. |
| `livestore-schema` at `a5346d4a`, a dev-dependency | Rust | weir's tests build the generated Rust against LiveStore's Rust client, and check each event's name. |
| `effect` `4.1.4` | TypeScript | `SchemaRepresentation.fromJsonSchemaMultiDocument` and `toCodeDocument`: Effect's own import of JSON Schema, and its own printing of Schema source. The framework that the person accepted. It is the newest release that holds `toCodeDocument`, and the least that `@livestore/livestore` 0.5.1 takes as its peer. |
| `@livestore/livestore` `0.5.1`, a dev-dependency | TypeScript | The generated TypeScript imports `Events` and `Schema` from it, and the emitter's tests type-check and decode against it. |
| `typescript` `7.0.2`, `@types/node` `26.6.6` | TypeScript | The type-check, at the cloud's pins. |
| `esbuild` `0.28.2` | TypeScript | Bundles the emitter and the parts of `effect` it uses into one ES module for Node. |
| Biome (devenv's, pinned by `devenv.lock`) | TypeScript, JSON | Formats and lints, as in the cloud, with one `biome.json`. |
| Node 26.13.0, pnpm 12.16.1 (`.prototools`) | TypeScript | The cloud's pins. Node's own `node:test` runs the emitter's tests, and Node strips the types of a `.ts` file as it runs it. |

No other framework enters. The emitter's tests run on `node:test`, so
no test framework is added. Biome, esbuild and TypeScript are tools of
the build.

Alternatives: quicktype writes Rust and an Effect Schema target, but its
Rust does not derive LiveStore's `Event`, and its Effect target is
written for Effect 3. json-schema-to-typescript writes types with no
runtime schema, and LiveStore needs an Effect Schema. Writing either
side's code from the JSON Schema by hand would redo what typify and
Effect do.

### 5. The Rust: typify's types, LiveStore's derive, weir's SchemaType impls

For each version, weir hands typify the version's document as named
definitions, with these settings:

- the map type `BTreeMap`, so a map writes its keys in order;
- a `TypeSpacePatch` for each event's type, which adds the derive
  `::livestore_schema::Event` and the attribute
  `#[event(name = "v<N>.<Name>")]`;
- typify's own derives, `Serialize`, `Deserialize`, `Clone` and `Debug`.

Before typify reads a document, weir takes out each limit: `pattern`,
`format`, `minLength`, `maxLength`, `minimum`, `maximum`,
`exclusiveMinimum`, `exclusiveMaximum`, `minItems` and `maxItems`. So
typify writes plain types: `String`, `i64`, `f64`, `bool`, `Option`,
`Vec`, `BTreeMap` and the types of the definitions, enums and tagged
enums. With a limit, typify writes a newtype that checks it on reading,
or picks an integer type by its bounds, and each is a type that
LiveStore's `SchemaType` does not cover. Each end checks the event
against its version before it reads it
(`each-stores-schema-is-closed-json-schema-one-folder-per-version`), so
the limits stay held where the schema is.

typify writes types that are not events: the shared definitions, the
nested objects, the enums and the tagged enums. An event's field of such
a type needs `SchemaType`. weir walks typify's typespace model and writes
`impl ::livestore_schema::SchemaType` for each: a struct as `struct_` of
its fields under their wire names, an enum of text as `literals`, a
tagged enum as `union` of its variants' structs, and a newtype as its
inner type. The impls describe each type for the Rust client's own
description and hash, which stay on the device.

`v<N>.rs` is the comment at its top, an inner attribute that allows
clippy's lints and `missing_docs`, typify's types, and weir's impls, laid
out by prettyplease. A tool's lint denies warnings, and no one edits the
file, so its lints are the generator's to answer, in weir's tests. `mod.rs` is the comment and one
`pub mod v<N>;` for each version. Generated code needs `serde`,
`serde_json` and `livestore-schema` in the tool's crate. weir pins typify
and prettyplease exactly, so the tool's lock and weir's own write the
same bytes.

### 6. A Rust event is closed

typify writes `#[serde(deny_unknown_fields)]` for an object with
`additionalProperties: false`, so a Rust event refuses a field that its
schema does not name (`a-tools-store-carries-only-the-fields-its-schema-names`).

### 7. The TypeScript: Effect's import, printed, in LiveStore's events

The emitter is a TypeScript module, `packages/schema-effect/src/emit.ts`.
Its `emit` takes the versions' documents with their permissions, and
gives each version's file. For each version it calls
`SchemaRepresentation.fromJsonSchemaMultiDocument` with
`patterns: "apply"`, since a tool's own committed schema is trusted. It
turns the roots into a representation document and prints it with
`toCodeDocument`. It writes `v<N>.ts`:

```ts
// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.
import { Events, Schema } from "@livestore/livestore";

const note_id = /* the shared definition's code */;

export const NoteWritten = Events.synced({
  name: "v1.NoteWritten",
  schema: /* the event's code */,
});

export const events = { NoteWritten, NoteArchived } as const;

export const permissions = {
  "v1.NoteWritten": "note.write",
  "v1.NoteArchived": "note.archive",
} as const;
```

Each value comes from `toCodeDocument`: its artifacts, its references
and each root's code. The emitter writes them in the order the document
gives, with the events in name order. `packages/schema-effect/src/main.ts`
reads the documents as JSON on standard input and writes the files as
JSON on standard output.

### 8. weir carries the emitter, and runs it with Node

esbuild bundles `main.ts` with what it uses of `effect` into one ES
module, `crates/weir-schema/emitter/emit.mjs`, with no source map. The
tree holds it, and the task `schema-effect:bundle` fails where a fresh
bundle differs from it. `weir-schema` takes it with `include_str!`.
`typescript(schema)` writes it into a folder from `tempfile`, runs
`node` on it from the caller's `PATH` with the documents on standard
input, reads the files from standard output, waits for `node` to end,
and removes the folder. A `node` that is missing, that exits non-zero or
that writes what weir cannot read is an error that names `node` and what
it wrote on standard error.

So `weir` writes both sides from its own revision, and needs only `node`
for the TypeScript. A tool's gate checks only its Rust, and needs no
Node. The cloud has Node.

Alternatives: the emitter imports the caller's own `effect`. Its output
would then depend on the caller's install, not on weir's revision. A
package published to npm. That is a release to a public registry, and
none is asked for. Rust that prints Effect Schema source itself. It
would redo what `toCodeDocument` does.

### 9. The check, and how a tool and the cloud run it

`check(schema_dir, outputs)` writes in memory what `generate` would
write, and compares it with each folder that `outputs` names. It gives
each file that differs, each file missing, and each `v<N>.rs`, `v<N>.ts`
or `mod.rs` that the generator would not write. It writes nothing, and
leaves any other file of the folder alone. `weir schema check` prints
one line for each and exits 1.

A tool that keeps a store:

1. Keeps its schema in its repository, at a folder of its choosing, such
   as `schema/`.
2. Runs `weir schema gen schema --rust src/events` and commits both.
3. Holds them alike in its gate. Either its gate runs
   `weir schema check schema --rust src/events`, or a test of its own
   calls `weir_schema::check` with the Rust output alone. The test takes
   `weir-schema` at the revision its other weir crates take, so it needs
   no binary and no Node.
4. Leaves the generated folder to no formatter, by name, with its reason.

The cloud runs `weir schema gen <pinned copy> --typescript <dir>` on each
pinned schema, and its gate runs `weir schema check` with
`--typescript` (C3).

### 10. weir's TypeScript part and its tasks

- `.prototools` pins `node = "26.13.0"` and `pnpm = "12.16.1"`, and
  `rust = "1.99.1"`. `check-toolchain.sh` holds `node` and `pnpm` on
  `PATH` to the pins.
- `devenv.nix` gives Node and pnpm as it gives the other tools, in its
  packages. It reads each version from `.prototools` and builds each
  from its own release, as it builds proto, since nixpkgs trails both.
  So every environment it gives holds them, the merge queue's among
  them, whether or not proto installed them there.
- `.moon/toolchains.yml` takes no JavaScript toolchain, as the cloud's
  takes none. The TypeScript part's tasks run the `node` and `pnpm` that
  the shell activates. The root's `install` task, of no layer and
  uncached, runs `pnpm install --frozen-lockfile`, and each task that
  reads the workspace's packages runs it first. moon installs no tool
  and runs no pnpm outside a task. An install that fails fails only the
  tasks that need the packages, and every other task still runs.
- The root holds `package.json` (private, `0.0.0`),
  `pnpm-workspace.yaml` (the packages under `packages/`, and a catalog of
  exact versions), `pnpm-lock.yaml`, `tsconfig.json` and `biome.json`.
- `packages/schema-effect` is the moon project `schema-effect`, language
  `typescript`, with `format` (Biome's format check), `lint` (Biome's
  lint), `typecheck` (`tsc --noEmit`), `test` (`node --test`) and
  `bundle` (decision 8), each tagged `check-fast`.
- `crates/weir-schema` is the moon project `schema`, language `rust`,
  with the four tasks every crate has. Its inputs hold the emitter's
  bundle, which lies in the crate.
- `devenv.nix` adds `pkgs.biome`. `treefmt.nix` formats `*.ts` and
  `*.json` with Biome. It leaves out, by name and each with its reason,
  the emitter's bundle, the test schema's committed documents, and its
  expected Rust and TypeScript, all of which the tests compare byte for
  byte.
- The root's moon project gains `lint-json`, Biome's lint of the tracked
  JSON. TypeScript's lint is `schema-effect:lint`.
- `.gitignore` names `node_modules/`, and the `ignored` group of
  `.moon/tasks/all.yml` negates it, so no task's key names it.

Rust moves to 1.99.1, the least release that builds LiveStore's Rust
client, so the family's later move is small. A clippy lint that the new
release adds and a crate fails is fixed in that crate.

### 11. The test schema

`crates/weir-schema/tests/fixtures/notes/schema` is a store of notes in
two versions. Version 1 holds `NoteWritten` and `NoteArchived` and a
`shared.schema.json`. Version 2 holds `NoteWritten`. Between them they
use each shape that decision 5 lists, each limit of the set, a shared
definition, a map, a text enum and a tagged `oneOf`. Each event gives
`examples`, and `refused.json` beside the schema gives instances that
each event's JSON Schema refuses. The expected Rust lies beside them, in
`rust/`. The versions' documents and the expected TypeScript lie in the
emitter's project, `packages/schema-effect/test/notes/`, so that the
TypeScript there resolves `@livestore/livestore` from the project's own
`node_modules`.

- The crate's unit tests prove the reading and each refusal over trees,
  and write the documents and the Rust, against the committed files.
- The crate's integration test `livestore` builds `rust/` against
  LiveStore's Rust client through `#[path]`, checks each event's name,
  and reads and writes each example through its type.
- The emitter's `node:test` tests write the expected TypeScript from
  `documents.json`, and decode each example and refuse each refused
  instance with the expected modules. `schema-effect:typecheck`
  type-checks the expected TypeScript against `@livestore/livestore`.
- `crates/weir/tests/cli/schema.rs` runs `weir schema gen` and
  `weir schema check`, one test for each main path and each exit.

## Risks / Trade-offs

- [LiveStore's Rust client is experimental, and its API can change.] →
  weir pins one revision, and the derive and `SchemaType` are all that
  the generated code uses. A move of the revision is a change that
  regenerates the expected Rust and passes the `livestore` test.
- [`toCodeDocument` cannot print a shape of the set.] → The test schema
  holds every shape of the set, and the emitter's tests fail on the
  first that does not print. The set shrinks to what prints, in this
  change's specs, before the generator lands.
- [Two Effect releases print one schema in two ways.] → The bundle
  carries weir's `effect`, so one weir revision writes one output.
  Moving `effect` regenerates the expected TypeScript in the same change.
- [An integer past 2^53 reads in Rust and loses precision in
  TypeScript.] → The set gives no bound by itself. A tool that keeps
  such an integer gives it `maximum` and `minimum` within 2^53, and each
  end's check holds them.
- [The bundle is a large file in the tree.] → It is fixed bytes from the
  lock, held to a fresh bundle by its task, and left out of the
  formatter by name.
- [A tool's generated Rust needs Rust 1.99.] → LiveStore's client needs
  it in any case. flume and sluice move their pins in F1 and S1.
- [The cloud pins `effect` 4.1.2, and weir 4.1.4.] → The generated
  TypeScript runs on the cloud's `effect` once the cloud takes LiveStore
  0.5.1, which needs `^4.1.4` (C1). The bundle's own `effect` writes it.
- [`effect` after 4.1.4 holds no `toCodeDocument`.] → weir's `effect`
  moves past 4.1.4 in a change of its own, which prints with `Codegen`
  and regenerates the expected TypeScript.

## Migration Plan

Nothing reads a store's schema yet, so nothing moves. A tool adopts the
generator in its own change by taking `weir-schema` and the `weir` binary
at a revision past this change's landing. The cloud adopts it in C3.
