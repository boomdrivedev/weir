# Design

## Context

See proposal.md for why. What the approach rests on:

- `weir_resident::store::OpenStore` leads a store through one LiveStore
  leader and one session in the same process. A tool's `commit` checks
  each event (`weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store@af7d6c0dd600`),
  commits on the session, and waits until the leader holds the events.
  When the leader took other events meanwhile, LiveStore numbers the
  session's again. So a check made at the session proves nothing about
  what the leader's log holds before the event.
- The leader's own `push` takes a batch only where it is numbered right
  after the leader's head, and otherwise refuses it whole. It writes at
  most `Params::local_push_batch_size` events in one transaction, 10 by
  default.
- A materializer that fails in the leader stops the leader, and with it
  the store.
- The leader's log and its backend head lie in one database, changed in
  one transaction, before the leader publishes its new sync state.
- An event of this host that waits to go gets a new number where the
  object holds another event at its number. Only an event past the
  backend head can change its number.
- `Tasks` holds a resident's tasks, its stop and its calls on the blocking
  pool (`a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate@c8571790c0d3`,
  `a-residents-core-stays-synchronous-behind-a-tokio-edge@914dd32ed8dd`).

Other claims that bind the change:
`residents-speak-json-lines-over-a-unix-socket@e206fd1f4f9f`,
`one-weir-crate-holds-the-residents-skeleton-and-its-child-ownership@2fc68fc854a9`,
`the-residents-skeleton-is-the-one-weir-crate-that-keeps-state@378624c881e2`,
`no-wait-on-another-tool-holds-a-resident-past-its-bounds@0e646af9467f`,
`a-reader-keeps-its-own-position@7cb11001277a`,
`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`,
`no-record-of-weirs-holds-a-secret@7e353b9f1b8d` and
`weirs-code-names-no-tool-of-the-family-and-no-source@3e9d1926a474`.

## Goals / Non-Goals

**Goals:**

- One form of the three asks, and one code that answers them, on a socket
  that weir makes, on one that a service manager hands over, or on a
  tool's own.
- A commit at a last event that holds against the cloud too, not only
  against other callers.
- A caller can follow a store with no gap and no event counted twice.

**Non-Goals:**

- A client. The asks and the answers are public types that serialize both
  ways, so a tool's command writes and reads them. How a command finds its
  resident, starts one or waits for one stays the tool's.
- Moving a tool with a socket of its own to weir's. Its hello and its other
  asks keep their form until that tool changes them.
- Running an adapter on news. weir reads the name, and the keeper of the
  schedule acts on it.
- The local console's pull and push. It builds on these asks.

## Decisions

### D1. The module `serve`, in weir-resident

`crates/weir-resident/src/serve/` holds:

- `wire.rs`: the types of the asks and the answers, and the reading of an
  ask;
- `connection.rs`: `Connection`, JSON lines with their bounds, whose public
  constructor takes a `UnixStream` and checks its user (D7);
- `socket.rs`: the making of a socket (D8);
- `follow.rs`: the read of a store's log for `after` and `subscribe` (D5);
- `mod.rs`: `Serving`, which holds the served stores by id, and the loop of
  a connection.

`Serving::new(about, &Tasks)` takes the tool's version, revision, build and
protocol. `Serving::store(&Arc<OpenStore>)` serves a store. It keeps a
`Weak`, so serving a store never keeps it open, and an id served again
takes the place of the one before. `Serving::listen(path)` and
`Serving::on(listener)` start the loop of accepts as a task of `Tasks`, and
each connection is a task too. `Serving::answer(&mut Connection, &Value)`
answers one ask that has an `op`, for a tool that owns its socket.

An accept that fails, as where the process has no file descriptor left,
waits 100 ms and goes on.

Alternative: a crate of its own. The skeleton's claim puts the socket in
weir-resident, and the commit needs the store's private parts.

### D2. The lines

An ask is one object. `op` marks weir's three, so they stand beside a
tool's own asks on one socket:

```json
{"op": "after", "store": "notes_local", "after": 3}
{"op": "subscribe", "store": "notes_local", "after": 3}
{"op": "commit", "store": "notes_local", "event": {"name": "v1.NoteWritten", "args": {}}, "last": 3}
{"op": "commit", "store": "notes_local", "events": [{"name": "v1.NoteWritten", "args": {}}]}
```

Each line of an answer is an object with one key:

```json
{"hello": {"version": "1.3.0", "revision": "…", "build": "…", "protocol": 4, "stores": 1, "pid": 812}}
{"event": {"number": 4, "parent": 3, "name": "v1.NoteWritten", "args": {}, "client": "…", "session": "resident"}}
{"at": {"last": 4, "settled": 3}}
{"renumbered": 3}
{"committed": [4, 5]}
{"refused": {"code": "moved", "why": "…", "last": 4}}
```

`refused` also holds `store`, `at` and `event` where the specs name them.
`stores` is the version of these lines. A change of them takes the next
number.

An ask is read field by field from the JSON object, not through serde's
derived reader. serde's errors quote the value that did not read, and a
refusal holds none. A field that the ask does not name is refused, since a
misspelled `last` would otherwise write unguarded.

### D3. A commit is numbered for the leader's head and pushed there

`OpenStore::commit_at(events, last)` in `store.rs`, crate-private, answers
the numbers. Within one deadline of 30 seconds (`HELD_WITHIN`) it:

1. refuses a refused restore, checks each event as `commit` does, and
   builds no event before all pass;
2. takes the store's turn (D4);
3. refuses a stopped leader, and reads the leader's head. Where `last` is
   given and is not the head's number, it refuses with `moved`;
4. numbers the events after the head, in the head's generation, and tries
   them on the leader's tables (below);
5. pushes the batch to the leader and waits for its answer;
6. waits for the session to follow, and lets the turn go.

The push in step 5 is the guard: the leader takes the batch only at the
head that step 3 read. Where the leader is ahead, a commit with `last` is
refused with `moved` and the new last number, and one without goes back to
step 3. The leader's refusal and its write are one step of its own task, so
nothing comes between.

The leader is built with `local_push_batch_size` at `usize::MAX`. A commit
is then never cut into two transactions. The size of a push to the cloud
stays as it is.

**The try.** On the blocking pool, under the leader's database lock, the
events are applied in a savepoint of the tables' database with
`livestore_sqlite::db::materialize_event` and no write to the log, and the
savepoint is rolled back. A failure is `untaken`. A push that the leader
then takes starts from the same head, so from the same tables, and applies
as it did in the try. Where the head in the tables is not the head of step
3, the commit goes back to step 3.

**The deadline.** A commit whose deadline passes before step 5 is `busy`:
the push is made by the async side alone, after the try has returned, so a
try that ends late pushes nothing. In step 5 it is `unheld`. In step 6 the
events are written, so the numbers are answered all the same.

Alternatives:

- *Commit on the session and compare there*, as a tool's `commit` does. The
  session can be behind the leader, and LiveStore then numbers the event
  after the one that the caller has not seen.
- *Push with no try.* One caller's bad event would stop the store for
  every caller.

### D4. One turn for each store

`OpenStore` holds one tokio mutex, the turn. `commit` and `commit_at` take
it after their checks and hold it until the leader holds the events and the
session has followed. Without it, a tool's session commit made right after
a caller's would be numbered on the old head. A `commit` that waits 30
seconds for its turn fails with the new `CommitError::Busy`.

`end`, the task that shuts a store, takes the turn too, for at most 5
seconds, before it takes the store's parts. So a commit that is being
written ends and is answered. A commit that gets its turn once the shut has
begun is refused as on a shut store.

### D5. `after` and `subscribe` read the log, and wait on the leader's state

Both run one follower. It holds its place in the log, the settled number
that it gave last, and, for each event up to its place that still waits to
go, the event's leaf (`weir_tree`). One look, on the blocking pool and under
one hold of the leader's database lock:

1. reads the backend head, which is the settled number. For a store with no
   backend it is the last number;
2. where the backend head moved since the last look, reads the events at
   the waiting numbers and compares their leaves. The first that differs
   was numbered again: the follower's place becomes the number before it,
   and the answer says `renumbered` with that number;
3. reads the next page of 100 events after its place.

The first number where the cloud's log and this host's differ always holds
an event that LiveStore finds unequal, so its leaf differs. An event that
the object confirmed keeps its leaf. At its start the follower reads the
leaves of the events that wait up to the caller's number, so a caller
learns of a new number for an event that it read earlier too, as long as
the event still waited when it asked.

The page is sent before the next look. `after` ends with the first look
that finds no event left. `subscribe` then waits on the leader's watch of
its sync state, which LiveStore changes after each write. A watch keeps one
value, so a slow subscriber costs no memory and reads the log later. No
wait holds a clone of the leader, so a shut is not held up.

Alternatives:

- *LiveStore's `pull_queue`.* It holds each event for each reader with no
  bound, and starts at the opening of the store.
- *LiveStore's `stream_events`.* It gives an event only once the cloud
  confirms it, so a store with no backend would give none.
- *Compare the rebase generation.* LiveStore gives two rebases in a row the
  same generation, so it can miss the second.

### D6. What a caller keeps as its position

A caller that must lose no event and count none twice keeps the settled
number and asks from there. The number of an event past it can change while
the caller is away, and then no answer can tell it. The docs of `wire.rs`
say so. `past_end` refuses a number that the store has not reached.

### D7. The user of the other end

`Connection` reads the peer's user with tokio's `peer_cred` and compares it
with the effective user of the process, before the first read. Any other
answer closes the stream with nothing written. The own user is a field of
`Serving`, so that a test gives another. The file's mode 0600 is the first
fence and this the second, since a handed-over socket has the mode that its
service manager gave it. The folder of the socket stays the tool's.

### D8. The making of a socket

Under an exclusive `flock` on `<path>.lock`, `listen`:

1. refuses a path that holds anything but a socket;
2. connects to a socket that is there. Where a process answers, it refuses.
   Only a refused connection counts as none: any other failure refuses too;
3. removes the dead socket, binds a `tokio::net::UnixSocket`, sets the mode
   0600, and only then listens. A bound socket that does not listen refuses
   each connection, so no caller comes in under a wider mode.

The lock ends with the call. A resident leaves its socket when it ends, as
removing it could remove a successor's.

### D9. The bounds

| what | bound |
|---|---|
| a line in | 16 MiB, then `unread` and the end of the connection |
| the hello | 60 seconds |
| the caller's take of one line | 60 seconds |
| a commit | 30 seconds |
| a commit under way at a shut | 5 seconds |

A connection may wait between two asks without a limit, as a console does.
While a subscription runs, the connection also reads, so that it sees the
caller's end. It keeps one line that comes meanwhile as the next ask. The
stop token is looked at between asks, before each look of a follower, and
in each wait, and never inside a commit.

`Connection` is generic inside the crate over the stream, so a test of a
bound runs over `tokio::io::duplex` on a paused clock. A real socket on a
paused clock would let the clock run while its bytes are on their way.

### D10. A tool's other asks

`Serving` takes an optional `Asks`: a trait with one method, given the ask,
the `Caller` (its hello, its process id where the system gives it, and the
stop token) and a writer of lines with the bounds of D9. A tool answers
with one line or with many. A panic in it ends that connection alone.

### D11. The words of a refusal

`code` is for the program and `why` for the person. `why` is made from the
code, the store's id, an event's place and name, and `Unfit`'s text, which
holds no value. `untaken`, `stopped` and `unreadable` do not carry
LiveStore's or a materializer's text, which can hold one. The tool finds
the cause of a stop in the store's health.

### D12. The news of an adapter

`Declaration::news` is `Option<StoreName>`. `StoreName` and its check move
from `weir-resident` to `weir-drive-id`, which already owns the other half
of a store's id. `weir-resident` keeps `StoreName` at its path by a
re-export, and turns the refusal into its `OpenError::Name` as it does for
a drive's id. The refusal of a declaration names the field and the form.

Alternative: `weir-resident` calls a check in `weir-capture`. Every
resident would then build the capture contract for one rule.

## Risks / Trade-offs

- [A commit with `last` holds at this host's write. Another host can write
  the same number in the cloud first, and the event then gets a later
  number] → Only the cloud could refuse that. The answer's settled number
  and `renumbered` show it.
- [LiveStore pushes to the cloud at most 50 events at a time, so another
  host's event can come between two parts of a longer commit once it is
  numbered again] → On this host the commit is one write. The docs of
  `commit` say what the cloud adds.
- [The try applies each event twice] → One savepoint for each commit of a
  caller, and no write to disk.
- [A caller that sends many large commits holds the turn] → Only programs
  of the same user can, and each commit has its deadline.
- [The mode and the owner of a socket do not hold back root] → Nothing on
  the host does.

## Migration Plan

Nothing stored changes, and no store's tables are built again. A tool that
takes the new pin and serves nothing behaves as before, except that its own
commits take turns. A tool that builds a `Declaration` by its fields adds
`news`.
