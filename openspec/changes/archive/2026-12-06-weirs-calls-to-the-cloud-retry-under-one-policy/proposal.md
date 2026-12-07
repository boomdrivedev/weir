# Proposal

## Why

`weir-attach` calls the cloud's Worker with `ureq`, a blocking client:
one try for each call, which nothing stops before its limit, and no
reading of `Retry-After`. Each caller tries again in its own way, and
`weir-resident` asks for its sync token on tokio's blocking pool. The
person chose `reqwest` on tokio under one retry policy
(`weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy`),
so that weir's calls to the cloud handle backoff and the cloud's errors
in one place, with a maintained library.

## What Changes

- **BREAKING** `attach`, `sync_token` and `forge_token` are `async`.
  Each runs on its caller's tokio runtime. `weir-attach` starts no
  runtime and no thread of its own.
- `weir-attach` calls the Worker with `reqwest` over rustls on ring,
  with webpki's roots, and drops `ureq`. The client follows no
  redirect, reads at most 64 KiB of an answer, takes no proxy, and
  keeps no connection past its call.
- The sync token and forge token calls try again under one policy, the
  exponential backoff with jitter of the crate `backon`, which sluice
  and flume already take, bounded in tries and in total time. They try again after a try that
  reached no Worker, a try stopped at its limit, and the answers 429,
  502, 503 and 504. Each try signs a statement of its own, with a
  fresh nonce.
- A call waits as long as the cloud's `Retry-After` names, within the
  policy's bound. A wait past the bound ends the call at once.
- An answer that refuses the call is never tried again. The attach
  makes one try.
- Each try stops at `TRY_FOR`. The caller's halt ends the call before a
  try, during a try and during a wait.
- **BREAKING** `CallError::Failed` names how many tries the call made,
  `Failure` gains `Busy` for the answers that the policy tries again,
  and `KeyStore` takes `Send` and `Sync`, so that each call's future is
  `Send`.
- `weir-bounded`'s `Halt` gains `wait`, which a call awaits beside its
  try.
- **BREAKING** `weir-resident`'s `Tokens` gives a future. The sync asks
  for its token on the store's runtime, not on tokio's blocking pool,
  and the store's shut ends an ask in flight.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `host-calls`: each call is async on its caller's runtime; the sync
  token and forge token calls try again under one policy and honour
  `Retry-After`; a refusal and the attach have one try; the caller's
  halt ends a try in flight and a wait; the client reads no proxy.
- `remote-limit`: a halt can be awaited.
- `store-sync`: a store's ask for its token runs on the store's runtime
  and ends at the store's shut.

## Impact

- `Cargo.toml` and `Cargo.lock`: `reqwest` at the version that
  `livestore-sync-cf` already takes, `backon` and `webpki-roots` join,
  and `ureq` goes.
- `crates/weir-attach`: `calls.rs`, `tokens.rs`, `error.rs`,
  `keychain.rs`, `lib.rs`, its `Cargo.toml`, its unit tests and
  `tests/cloud.rs`.
- `crates/weir-bounded`: `halt.rs` and its `Cargo.toml`, which takes
  tokio's `sync` alone.
- `crates/weir-resident`: `sync.rs`, its tests and `tests/cloud.rs`.
- flume's attach and flume host call the async calls when flume takes
  weir's next revision. That is flume's own change.
