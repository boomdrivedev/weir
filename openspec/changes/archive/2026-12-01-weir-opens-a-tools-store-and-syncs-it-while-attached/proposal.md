# Proposal

## Why

The person accepted the narrative `the-familys-domains-and-their-stores`
in entry 2621. Each tool keeps its own store for each drive
(`each-tool-keeps-its-own-store-for-each-drive`), and a store syncs only
with its object in the cloud while its host is attached
(`a-store-syncs-only-through-boomdrive-cloud`). flume (F1) and sluice
(S1) each open a store today in their own way, with no backend. The
cloud's objects take a store's sync (C1), and a host gets a sync token
by a signed call (C2, W2). No code connects the two. flume's and
sluice's stores cannot sync until one way opens a tool's store for a
drive and, while the host is attached, syncs it with its object. It is
W3 of the cloud's wave 1.

## What Changes

- A new crate, `weir-resident`, the resident's skeleton: the one weir
  crate that keeps state and owns tasks past a call
  (`the-residents-skeleton-is-the-one-weir-crate-that-keeps-state`). It
  holds the one way that a tool opens its store for a drive. The rest of
  the skeleton joins it in other changes.
- A store is named `<store>_<drive>`, and lies in its own folder,
  `stores/<store id>/`, in the state folder that its tool gives. One
  leader holds the folder's lock while the store is open, and a second
  opening is refused. The folder keeps the store's client id.
- A commit returns once the store's leader holds its events on disk. The
  store shuts when its tool shuts it, or when the tool's stop token is
  cancelled.
- While `host.toml` names the store's drive, the cloud's object is the
  store's backend: LiveStore's Cloudflare backend at the Worker's
  `/sync`, with `Authorization: Bearer <sync token>` on each upgrade.
  The token comes from W2's `sync_token` before each connection, and is
  renewed where it is due.
- The drive `local`, a drive that `host.toml` does not name, and a host
  with no `host.toml` give the store no backend. Nothing of such a store
  leaves the host.
- weir takes LiveStore's Rust crates from the person's fork,
  `afterthought/livestore-contrib` at `cf7fd4c`, which holds the
  upgrade headers (livestorejs/livestore-contrib#120) and a sync URL
  that keeps its path. weir-schema's test pin moves to the same
  revision, so weir's build holds one copy of each crate. A tool that
  takes `weir-resident` takes the same revision.
- The client's WebSocket reaches a `wss://` origin over rustls.
- A test runs the cloud's Worker in its local stage, from a checkout of
  boomdrive-cloud. Two attached hosts open the test store of one drive,
  and a note that the first commits reaches the second through the
  store's object.

## Capabilities

### New Capabilities

- `tool-stores`: a tool's store for a drive on its host: its id, its
  folder, its one leader, its client id, a commit, and its end.
- `store-sync`: a store's backend: the cloud's object while `host.toml`
  names its drive, and none otherwise; the sync token on each upgrade;
  and the proof against the cloud's Worker run locally.

### Modified Capabilities

- `host-sync-tokens`: `weir-attach` keeps no token past a call, and an
  open store's sync holds its token in memory between its connections.

## Impact

- New crate `crates/weir-resident`, a workspace member and the moon
  project `resident`, with the tests' copy of the cloud's test store
  schema and its generated Rust.
- New dependencies, each named in the design: LiveStore's `livestore`,
  `livestore-schema`, `livestore-sync` and `livestore-sync-cf` from the
  fork, `tokio`, `tokio-util`, and `tokio-tungstenite`'s rustls feature.
- `crates/weir-schema`: its test pin of `livestore-schema` moves to the
  workspace's revision.
- `crates/weir-attach`: no code changes. The resident calls its
  `sync_token`, `read_attachment` and `Words`.
- flume and sluice move their LiveStore pins to the fork's revision in
  the change that first takes `weir-resident` (F3 or F4, and S2). No
  tool changes in this change.
