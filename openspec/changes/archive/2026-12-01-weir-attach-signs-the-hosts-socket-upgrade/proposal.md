# Proposal

## Why

A host's socket to the cloud opens at `/host/v1/connect` on a statement
that the host's key signs. `weir-attach` signs the attach, the sync
token's call and the forge token's call, and keeps the key's signature
private, so no tool can sign the socket's upgrade with weir's code. The
tool that holds the host's socket (`a-host-has-no-runner`) waits on this:
the claim
`a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach`
gives the upgrade's statement to `weir-attach`, so that no tool writes or
signs a statement of its own.

## What Changes

- `weir-attach` gives the signed upgrade of a host's socket. For the
  `host.toml` at the path its caller gives, its key store, the calls'
  words and a time, it gives the address of `/host/v1/connect` at the
  file's `cloud_origin`, and the upgrade's `Authorization` header.
- The header is a statement as an ask's is, signed over
  `<word>.v1 connect`, then the origin, the key, the time and a fresh
  nonce, with no field after the nonce: the context that the cloud takes
  for the host's socket.
- weir sends nothing for the upgrade and keeps nothing past the call. The
  caller opens the socket itself, as a store's sync opens its own.
- The upgrade's debug form shows its address, and no part of its header.
- `weir-attach`'s origin gives the address of a socket at a route of the
  cloud's origin, over `wss` for an `https` origin and `ws` for an `http`
  one. A store's sync in `weir-resident` takes its address from it, so
  one crate forms each socket's address.
- weir's proof against the cloud's local stage opens a socket on the
  upgrade.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `host-calls`: adds the socket's upgrade of version 1: its address, the
  statement over the connect's context, what weir keeps of it, its debug
  form, and the socket opened on it at the cloud's local stage.

## Impact

- `crates/weir-attach`: the statement module forms the connect's
  context; a new public function and type give the upgrade; the origin
  gives a socket's address; new unit tests, and a test of
  `tests/cloud.rs` that opens a socket at the cloud's local stage, with a
  WebSocket client as a dev-dependency.
- `crates/weir-resident`: a store's sync takes its address from
  `weir-attach`'s origin. Its behavior and its spec do not change.
- `Cargo.toml`: the workspace takes `tungstenite`, at the version that
  `Cargo.lock` already holds, for the test's client.
- The tool that holds the host's socket takes weir at a revision that
  gives the upgrade.
