# Design

## Context

See proposal.md for why.

**The cloud's socket.** The cloud's host-socket spec, on its main, holds
the requirement "The socket opens at the host's call of version 1 on its
key's statement". `GET /host/v1/connect` takes a WebSocket upgrade only
with `Authorization: <scheme> <key>.<time>.<nonce>.<signature>`, taken as
a host's call is taken: its time within 300 seconds, its key one the cloud
holds, its nonce new for that key, and its signature over
`<word>.v1 connect` with the origin, the key, the time and the nonce. The
cloud's own code forms that context with no field after the nonce, where
the sync token's and the forge token's contexts end with the store id or
the repository. The cloud reads the origin from the upgrade's own address,
as the URL standard writes an origin, so a socket opened at
`wss://cloud.example` is signed over `https://cloud.example`, the
`cloud_origin` that `host.toml` holds. Any other statement is answered
401 with the refusal `statement`: a time 301 seconds off, another origin,
another context, a key the cloud does not hold, or a nonce taken before.

**weir-attach today.** `statement.rs` forms each context and each ask's
header, and keeps `context`, `header` and `fresh_nonce` private to the
crate. `sync_token` and `forge_token` read `host.toml` at their caller's
path, read the key kept for it, sign at their caller's time, and make one
try. A store's sync in `weir-resident` opens its own socket: `url_of`
turns the cloud's origin into `wss://<host>/sync` or `ws://<host>/sync`,
and each upgrade carries a sync token that `sync_token` gives.

**The claims this design builds on.** `boom query --path weir:<file>`
gives weir's rules for each file the change touches, with no context of
their own:

- `a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach`:
  for the `host.toml` at a path, its key store, the calls' words and a
  time, `weir-attach` gives the connect's address and its
  `Authorization` header. This design builds to it (decisions 1, 2), and
  differs from it in two words alone. The claim names the tool that holds
  the socket, and weir's function names no tool. The claim says "the
  connect's address", and this design fixes that address as a socket's,
  over `wss` or `ws` (decision 5).
- `a-host-has-no-runner`: the tool that holds the host's socket holds it,
  and `weir-attach` is the one crate through which each tool reads
  `host.toml` and signs.
- `weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller`:
  the caller gives the word, the scheme and the path (decision 1).
- `weirs-code-names-no-tool-of-the-family-and-no-source`,
  `weirs-test-code-names-no-tool-either`: the function, its type and its
  tests name no tool, and the crate's names test reads them.
- `no-crate-keeps-state-or-outlives-its-call`: the function answers from
  its inputs, reads no clock, and keeps nothing (decision 3).
- `no-record-of-weirs-holds-a-secret`, `no-credential-in-the-repository`:
  no debug form or error holds the header, and the tests sign with RFC
  8032's published test key or a key made at run time (decision 4).
- `a-hosts-key-is-kept-under-the-path-of-its-host-toml`: the key is read
  through `key_of` for the path, as the asks read it.
- `no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit`,
  `an-in-process-call-to-a-remote-reads-its-halt-before-its-try`: weir
  makes no call for an upgrade, so neither binds the function. The test
  that opens a socket at the local stage holds its own open to `TRY_FOR`
  (decision 6).
- `logic-is-tested-as-units-and-few-tests-run-the-binary`: unit tests
  prove the statement and the address. One ignored test proves the socket
  at the cloud's local stage.

## Goals / Non-Goals

**Goals:**

- One public function of `weir-attach` that gives the upgrade of a host's
  socket, so that no tool signs a statement of its own.
- One owner of the address of a socket at the cloud's origin.

**Non-Goals:**

- Opening, holding or reading the socket, its messages and its schema,
  its reconnects and its backoff. These are the caller's.
- Reading the cloud's refusal of an upgrade. The caller reads the answer
  of the socket it opens.
- A `Call` of the upgrade. weir tries no call for it, so no
  `CallError::Failed` names it.

## Decisions

### 1. `socket_upgrade` gives the address and the header

```rust
pub fn socket_upgrade(
    words: &Words,
    path: &Path,
    store: &dyn KeyStore,
    now: OffsetDateTime,
) -> Result<SocketUpgrade, CallError>
```

It reads the attachment at `path` as `sync_token` reads it, refusing with
`CallError::NotAttached` where no `host.toml` is. It reads the key kept
for the file through `key_of`, refusing with `CallError::Key` where none
is kept or the key is another host's. It forms the statement at
`now.unix_timestamp()` under a fresh nonce, and gives a `SocketUpgrade`.

`SocketUpgrade` has `address()`, the socket's address as text, and
`authorization()`, the header's value. Each is text, so the caller
gives them to its own WebSocket client, and weir's public types take no
client's types. The arguments are those of `sync_token` and
`forge_token` with no halt, since weir sends nothing.

Alternatives: a function that takes the key and the origin, which leaves
each caller to read `host.toml` and the key itself, where the claim gives
`weir-attach` the path and the key store. A function that gives the
statement alone, which leaves each caller to form the address. A function
that opens the socket, which gives `weir-attach` a client and a
connection that outlive the call.

### 2. The connect's context is formed beside the asks'

`statement.rs` forms the connect's statement with the code that forms an
ask's: `header` takes the context's name and the fields after the nonce,
one field for an ask and none for the connect. The connect's name,
`connect`, is a constant of the module, since `Call` names only the calls
that weir tries. The header's form, `<scheme> <key>.<time>.<nonce>.<signature>`
in base64url with no padding, is one for every statement.

Alternatives: a second header function for the connect, which gives the
header's form two writers. A `Call::Connect`, which adds a variant to a
public enum for a call that weir never tries, and which no error names.

### 3. weir sends nothing and keeps nothing

The function makes no connection, starts no thread, and keeps no key,
nonce or header past its return. The caller opens the socket with the
address and the header, as a store's sync opens its own. A header is good
for one upgrade: the cloud takes each nonce once. A caller that opens the
socket again asks for a new upgrade.

### 4. The header is a credential

`SocketUpgrade`'s debug form shows its address alone, through
`finish_non_exhaustive`, as `SyncToken`'s shows its store and its end. No
error of the function holds the key, the statement or the signature: its
refusals are those that `sync_token` gives before it signs, whose words
name the path and the host's id. The key's private half is read into a
`HostKey`, which is wiped when it drops.

### 5. `Origin` gives each socket's address

`Origin::socket_address(route)` gives the address of a socket at `route`
of the cloud's origin: `wss` for an `https` origin and `ws` for an `http`
one, then the origin's host and port, then the route. An `Origin` holds
only `https` or `http`, so the address always forms. `socket_upgrade`
gives `socket_address("/host/v1/connect")`, and `weir-resident`'s
`url_of` takes `socket_address("/sync")`. One crate forms each socket's
address, so a store's sync and the host's socket cannot form them
differently. `url_of` keeps its signature and its refusal of an origin it
cannot read, and the store-sync spec does not change.

This decision is weir's own, and cheap to change: it is proposed to Boom
as `weir-attach-forms-the-address-of-each-socket-at-the-clouds-origin`.

Alternatives: the address as `https://<host>/host/v1/connect`, which a
WebSocket client refuses, and which leaves each caller to change its
scheme. A second mapping in `weir-attach` beside `url_of`, which gives one
rule two owners.

### 6. The proof at the cloud's local stage

`tests/cloud.rs` holds a test ignored unless named, which `attach:cloud`
runs with the others. It attaches a host by a code that the stage's
member took, as the existing tests do, writes `host.toml`, asks for the
upgrade at the time of the run, and opens the socket with `tungstenite`'s
client over a TCP stream whose connect and reads stop at `TRY_FOR`. The
socket opens with no subprotocol. A second open with the first header is
answered 401 with the refusal `statement`, which shows that the cloud
checked the statement and took its nonce. The test closes the socket.

`tungstenite` is a dev-dependency of `weir-attach` alone, at the version
that `Cargo.lock` holds through `tokio-tungstenite`, with no TLS, since
the local stage serves `ws`.

Alternative: an upgrade written by hand over a TCP stream, which tests a
handshake of the test's own instead of a client's.

## Risks / Trade-offs

- [The cloud changes the connect's context] → The unit test pins the
  context the cloud's spec gives today, and the ignored test at the local
  stage fails on a checkout whose context differs.
- [A caller reuses a header] → The cloud refuses the nonce taken before.
  The function's doc says that a header is good for one upgrade.
- [A caller's clock is off by more than 300 seconds] → The cloud refuses
  the statement, as it refuses an ask's. The time is the caller's, as for
  every statement.
