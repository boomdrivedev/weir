# Proposal

## Why

The cloud defines each schema that it reads from a tool, a host's calls
among them, and publishes it to `boomdrivedev/schemas`. Each tool pins
that repository by commit and builds from it, and the versions that a
tool writes come from the copy's marks
(`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@585de421af60`,
`each-stores-events-have-one-schema-and-one-generator@357351239810`).
The published copy now holds a host's calls at `calls/host/`, version 1
marked stable, byte for byte as weir's `crates/weir-attach/schema/v1/`.
weir still keeps that folder as its own schema, and its generator
refuses the published layout, since `marks.json` lies beside the version
folders. So weir holds a second copy of a schema that the cloud defines,
and it cannot build from the first.

## What Changes

- weir pins `boomdrivedev/schemas` by commit, as an input of its devenv
  shell that `devenv.lock` holds with its hash. The shell gives the
  pinned copy's folder in `WEIR_PUBLISHED_SCHEMAS`.
- weir's generator takes a published schema's folder: its version
  folders, and `marks.json` beside them. weir checks `marks.json` with
  the rest of the schema and refuses one that breaks the published
  form, naming the file and the place. It gives each version's mark,
  beta or stable. A mark changes nothing that the generator writes.
- weir-attach's Rust of the calls' bodies is what `weir schema gen`
  writes from the pinned `calls/host`, and its tests hold each body to
  the pinned copy's files. The committed Rust stays byte for byte, since
  the published version 1 is the folder weir held.
- weir-attach's tests hold the version of the calls that weir-attach
  writes, version 1, to a stable mark in the pinned copy.
- **BREAKING** for a reader of weir's tree: `crates/weir-attach/schema/`
  goes, and weir keeps no schema of its own. No call, body or generated
  type changes, so no tool that uses weir-attach changes.
- Each code comment that names
  `a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins` names the
  claim that now stands.

## Capabilities

### New Capabilities

- `published-schema-marks`: the marks of a published schema as weir
  reads them: the file `marks.json` beside the version folders, its
  form, each way it is refused, each version's mark that weir gives, and
  that a mark changes nothing generated.

### Modified Capabilities

- `store-schema`: a schema's folder may hold `marks.json` beside its
  version folders, and weir refuses any other entry as before.
- `host-calls-schema`: the bodies are the published schema of calls
  `calls/host` at the commit weir pins, and weir's tree holds no schema
  of the calls. The committed Rust is what the generator writes from the
  pinned copy, and the version that weir-attach writes is one that the
  pinned copy marks stable.

## Impact

- `devenv.yaml`, `devenv.lock` and `devenv.nix`: the pinned input and
  the variable that names its folder.
- `crates/weir-schema`: the check of a schema's folder takes and checks
  `marks.json`, each version gives its mark, the crate's doc, and unit
  tests over trees in memory.
- `crates/weir-attach`: `schema/` goes. Its tests read the pinned
  `calls/host`, the version that it writes is one named constant, and
  its test task's key holds the variable. The docs of `bodies.rs`, its
  tests and `Cargo.toml` say where the bodies come from.
- `packages/schema-effect`: two comments name the claim that now
  stands.
- weir-attach's tests need the shell's variable. A run outside the
  shell fails, naming the variable.
- The shell fetches the pinned commit from GitHub once on each host,
  where Nix then holds it. The gate's tasks do not read it.
- boomdrive-cloud changes nothing: it already defines `calls/host` and
  no longer pins weir for it.
