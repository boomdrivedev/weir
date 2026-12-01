# Proposal

## Why

The person accepted `a-host-has-no-runner` in entry 2621, with the
narrative `the-familys-domains-and-their-stores`. A host has no runner.
`flume host attach` attaches the host and writes `host.toml`. Each tool
reads `host.toml` through one weir crate. Where `host.toml` names a
drive, the tool signs a request with the host's key and gets a
short-lived sync token from the cloud's Worker. boomdrive-cloud landed
the Worker's calls (C2): a host attaches by a code at
`/host/v1/attach`, and gets a sync token or a forge token for a request
that its key signs. No crate makes those calls. `flume host attach`
(F2) and the one way that a tool opens its store (W3) wait on it. It is
W2 of the cloud's wave 1.

## What Changes

- A new crate, `weir-attach`, the one crate through which every tool
  reads and writes a host's attachment, keeps its key and signs its
  calls. It keeps no state past a call, and calls the cloud only when a
  tool asks.
- It reads and writes `host.toml` at the path its caller gives: the
  host's id, its account, the cloud's origin and the drives that the
  host serves, and no secret. It writes the file
  only where the file is missing or the attach wrote it.
- It makes the host's key, an Ed25519 key pair, and keeps the private
  half only in the host's credential store, the macOS keychain, through
  macOS's own `/usr/bin/security`. One key is kept for each `host.toml`.
- It signs a call with the key in the one statement form that the
  Worker takes. The caller gives the statement's first word and the
  header's scheme, a fixed part of host calls version 1, so weir names
  no tool.
- It makes the three calls of version 1: the attach, a sync token and a
  forge token. Each try runs to the family's limit, `TRY_FOR`, and each
  refusal names the Worker's check.
- It takes a sync token for a store and renews it before it ends. The
  caller holds the token; the crate says when it is due and asks for a
  new one.
- The calls' bodies are closed JSON Schema in weir's tree, one folder for
  each version. weir's generator writes the crate's Rust from it, and the
  cloud pins the schema as it pins a store's.
- weir's generator reads a schema of calls as well as a store's schema:
  the same form, with no permission. It writes plain Rust types and an
  Effect Schema for each body. `weir schema gen` and `weir schema check`
  take `--calls`.
- A test runs the cloud's Worker locally, in its local stage, from a
  checkout of boomdrive-cloud. It attaches a host by a code, and takes and
  renews a sync token for a store of the host's drive.

## Capabilities

### New Capabilities

- `host-attachment`: `host.toml`, a host's attachment to the cloud: its
  keys, how weir reads it, and when weir writes it.
- `host-key`: the host's key: how weir makes it, keeps it in the host's
  credential store, and reads it back.
- `host-calls`: the statement that a host's key signs, and the attach,
  sync token and forge token calls to the cloud's Worker, with their
  limit and their refusals.
- `host-sync-tokens`: a sync token for a store of a host's drive: taken,
  held by the caller, and renewed before its end.
- `host-calls-schema`: the JSON Schema of the bodies of a host's calls,
  in weir's tree, and the Rust that weir's generator writes from it.
- `call-schema`: the form of a schema of calls, and what weir's generator
  writes from it.

### Modified Capabilities

- `weir-command`: `weir schema gen` and `weir schema check` take a schema
  of calls with `--calls`.

## Impact

- New crate `crates/weir-attach`, a workspace member and the moon project
  `attach`, with the calls' schema at `crates/weir-attach/schema` and its
  generated Rust in the crate.
- New dependencies, each named in the design: `ed25519-dalek`, `getrandom`,
  `base64`, `ureq`, `url` and `zeroize`, beside the workspace's `serde`,
  `serde_json`, `toml`, `time`, `sha2` and `tempfile`, and `weir-bounded`
  for the limit and the halt.
- `crates/weir-schema` and `packages/schema-effect`: the schema of calls
  and its output. The emitter's bundle is written again.
- `crates/weir`: `--calls` on `weir schema gen` and `weir schema check`.
- The calls' schema is a public interface: boomdrive-cloud pins it by
  weir's revision (C3) and generates its TypeScript from it.
- F2 and W3 build on the crate. No tool changes in this change.
