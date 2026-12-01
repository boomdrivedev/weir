# Proposal

## Why

weir-resident's sync opened its socket with no limit. LiveStore's
`livestore-sync-cf` connected with `connect_async` alone, and its ping
and pong bound only a socket that is open. A server that takes the TCP
connection and never answers the upgrade held the connection, and with
it the store's sync, until the operating system ended it. The design of
`weir-opens-a-tools-store-and-syncs-it-while-attached` took that as a
risk, and left the limit to a fix upstream. A review found it against
`no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit`: no try
of a call that weir makes to a remote runs past `TRY_FOR`.

The person's fork of LiveStore now gives `livestore-sync-cf` a limit on
a socket's open, `ClientOptions::connect_timeout`, on the branch
`sync-cf-connect-timeout`. The branch `sync-cf-headers-and-url-path`
merges it at `fc59ceea48433714d97ba23bd27273d40aac11a2`.

## What Changes

- weir's workspace takes `livestore`, `livestore-schema`,
  `livestore-sync` and `livestore-sync-cf` at the fork's revision
  `fc59ceea48433714d97ba23bd27273d40aac11a2`, each in one commit, so a
  build holds one copy of each crate.
- `leader_sync` sets `connect_timeout` to `weir-bounded`'s `TRY_FOR`.
  Each connection's open, its TCP connection, TLS and upgrade, stops at
  the limit, fails as a socket that cannot open, and LiveStore tries
  the sync again.
- store-sync adds the requirement "A connection's open stops at the
  family's limit", with the scenario "A server that never answers the
  upgrade".
- A test serves a silent server on 127.0.0.1, on a runtime whose clock
  is paused, so it waits the limit in no real time.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `store-sync`: each connection's open stops at the family's limit, and
  the sync tries again.

## Impact

- `Cargo.toml` and `Cargo.lock`: LiveStore's four crates at the fork's
  new revision.
- `crates/weir-resident/src/sync.rs`: `leader_sync`'s client options.
- `crates/weir-resident/src/tests/sync.rs` and
  `crates/weir-resident/Cargo.toml`, whose tests take tokio's
  `test-util` for the paused clock.
- A tool that takes `weir-resident` takes LiveStore's crates at the new
  revision with its move of weir's pin
  (`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`).
  No tool takes `weir-resident` on its main yet.
