# Design

## Context

See proposal.md for why. `weir-resident` opens a tool's store through
LiveStore's Rust client and its Cloudflare backend
(`weir-resident-builds-on-livestore-tokio-and-tokio-tungstenite@59448fae95a1`,
`a-tool-opens-its-store-for-a-drive-through-weir-resident@fc50793fcba9`).
LiveStore's leader already knows two parts of the health:

- `Leader::is_connected` follows the backend's socket. The Cloudflare
  backend sets it when a socket opens and clears it when the socket
  closes.
- `Leader::sync_state` gives the leader's `SyncState`, whose `pending`
  holds each event that the leader holds on the host past the cloud's
  confirmed head.

LiveStore keeps no error of its sync. Its processor turns each failed
push, pull or connection into a retry on its own backoff, and the store
opens with `OnSyncError::Ignore`
(`a-store-syncs-with-its-object-while-host-toml-names-its-drive@2edddd294d83`).
`weir-resident`'s header provider in `src/sync.rs` already keeps the
refusal that stops the store's token asks (`a-host-has-no-runner@d655f73900fe`),
in a memory that only the provider reads.

The page of boomdrive-cloud shows a store's sync from LiveStore's own
connection, as its banner's `live` and `down` (`packages/ui/src/stores/sync.tsx`).
The host takes its `connected` from the same source, LiveStore's
connection, so the host and the page say the same thing of one store's
socket. flume, and every other tool that takes `weir-resident`, reads
the health through `weir-resident` alone, and shows it in its own
status (`agents-read-work-through-the-tools@9eae7b9d5b05`).

## Goals / Non-Goals

**Goals:**

- One call on an open store answers the four parts of its health, with
  no call to the network.
- LiveStore's code stays as it is, at weir's pin
  (`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision@ac0289e9480d`).
- Each scenario of `store-sync-health` is a unit test of
  `weir-resident`, with no network past 127.0.0.1
  (`logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`).

**Non-Goals:**

- A watch that wakes a tool when the health changes. A tool asks again
  when it shows its status.
- A change to how long the token refusal holds, to a pull that fails,
  or to a leader that stops. The health reports each one as it is.
- A refused event. The health has no part for it.

## Decisions

### 1. Each part of the health comes from LiveStore or from a watch on its backend

The decision `a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend@198bced1ed5c`,
proposed to Boom with this change, holds this choice.

- **Connected** is `Leader::is_connected`, read at the ask. After the
  store's shut, the store answers not connected, whatever the last
  value was.
- **The count of events that wait** is the length of the leader's
  `SyncState::pending`. The store keeps the leader's `sync_state`
  receiver from its opening, so the count after the shut is the one at
  the shut. The name is `waiting`, not `pending`: in weir, `pending` is
  the term of a delivery (`pending@fdf2408913b0`,
  `names-use-the-domains-terms@343c9fac7fc5`).
- **The last error** is kept by a watch of `weir-resident`'s own. The
  store wraps the backend that `make_ws_sync` makes in a `SyncBackend`
  that passes each call to it and keeps each failure: of `connect`, of
  each item of a `pull`, of `push` but `PushError::ServerAhead`, and of
  `ping`. The header provider keeps the failure of a token ask too.
  `ServerAhead` is not kept, as the sync pulls and pushes again after
  it. The words are the error's own `Display`. The last failure
  replaces the one before it.
- **The token refusal** is the refusal that the header provider keeps
  now. It moves from the provider's own memory into the store's
  health, which the provider reads before each ask and writes on a
  failure that `CallError::is_tried_again` refuses.

Options considered:

1. A watch of `weir-resident`'s own on LiveStore's backend, and
   LiveStore's leader for the connection and the count (chosen).
2. A change to the LiveStore fork that makes its processor publish its
   last error. Not taken: the fork is the person's to sign upstream,
   the processor answers each failure with a retry and keeps none, and
   the backend's trait already carries each failure that the watch
   needs.
3. The words of LiveStore's log lines. Not taken: a log line is no
   contract, and no other code of weir reads one.

### 2. The health is plain data, answered by one call

`OpenStore::health()` answers a `SyncHealth`, read at the moment of the
call:

```rust
pub enum SyncHealth {
    /// The store has no backend, and nothing of it leaves the host.
    NoBackend,
    /// The store syncs with its object in the cloud.
    Cloud(CloudSync),
}

pub struct CloudSync {
    pub connected: bool,
    pub waiting: usize,
    pub last_error: Option<SyncFailure>,
    pub token_refusal: Option<String>,
}

pub struct SyncFailure {
    pub words: String,
    pub at: OffsetDateTime,
}
```

The fields are public and the types derive `Debug`, `Clone`, `PartialEq`
and `Eq`, so a tool's own test builds a health to show with no store.
A new file `src/health.rs` holds the types and the store's shared
memory: the last error and the token refusal behind one mutex, and the
store's clock. The memory and the watch are crate-private.

Options considered: a `watch::Receiver` of the health (not taken: no
tool follows the health between two of its status's reads, and a watch
needs a task that merges three sources); one call (chosen).

### 3. The time of a failure is the store's clock

Each failure takes its time from a `tasks::Clock::system()` that the
store makes at its opening, so a test on tokio's paused clock reads
times that move with that clock, as resident-tasks' "The edge gives its
core the time of tokio's clock" gives. `Opening` gains no field.

### 4. A crate-private opening takes the maker of the backend

The body of `store::open` moves into a crate-private
`open_with(opening, tasks, stop, make)`, where `make` turns the sync's
address and its `ClientOptions` into LiveStore's
`SyncBackendConstructor`. `open` gives `make_ws_sync`. The watch of
decision 1 wraps whatever `make` gives. The tests of
`src/tests/health.rs` give a maker that answers a `MockSyncBackend`'s
constructor, from `livestore-sync`'s feature `testing`, which
`weir-resident` takes in its dev-dependencies alone. The mock connects
and falls on the test's word, fails the pushes and the pulls that the
test names, takes each other push, and holds the events of another
client that the test gives it. The store still has the cloud as its
backend, from a `host.toml` that names its drive, as each test of
`src/tests/sync.rs` writes one.

### 5. The scenarios of the token run against the socket

The scenarios of the token refusal and of the token in the health need
the header provider and LiveStore's socket, so their tests stay in
`src/tests/sync.rs`, beside its fake sync server. The fake server gains
a mode that refuses each upgrade with 401. Each other scenario of
`store-sync-health` is a test of `src/tests/health.rs` over the mock.
Each test takes the name of its scenario.

## Risks / Trade-offs

- [The words of a failure are LiveStore's `Display`, which can change
  at a new pin] → The tests compare a part of the words that the test
  gives, such as `401` or `key`, never LiveStore's whole sentence.
- [A socket that falls each 15 minutes, when the cloud ends a token's
  socket with 4401, leaves a pull's failure as the last error while the
  store is connected again] → `connected` and the failure's time say
  that the failure is past. A failure is still the last one.
- [A secret could reach the health through an error's words] → Each
  upgrade header's value stays out of LiveStore's errors, which name a
  header and never its value. A `CallError` holds no token, statement
  or key (`no-record-of-weirs-holds-a-secret@7e353b9f1b8d`). The test
  of a token given and its upgrade refused looks for the token in each
  part of the health and in its debug form.
- [A tool that never asks sees nothing] → The health is what the
  store can answer. Each tool's status asks for it; flume's does so in
  flume.

## Claims this design relies on

- `a-tool-opens-its-store-for-a-drive-through-weir-resident@fc50793fcba9`:
  the store is `weir-resident`'s, so its health is too.
- `a-store-syncs-with-its-object-while-host-toml-names-its-drive@2edddd294d83`:
  the store's backend, and no backend otherwise.
- `weir-resident-builds-on-livestore-tokio-and-tokio-tungstenite@59448fae95a1`:
  the health reads LiveStore's leader and wraps its backend.
- `each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision@ac0289e9480d`:
  the pin stays.
- `the-residents-skeleton-is-the-one-weir-crate-that-keeps-state@378624c881e2`:
  the health's memory lives in the store, in the one crate that keeps
  state.
- `a-host-has-no-runner@d655f73900fe`: the token refusal that stops the
  store's asks.
- `a-copy-takes-back-an-event-the-cloud-refuses-and-shows-it@96e078f794e3`:
  a copy's sync state shows on a host in the tool's status.
- `agents-read-work-through-the-tools@9eae7b9d5b05`: a tool reads the
  health from its resident.
- `no-record-of-weirs-holds-a-secret@7e353b9f1b8d`: no secret in the
  health.
- `names-use-the-domains-terms@343c9fac7fc5` and `pending@fdf2408913b0`:
  the count is `waiting`.
- `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`
  and `weir-residents-kit-makes-a-unit-test-the-easy-test@370ebe06a494`:
  each scenario is a unit test.
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`,
  `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`
  and `weirs-test-code-names-no-tool-either@eefaa714b65f`: the docs and
  the tests name no tool.
