# Design

## Context

See proposal.md for why. This section holds what shapes the approach.

**The family's claims.** The person accepted these in entry 2621, with
the narrative `the-familys-domains-and-their-stores`, and this design
builds on each:

- `each-tool-keeps-its-own-store-for-each-drive`: a store has one
  process that leads it on a host, and with the cloud each store syncs
  with an object of its own for the drive.
- `a-store-syncs-only-through-boomdrive-cloud`: a store syncs only with
  its object, while its host is attached. Otherwise it has no backend.
- `the-shared-framework-is-livestore-and-effect`: on the host, a store is
  SQLite through LiveStore's Rust client, and `@livestore/sync-cf` orders
  its events.
- `the-residents-skeleton-is-the-one-weir-crate-that-keeps-state` and
  `one-weir-crate-holds-the-residents-skeleton-and-its-child-ownership`:
  one weir crate keeps state and owns tasks past a call (decision 1).
- `a-store-of-a-drive-is-named-by-its-store-and-its-drive`: a store id
  is `<store>_<drive>` (decision 2).
- `a-host-that-is-not-attached-serves-one-drive-named-local` and
  `an-unattached-host-keeps-one-drive-of-its-own-named-local`, proposed
  by S1 and F1: the drive `local` and its stores, which never sync
  (decision 5).
- `a-host-has-no-runner`: each tool syncs its own store.
- `a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate`
  and `a-residents-core-stays-synchronous-behind-a-tokio-edge`: the
  store's tasks run on the resident's tokio edge (decision 4).
- `no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit`,
  `no-record-of-weirs-holds-a-secret`, `no-credential-in-the-repository`,
  `weirs-code-names-no-tool-of-the-family-and-no-source` and
  `weirs-test-code-names-no-tool-either` (decisions 7, 11).

**F1 and S1 today.** Each opens its store through LiveStore's in-process
adapter, with a leader whose storage is a folder and that has no sync
backend:

| | flume (F1) | sluice (S1) |
|---|---|---|
| Folder | `<state>/stores/<store id>/` | `<host folder>/stores/<store id>/` |
| One leader | `leader.lock` in the store's folder | the host process's `host/lock` |
| Client id | `client-id` in the folder, 32 random hex digits | the host's name, kept nowhere |
| Session | `flume-host` | `host` |
| Commit | returns once the leader confirms the head, within 30 seconds | returns once the leader's local head reaches the commit |
| End | a task on the resident's `TaskTracker` that its `CancellationToken` stops | `Stores::shut` before the host process ends |
| Drive | `local` | `local` |
| LiveStore | `livestorejs/livestore-contrib` at `a5346d4` | the same |

**The cloud.** boomdrive-cloud's main takes a store's sync at
`GET /sync?storeId=<id>&transport=ws`, a WebSocket upgrade. A host's
sync opens only on `Authorization: Bearer bds1.<secret>`, a sync token
for the store that ends fifteen minutes after its issue. The store's
object closes the socket with 4401 at the token's end. The Worker hands
the object no payload. The test store `test_<drive>` has the version 1
events `NoteWritten`, whose permission a host holds, and `NoteArchived`
(the cloud's `store-sync`, `store-pushes` and `host-sync-tokens` specs).

**W2.** `weir-attach` reads `host.toml` at a path its caller gives,
keeps the host's key, and gives a sync token by one bounded call,
`sync_token(words, path, keys, store_id, held, now, halt)`. It gives
`held` back where it is not due, and keeps no token past the call.

**LiveStore's Cloudflare backend in Rust.** At upstream's head,
`a5346d4`, `livestore-sync-cf` opens its socket from the URL alone, and
writes `<url>/?storeId=`, so the path `/sync` becomes `/sync/`, which
the Worker does not take. The person's fork, `afterthought/livestore-contrib`,
holds both fixes on the branch `sync-cf-headers-and-url-path` at
`cf7fd4cb121b046e8785303ec9d06faf3b9b75e5`:

- `ClientOptions::upgrade_headers`, an async provider that the client
  asks before each connection, the first and each reconnection. A
  provider that fails fails that connection as one that cannot open,
  and LiveStore tries again. Upstream: livestorejs/livestore-contrib#120.
- `sync_url`, which keeps the URL's path as `makeWsSync` does:
  `wss://host/sync` opens `/sync?storeId=...`. A second pull request
  from the branch `sync-cf-url-keeps-its-path` carries it upstream.

Nothing else differs from `a5346d4`. The client's WebSocket is
`tokio-tungstenite` 0.30 with its default features, which hold no TLS.

## Goals / Non-Goals

**Goals:**

- One way that every tool opens its store for a drive, which fits both
  F1's and S1's stores as they are written.
- While `host.toml` names the store's drive, a store that syncs with its
  object, with a fresh sync token on each upgrade.
- While it does not, a store that stays on the host and opens no
  connection.
- A sync proven against C1's object in the cloud's local stage.

**Non-Goals:**

- Moving flume's or sluice's stores to this crate. F3, F4 and S2 do it.
- Which drive a repository belongs to. The tool names the drive.
- The rest of the resident's skeleton: the socket, its `hello`, the
  hand-over, the end when idle, and the ownership of children.
- What a host does with a `<store>_local` store once it attaches.
- A push that the object refuses. The tool commits only events that its
  schema lets a host push, and LiveStore's leader keeps the store open
  (decision 6).
- Detaching a host while its stores are open.

## Decisions

### 1. One crate, `weir-resident`, the resident's skeleton

`crates/weir-resident`, the moon project `resident`, is the one crate
that `the-residents-skeleton-is-the-one-weir-crate-that-keeps-state`
lets keep state. An open store holds a lock, a leader, tasks on its
tool's runtime, and its sync token between connections, so the opening
belongs there and in no other crate. The skeleton's other parts join
the same crate in their own changes. Its crate doc says what it keeps
and names the claim.

It holds two modules:

- `store`: the store's id, its folder, its lock, its client id, its
  opening, a commit and its end (decisions 2 to 4).
- `sync`: the backend that `host.toml` gives, the sync's URL, the token
  source and the provider of each upgrade's headers, and the TLS
  provider (decisions 5 to 7, 9).

The crate takes no tool's name. A tool gives its store's name, its
state folder, its LiveStore schema, its first client id, the path of
`host.toml`, the calls' word and scheme, and its key store. The crate is
named for what it holds, the resident's skeleton, and its capabilities
for the behaviors, `tool-stores` and `store-sync`. `store-sync` keeps
the cloud's name for the same behavior, so a reader matches the two
sides.

Alternatives: the opening in `weir-attach`. That crate keeps no state
past a call, and its rule holds. A crate of its own, `weir-store`. A
second crate that keeps state needs a new version of
`no-crate-keeps-state-or-outlives-its-call`, which names one exception.

### 2. The store's id: `<store>_<drive>`, checked before any folder

`StoreName` is 1 to 32 lowercase letters and digits that starts with a
letter, as the cloud takes it. `DriveId` is letters, digits, `-` and `_`,
and not empty: LiveStore's alphabet for a store id, which a UUID and
`local` both keep. The store's id is the name, `_`, and the drive. Each
check refuses before a folder is made, naming the text it refused.

weir does not check that the cloud speaks the store's name. The Worker
answers 404 for a store it does not speak, and the sync token's ask is
refused with `store`. The tool reads that from the token source's error
(decision 7).

### 3. The folder, its one leader and its client id

A store lies in `<state>/stores/<store id>/`, where `<state>` is the
folder that the tool gives. LiveStore's leader keeps `eventlog.db` and
its state database there, through `Storage::Folder`. flume gives its
state folder, and sluice gives `host/`, so each tool's stores stay where
F1 and S1 put them.

The opening takes `leader.lock` in the folder with `File::try_lock`, and
holds it until the store shuts. A second opening is refused at once,
naming the folder. The lock is the store's own, so two tools, or a tool
and a test, never lead one store even where a tool's own lock is
missing. sluice's `host/lock` stays its own, around it.

The client id is read from `client-id` in the folder. Where the folder
holds none, the opening writes the first client id that the tool gives,
or else 16 random bytes from `getrandom` in hex, through a file beside it
renamed onto `client-id`. flume's stores already hold one. sluice gives
its host's name as the first client id, so `sluice_local` keeps the
client id it was written under. A random id names no machine, which
`no-crate-keeps-state-or-outlives-its-call` asks of weir's own choice.

The session id is `resident`, fixed. LiveStore's session names a
process's session of one client, and every opening is a new one. The
scenario "A store that a tool opened on its own" holds a store written
under another session, as F1's `flume-host` and S1's `host` wrote theirs.

Alternatives: sluice's lock alone, the tool's. Then a second process of
a tool with no such lock leads the same folder. The host's name as every
store's client id. Two hosts with the same name would write one client's
events into one object.

### 4. A commit, and the store's end

`open(opening, tasks, stop)` runs on the tool's tokio runtime and
returns `OpenStore`, which is `Send` and `Sync`. It gives the store's
id, folder, client id and backend, LiveStore's `Store` and `Leader` for
the tool's reads, and two acts:

- `commit(events)` takes LiveStore's `EventInput`s, commits them in one
  batch, and waits on the leader's sync state until its local head
  reaches the commit's head, or the leader's shutdown cause is set. It
  fails past 30 seconds, as F1's does. The wait is on the local leader
  alone: a commit never waits on the network.
- `shut()` drains the session, stops the leader, and lets the lock go.

One task on the tool's `TaskTracker` owns the end: it waits on the
`stop` token or on `shut()`, whichever comes first, and shuts the store
once. This is F1's pattern, and S1's `Stores::shut` calls `shut()`.

Alternatives: S1's wait with no limit. A leader that never confirms then
holds the tool's call for ever. F1's owner task that answers every act
by a channel. LiveStore's `Store` is `Send` and `Sync`, so the tool
calls it directly, and only the end needs one owner.

### 5. The backend follows `host.toml`

The opening reads `host.toml` through `weir-attach`'s `read_attachment`
at the path the tool gives, before it makes the folder:

| Case | Backend |
|---|---|
| The drive is `local` | none, and `host.toml` is not read |
| The tool gives no path | none |
| No `host.toml` at the path | none |
| `host.toml` names the drive | the cloud's object at its `cloud_origin` |
| `host.toml` names other drives alone | none |
| `host.toml` does not read | the opening is refused, naming the file and each refusal |

`local` never syncs, even where `host.toml` names a drive `local`: no
drive of the cloud has that id. So the opening of a `local` store reads
no `host.toml`, and a `host.toml` that does not read refuses the opening
of a store of a drive other than `local` alone: a host's own drive works
the same whatever its attachment holds. A store of a drive that
`host.toml` no longer names still opens, with its events, on the host
(`no-open-source-tool-needs-the-cloud`). The opening answers
`Backend::None` or `Backend::Cloud { origin }`, so the tool can say
which.

Alternatives: reading `host.toml` for the drive `local` too, and
refusing its opening where the file does not read. The store would still
take no backend, so the refusal would hold a host's own drive on a file
that its store never uses, and a tool would stop working on a host whose
attachment a later weir wrote.

The backend is fixed for as long as the store is open. A change to
`host.toml` takes effect at the next opening.

### 6. The sync: LiveStore's Cloudflare backend at `/sync`

Where the backend is the cloud, the leader's builder takes
`SyncOptions` with:

- `backend`: `make_ws_sync(<url>, ClientOptions { upgrade_headers, .. })`,
  where the URL is `wss://<host>/sync` for an `https` origin and
  `ws://<host>/sync` for an `http` one. The fork's client adds
  `?storeId=<id>&transport=ws` to that path. No sync payload is given:
  the Worker hands the object none.
- `live_pull: Some(true)`: events that the page or another host pushes
  reach the tool's tables as they happen.
- `initial_sync: Skip`: the opening waits on no network.
- `on_sync_error: Ignore`: a failed sync leaves the store open on the
  host, and LiveStore tries again on its backoff, 1 second doubling to
  30.
- `on_backend_id_mismatch: Shutdown`: where the object's log is not the
  one the store synced with, the leader stops and names the cause, and
  each commit then fails naming it. `Reset` would drop the host's
  events that the object never took.

A push that the object refuses is LiveStore's to handle under
`on_sync_error`. The tool's schema names the events that a host may
push, and the cloud checks the same schema.

### 7. Each upgrade carries a fresh sync token

The `upgrade_headers` provider holds the store's last token in memory,
in a `Mutex<Option<SyncToken>>`. At each ask it calls the token source
with the store's id and the token it holds, keeps what it gets, and
answers `[("authorization", "Bearer <token>")]`.

The token source is a seam, `Tokens`, with one call:
`token(store_id, held) -> Result<SyncToken, String>`. Its one real
implementation, `AttachedTokens`, holds the path of `host.toml`, the
key store and the calls' `Words`, and calls `weir_attach::sync_token`
with the system clock's time on `tokio::task::spawn_blocking`, since
the call is blocking `ureq`. The tests give a fake (decision 11).

- **Renewal.** `sync_token` gives the held token back while it is not
  due, and asks the Worker from five minutes before its end
  (`a-sync-token-is-renewed-five-minutes-before-its-end`). The store's
  object closes the socket with 4401 at the token's end. LiveStore
  connects again, the provider asks again, and the token is due, so
  the upgrade carries a new one. No timer runs.
- **The limit.** weir's call to a remote is the token's ask, one try to
  `TRY_FOR` through `weir-attach`. Its `Halt` is the store's own, halted
  when the store shuts, so a shut store sends no ask. The socket is the
  leader's, and it lives as long as the store syncs.
- **A token that cannot be had.** The provider's error names the call
  and the refusal, as `CallError` writes them, which hold no token,
  statement or key. LiveStore fails that connection as one that cannot
  open, and tries again on its backoff. The store stays open, and
  commits are held on disk.
- **The secret.** The token lives in the provider's memory and in the
  upgrade request alone. No `Debug` form, error or line of the crate
  holds it (`no-record-of-weirs-holds-a-secret`).

Alternatives: a proactive reconnection before the token's end. It needs
a timer and a hook into LiveStore's client, and the cloud's 4401 already
ends the socket at the right time. The token in the sync payload. The
payload goes in the URL, which logs record, as C1's design refused.

### 8. LiveStore's Rust crates from the person's fork, one revision for every build

The person chose, on 2026-12-01, to pin LiveStore's Rust crates to the
fork's revision until upstream merges both pull requests. The workspace
declares `livestore`, `livestore-schema`, `livestore-sync` and
`livestore-sync-cf` at
`git = "https://github.com/afterthought/livestore-contrib", rev = "cf7fd4cb121b046e8785303ec9d06faf3b9b75e5"`,
each with a comment that names the two pull requests. `weir-schema`'s
test pin of `livestore-schema` takes the workspace's, so weir's build
holds one copy of each crate. `livestore-schema` did not change between
`a5346d4` and `cf7fd4c`, so `weir-schema`'s committed fixtures stand.

Cargo takes a git source at another URL or another revision as another
crate. A tool whose build holds LiveStore at `a5346d4` and
`weir-resident` at the fork's revision gets two copies of each crate,
and its `Schema` and `EventInput` are not the types that the opening
takes. So:

- flume and sluice keep `a5346d4` while their stores open in their own
  code. They hold no backend, and nothing in their builds takes the
  fork.
- Each moves its LiveStore pin to the fork's revision in the change that
  first takes `weir-resident`, S2 for sluice and F3 or F4 for flume, in
  the same commit as its move of weir's pin.
- Once upstream merges both pull requests, weir moves its pin back to
  `livestorejs/livestore-contrib` at a revision that holds them, and
  each tool follows with its next move of weir's pin.

This design proposes the rule to Boom as the decision
`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`.

Alternatives: a `[patch]` in each tool that points upstream's URL at the
fork. Cargo reads a patch only in the top workspace, so each tool writes
its own, and removing it is a change of each tool too. Waiting for
upstream's merge, which holds W3 and every change that rests on it.

### 9. A `wss://` origin, over rustls

The workspace takes `tokio-tungstenite` 0.30, the version that
`livestore-sync-cf` takes, with the feature `rustls-tls-webpki-roots`
and no other. Cargo builds one `tokio-tungstenite` with the union of the
features, so LiveStore's client reaches a `wss://` origin. The roots are
webpki's, as `ureq`'s are.

`rustls` 0.23 is in the build through `ureq`, with `ring`. The opening
installs `ring`'s provider as the process's default where none is
installed, before any connection, so a tool whose build also turns on
`aws-lc-rs` still connects. A later install by the tool is its own.

### 10. Libraries

Each is maintained, and each was chosen as follows:

- `livestore`, `livestore-schema`, `livestore-sync` and
  `livestore-sync-cf`: LiveStore's Rust client and its Cloudflare
  backend, the framework that `the-shared-framework-is-livestore-and-effect`
  names, from the fork (decision 8).
- `tokio` 1, with `rt`, `sync`, `time` and `macros`: the runtime that
  LiveStore's store runs on, and the residents' edge.
- `tokio-util` 0.7, with `rt`: `TaskTracker` and `CancellationToken`, as
  `a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate`
  names.
- `tokio-tungstenite` 0.30, with `rustls-tls-webpki-roots`, and `rustls`
  0.23, with `ring`: TLS for LiveStore's socket (decision 9).
- `weir-attach`, `weir-bounded`, `time` and `getrandom`: weir's own, for
  `host.toml`, the token, the halt, the clock and the client id.
- Tests: `weir-schema`, to check the test store's committed Rust;
  `tempfile`; `serde` and `serde_json`; `ureq` for the stand-in member's
  routes; and `tokio-tungstenite`'s server half for the fake sync server.

No other framework is taken, and no actor crate.

### 11. The tests

Unit tests start no process, and each runs on a runtime it builds
(`logic-is-tested-as-units-and-few-tests-run-the-binary`):

- `src/tests/names.rs`: the crate names no tool, as `weir-attach`'s
  test reads it.
- `src/tests/ids.rs`, `src/tests/folder.rs`, `src/tests/commit.rs`: the
  `tool-stores` scenarios, with a scratch state folder and a schema of
  one event and one table.
- `src/tests/backend.rs`: the backend table, with `host.toml` files
  written by `weir-attach`'s `write_attachment` and a fake `Tokens` that
  counts its asks.
- `src/tests/sync.rs`: a fake sync server on `127.0.0.1`, built on
  `tokio-tungstenite`'s `accept_hdr_async`, which records each
  upgrade's path, query and `authorization`, and closes the socket with
  a code the test sets. With a fake `Tokens` that gives `token-1`, then
  `token-2`, it holds the scenarios of each upgrade's token, a 4401
  reconnection, and a refused ask. A plain TCP listener holds "A sync
  over TLS".

The tests use the store `notes`, the drive `local` or a UUID, and the
words `example` and `ExampleHost`. No test holds a real token or key
(`no-credential-in-the-repository`).

### 12. The proof against C1's object, in the cloud's local stage

`crates/weir-resident/tests/cloud.rs` holds a test ignored unless named,
`a_note_reaches_a_second_host`. It reads `WEIR_RESIDENT_ORIGIN`,
`WEIR_RESIDENT_WORD` and `WEIR_RESIDENT_SCHEME`. As the stage's
stand-in member, it makes a drive and two attach codes through
`/api/account/drives` and `/api/account/attach-codes`. Two hosts attach
through `weir-attach`, each with its key in a store in memory and its
`host.toml` in its own scratch folder. Each opens `test_<drive>` in its
own state folder through `weir-resident`, with a `Tokens` that wraps
`AttachedTokens` and keeps each token it gives in the test's memory. The
first commits `v1.NoteWritten`, and the test waits up to 30 seconds for
the second's `notes` table to hold it. It then reads every file of both
store folders for each token's secret, and finds none.

The test store's schema is the cloud's version 1, copied to
`tests/fixtures/test-store/schema/v1/` from boomdrive-cloud's
`workers/control-plane/stores/test/schema/v1/`, with its Rust written by
`weir schema gen` to `tests/fixtures/test-store/rust/` and held to the
schema by `weir_schema::check` in a unit test.

`crates/weir-resident/cloud.sh` is `weir-attach`'s `cloud.sh` with the
crate's names: it takes `WEIR_RESIDENT_CLOUD_TREE`, `WEIR_RESIDENT_WORD`
and `WEIR_RESIDENT_SCHEME`, serves the Worker by the checkout's own
`moon run control-plane:preview` on a free port, runs
`cargo test -p weir-resident --test cloud -- --ignored`, and stops the
stage on exit. `resident:cloud` runs it with no layer, `cache: false`
and `runInCI: false`, as `attach:cloud` does: it needs a checkout of a
private repository and serves a stage.

Alternatives: one script that both crates call. It changes W2's proven
script and its environment's names for a script of 60 lines.

### 13. The claims this design proposes to Boom

Each names `a-store-syncs-only-through-boomdrive-cloud` as its cause,
so the person accepts them in one batch:

- `a-tool-opens-its-store-for-a-drive-through-weir-resident`
  (decisions 1 to 4), for the whole system.
- `a-store-syncs-with-its-object-while-host-toml-names-its-drive`
  (decisions 5 to 7), for the whole system.
- `each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`
  (decision 8), for the whole system, with the person's words.
- `weir-resident-builds-on-livestore-tokio-and-tokio-tungstenite`
  (decisions 9 and 10), for weir.
- A new version of `a-sync-token-is-renewed-five-minutes-before-its-end`:
  `weir-attach` keeps no token past a call, and an open store's sync
  holds its token in memory (the `host-sync-tokens` delta).

## Risks / Trade-offs

- [LiveStore's Rust client is experimental, and the fork's two fixes
  are not upstream yet.] → weir takes one revision, and only
  `weir-resident` names LiveStore's client. A pin move is a change of
  its own, and decision 8 says how each tool follows.
- [`livestore-sync-cf` gives a connection no limit of its own, so a
  connection that hangs holds the store offline until the operating
  system ends it. Its ping of 10 seconds bounds only an open socket.] →
  A commit never waits on the network, and the token's ask, weir's one
  call to a remote, has its limit. A limit on the connection is a pull
  request of its own upstream.
- [A store whose object's log changed stops its leader.] → Each commit
  then fails, naming the cause, and nothing the host wrote is dropped.
  The tool says it, and the person decides.
- [The cloud ends a socket at its token's end, so a sync pauses for one
  reconnection each fifteen minutes.] → LiveStore's first retry is one
  second after the close, and the pull resumes from its cursor.
- [Feature unification gives every crate in a tool's build the TLS
  feature of `tokio-tungstenite`.] → It adds TLS to a WebSocket and
  changes nothing else.
- [A tool's build with two TLS providers.] → The opening installs
  `ring` where no provider is installed (decision 9).
- [The proof needs a checkout of boomdrive-cloud and its stage.] → It
  runs as `attach:cloud` runs, and no gate runs it.

## Migration Plan

Nothing opens a store through `weir-resident` yet. Once it lands, S2
moves sluice to it, and F3 or F4 moves flume. Each move keeps its
store's folder, its events and its client id (decision 3). Rolling back
is a move of a tool's weir pin back: the store's folder stays as
LiveStore wrote it, and the tool's own opening reads it again.
