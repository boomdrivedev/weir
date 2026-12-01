# Proposal

## Why

The person accepted `each-stores-events-have-one-schema-and-one-generator`
in entry 2621, with the narrative `the-familys-domains-and-their-stores`.
Each tool keeps a LiveStore store for each drive. The tool writes its
events in Rust, and the cloud and the page read them in TypeScript. So
both sides must read each event alike. The decision gives each store one
public JSON Schema, and one generator in weir that writes both sides from
it. No such generator exists. flume's and sluice's stores (F1, S1) and
the cloud's pin of each tool's schema (C3) wait on it. It is W1 of the
cloud's wave 1.

## What Changes

- A store's schema has a fixed form. It is closed JSON Schema, draft
  2020-12, in a folder of the tool's repository. The folder holds one
  folder for each version, `v<N>`. In a version's folder, each event is
  one file, `<Name>.schema.json`, and its name is `v<N>.<Name>`. The file
  names the one permission that the event needs. One optional file,
  `shared.schema.json`, holds the definitions that the version's events
  share.
- weir reads a store's schema and checks it whole. It refuses a schema
  that breaks the form, and each refusal names the file and the place in
  it.
- `weir schema gen <schema> --rust <dir>` writes the tool's Rust event
  types for LiveStore's Rust client: one file for each version, and the
  module that declares them. Each event is a struct that derives
  LiveStore's `Event`, under the event's name.
- `weir schema gen <schema> --typescript <dir>` writes the TypeScript of
  the cloud and the page: one file for each version. The file holds each
  event as LiveStore's `Events.synced` with its Effect Schema, and the map
  of each event's permission.
- `weir schema check <schema> --rust <dir> --typescript <dir>` writes
  nothing. It fails where what the generator would write differs from
  what the folders hold, and names each file that differs. A tool's gate
  runs it, or calls the same check from a test, to prove its committed
  types are its schema's.
- The generator builds on maintained libraries: typify for the Rust
  types, Effect's own import of JSON Schema for the TypeScript, and
  `jsonschema` for checking each file. The design names each with its
  reason.
- weir gains a TypeScript part. It holds the generator's TypeScript half,
  bundled into one module that `weir` carries and runs with Node. Its
  Node, pnpm and TypeScript are the cloud's pins, and Biome formats and
  lints it, as in the cloud.
- weir's Rust moves to 1.99.1, the least release that builds LiveStore's
  Rust client. weir's tests build the generated Rust against that client.

## Capabilities

### New Capabilities

- `store-schema`: the form of a store's schema. Its version folders, its
  event files and their names, each event's permission, the shared
  definitions, and the JSON Schema that an event may use. A schema that
  breaks the form is refused whole, each refusal naming its file and its
  place.
- `schema-generation`: what the generator writes from a store's schema.
  The Rust event types for LiveStore's Rust client, the TypeScript events
  in Effect Schema and the permission map, and the check that fails where
  what is committed differs from what it writes.

### Modified Capabilities

- `weir-command`: `weir schema gen` and `weir schema check` run the
  generator and its check, with the exits the command already uses.

## Impact

- A new crate, `crates/weir-schema`, with its moon project `schema`. It
  reads and checks a store's schema, writes the Rust, and runs the
  TypeScript half. Cargo.toml adds it to `members`, and adds typify,
  prettyplease, quote, syn and proc-macro2 to the workspace's
  dependencies. It reuses `jsonschema` and `tempfile`. Its tests take
  LiveStore's Rust client from livestore-contrib at one revision.
- A new TypeScript project, `packages/schema-effect`, with its moon
  project `schema-effect`. It holds the emitter, its tests and its
  bundle. The root gains `package.json`, `pnpm-workspace.yaml`,
  `pnpm-lock.yaml`, `biome.json` and `tsconfig.json`.
- `crates/weir`: `weir schema gen` and `weir schema check`, and the
  tests that run them.
- `.prototools` pins Rust 1.99.1, Node and pnpm. `devenv.nix` adds Biome.
  `treefmt.nix` formats TypeScript and JSON with Biome, and names each
  generated file it leaves alone. The root's moon project lints JSON.
  `check-toolchain.sh` holds Node and pnpm to their pins.
- `.gitignore` and the `ignored` file group leave out `node_modules`.
- A tool that keeps a store commits its schema and its generated Rust,
  and its gate runs the check. Its generated code needs `serde`,
  `serde_json` and LiveStore's `livestore-schema`, and Rust 1.99 or
  later. flume and sluice do that in F1 and S1.
- The cloud runs `weir schema gen --typescript` on each pinned schema,
  and its gate runs the check (C3). The generated TypeScript imports
  `Events` and `Schema` from `@livestore/livestore`.
