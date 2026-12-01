# Design

## Context

See proposal.md, "Why". `livestore-sync-cf`'s backend opens a socket
when its pull or its push needs one, through `connect_with`, and the
leader tries a failed sync again on LiveStore's backoff. Before each
open, the backend asks weir's provider of the upgrade's headers, which
asks for the store's sync token on tokio's blocking pool. That ask is a
call of its own, which `weir-attach` holds to `TRY_FOR`.

`boom query --path weir:crates/weir-resident/src/sync.rs` names no
claim of the file's own. The change relies on these:

- `no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit`: the
  socket's open is a try of a call to the cloud, and it now stops at
  `TRY_FOR`, the limit that `weir-bounded` alone writes.
- `an-in-process-call-to-a-remote-reads-its-halt-before-its-try`: the
  socket runs no process. The provider of the headers reads the store's
  halt before each connection, as before, and the open ends at
  `TRY_FOR`.
- `each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`:
  weir's workspace names one source and revision of LiveStore's crates.
  This change moves the revision, and a new version of the claim names
  it.

## Goals / Non-Goals

**Goals:**

- No connection of a store's sync takes longer than `TRY_FOR` to open.
- A test proves it on a paused clock, and fails with no limit set.

**Non-Goals:**

- A limit on a socket once it is open. LiveStore's ping and pong bound
  it, every ten seconds.
- A limit on the token's ask. `weir-attach` holds it to `TRY_FOR`.

## Decisions

### LiveStore's client bounds the open, at weir's limit

`ClientOptions::connect_timeout` bounds the TCP connection, TLS and the
upgrade as one, inside `livestore-sync-cf`. weir gives it `TRY_FOR`, and
no setting, variable or flag. A connection not open at the limit fails
as a socket that cannot open, and the store stays open on the host, as
it does when the socket cannot open at all.

Other option: wrap LiveStore's backend in a limit of weir's own. weir
would then keep a backend of its own around LiveStore's, and a limit
that dropped the backend's future would drop its lock on the socket
too.

### The sync is no call with an end

A store holds its sync for as long as it is open. Each connection's
open is one try, which ends at the limit, and LiveStore tries the sync
again, at once where a pull or push waits on the socket, and on its
backoff otherwise. No try is tried again within itself. The failure's
words are LiveStore's, and reach no caller: the sync's errors leave the
store open (`OnSyncError::Ignore`).

### The test waits the limit on a paused clock

The test's runtime has one thread and a paused clock, which moves on to
the next timer when the runtime has nothing to do. The server never
answers, so the test waits on no real handshake. The time of each
connection's start is the time of its token's ask: the ask runs on
tokio's blocking pool, whose task holds the paused clock, so the
connection's limit begins at the ask's time. The server's own times can
fall one of the test's 10 ms steps late, so the test reads them within
a margin, and reads the limit's start from the ask.

## Risks / Trade-offs

- [The fork's three fixes are not upstream yet.] → weir takes one
  revision, and a move to upstream is a change of its own.
- [A cloud slower than `TRY_FOR` to answer an upgrade never syncs.] →
  The family's limit is the most a try may take. The sync tries again,
  and a commit never waits on the network.
