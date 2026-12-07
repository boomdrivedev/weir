# Design

## Context

See proposal.md for why. The brief is finding 3 of boomdrive-cloud's
`design/research/2026-12-07-flume-store-pattern-review.html`: only a
typed refusal from the Worker is remembered, and even that is asked
again each hour; a failed pull retries with backoff; a stopped leader
fails every commit with its cause.

`weir-resident` builds the store's leader through LiveStore's Rust
client at the revision weir's workspace pins
(`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision@ac0289e9480d`).
In that client's sync processor, the option `on_sync_error` decides
three things:

| What happens | `Ignore` | `Shutdown` |
|---|---|---|
| A pull fails with an unknown error | marked done, never started again | the leader stops with the cause |
| A pull or a push panics | the pull is marked done; the push is tried again | the leader stops with the cause |
| The leader stops on a fault of its own | no cause is recorded | the cause is recorded |

A pull that fails as offline is pulled again after a backoff of 1 to
30 seconds with jitter, or at once where the socket comes back; a push
that fails is pushed again after the same backoff. LiveStore's
`BackendOverride` wraps a backend and replaces its pull and its push.

The claims this design rests on:

- `a-store-syncs-with-its-object-while-host-toml-names-its-drive@2edddd294d83`
- `a-host-has-no-runner@d655f73900fe`: the Worker refuses a revoked
  host's key, and each tool's sync ends at its next token. A refusal
  kept for an hour still ends the sync at its next token, and each ask
  after the hour is refused again.
- `an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff@947e1b7e17c7`:
  a failure that is not kept is asked again on LiveStore's backoff,
  which is bounded and has jitter, never with no pause.
- `weirs-retry-policy-is-the-familys-backon@07c99c918ce4`: unchanged.
  Within one call, weir-attach still tries again only what its policy
  names; this change is about the next connection.
- `a-tool-opens-its-store-for-a-drive-through-weir-resident@fc50793fcba9`
- `weir-resident-builds-on-livestore-tokio-and-tokio-tungstenite@59448fae95a1`
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`
- `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`
  and `weirs-test-code-names-no-tool-either@eefaa714b65f`
- `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`

## Goals / Non-Goals

**Goals:**

- A passing failure of the token's ask never stops a store's sync.
- A pull that fails is pulled again, never left until a later event.
- A commit to a store whose leader stopped fails with the leader's
  cause, whether it waited on the leader or came after.

**Non-Goals:**

- The rest of finding 3: `weir-resident` showing each store's
  connection, pending events, last error and refusal, and the tool
  showing them.
- An event the cloud refuses for good
  (`a-copy-takes-back-an-event-the-cloud-refuses-and-shows-it@96e078f794e3`,
  finding 1). It needs a typed refusal from LiveStore's server.
- A change to LiveStore's client. weir pins it, and the fix lives in
  weir's use of it.

## Decisions

Decision 1 is proposed to Boom as
`a-stores-sync-keeps-the-clouds-refusal-of-its-token-for-an-hour@829ea74a901e`,
and decisions 2 and 3 as
`a-stores-leader-records-its-cause-and-pulls-again-after-a-failed-pull@2f671635d510`.

### 1. Only the cloud's typed refusal is kept, for an hour

The header provider keeps a failure of the token's ask only where the
call failed `Failure::Refused` at a status under 500: the Worker
answered with one of its typed refusals, `key`, `removed`, `store` and
the rest. It keeps the refusal's words and its time on tokio's clock.
Each connection within `REFUSAL_KEPT_FOR`, an hour, of the refusal fails
with those words and asks nothing. The first connection after it asks
again, and a new refusal is kept from its own time.

Every other failure is kept nowhere: a try that reached no Worker, a
try stopped at its limit, a busy answer, an answer of 500 or more with
or without a refusal's body, an answer weir does not read, a host that
is not attached, a `host.toml` or a key that cannot be read, and a word
refused before the call. Each fails that connection, and LiveStore's
backoff opens the next.

`CallError::is_tried_again` does not change. It says whether weir's
policy tried the call again within the call; the sync's keeping of a
refusal is a separate question, so `weir-resident` decides it with its
own test over `CallError::failure`.

The path not taken: keeping a refusal until the store opens again, as
before, which the review shows stops the sync for good on one passing
fault; and keeping no refusal, which asks a cloud that has revoked the
host every 30 seconds for as long as the tool runs.

### 2. The leader records its cause, synced or not

The leader of a store synced with the cloud runs with
`OnSyncError::Shutdown`, as the leader of a store with no backend
already does. Where it stops on a fault of its own, it records the
cause, LiveStore's session shuts on it, and `OpenStore::commit`, which
already waits on the leader's cause beside its head, fails each commit
that waits and each later one with `CommitError::Stopped` and that
cause. A commit no longer waits 30 seconds for a leader that has
stopped.

A fault of the leader's own that a pull meets, such as a cursor that
cannot be read from the store's event log, now stops the leader with
its cause; before, it marked the pull done and left the store unsynced
with no word.

### 3. The backend gives a failed pull as one that did not reach the object

`Shutdown` alone would stop the leader on any pull that fails with an
unknown error, and on a panic in a pull or a push. So the backend that
`make_ws_sync` makes is wrapped in LiveStore's `BackendOverride`:

- Its pull stream is caught for a panic, and an unknown error or a
  panic is given as `PullError::IsOffline`, with the error's words. The
  leader pulls again after its backoff, as it pushes again after a
  failed push.
- Its push future is caught for a panic, which is given as
  `PushError::Unknown`, a failed push that the leader pushes again, as
  it did under `Ignore`.
- An error that names a different log keeps its own kind, and stops the
  leader as `OnBackendIdMismatch::Shutdown` asks.

The path not taken: changing LiveStore's client, in the fork weir pins,
to pull again after an unknown error and to record a cause under
`Ignore`. That is a change to another repository and a new pin, for a
behaviour that weir can have from LiveStore's own override.

### 4. `futures` for the wrapped streams

The wrapper maps and catches LiveStore's `BoxStream` and `BoxFuture`,
which are `futures`' types. The workspace takes `futures` at `0.3`,
with `std` alone, the version already in the lock through LiveStore, so
a build holds one copy.

## Risks / Trade-offs

- A pull that fails the same way each time is pulled again each 30
  seconds for as long as the store is open. That is the push's
  behaviour already, and it is bounded.
- A host whose key or `host.toml` cannot be read asks again on
  LiveStore's backoff, reading the file or the credential store each
  time, at most every 30 seconds or so.
- A revoked host asks the cloud once an hour for each open store,
  refused each time.
