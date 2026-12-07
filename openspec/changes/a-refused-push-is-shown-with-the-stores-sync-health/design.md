# Design

## Context

See proposal.md for why. A store's sync health is read from LiveStore's
leader and from `weir-resident`'s watch on LiveStore's backend
(`a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend@7d15cead2bbe`).
The watch, `Watched` in `src/sync.rs`, wraps the backend that the
retries of `tried_again` give. Its `push` sees each batch that the
leader pushes and each failure, and keeps each failure but a server's
answer that it is ahead as the last error.

The cloud's object checks each pushed batch in its push hook, and
refuses the whole batch at the first event that fails. Its refusal's
words begin with the event's name, as the store's schema names it, and
say why, with no value of an argument: `v1.NoteWritten needs
notes.write, which the caller does not hold`. A file that R2 does not
hold, a size over the cap, a version that the cloud does not speak, a
schema that the arguments fail, a maker that is not the caller, and a
check of the tables each give such words. The object fails a push it
cannot check now, such as a head of R2 that did not answer, with words
that name no event, and records no refusal.

LiveStore's sync server sends the hook's failure to the client as its
`UnknownError`, whose `cause` is the error in Effect's form of a defect,
`{ "name": ..., "message": <the cloud's words> }`.
`livestore-sync-cf`'s Rust client reads that answer as
`SyncError::Unknown(<the answer's JSON>)`, and its
`map_rpc_client_error` gives the push's failure as
`PushError::Unknown(UnknownError { cause, note: None })`. The `cause` is
the debug form of that `SyncError`, in which each text of the answer
stands as `String("<text>")`, with Rust's escapes. LiveStore's leader
answers that failure with a retry on its backoff, from 1 second up to
30 seconds, and keeps the batch and each event after it. So the copy
already keeps the refused events and sends them again, as
`a-refused-push-waits-on-its-copy-and-is-shown@9d364b2a05c5` decides.

## Goals / Non-Goals

**Goals:**

- The health names the refused event and the cloud's reason until a
  push goes through, read in memory at the ask, as the other parts are.
- LiveStore's code stays at weir's pin, and its leader keeps and sends
  the refused events again as it does now.
- Each scenario is a unit test of `weir-resident` over LiveStore's mock
  backend, with the cloud's answer made through `livestore-sync-cf`'s
  own mapping of a server's error.

**Non-Goals:**

- The check of each event before its commit, which
  `weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store`
  covers in a change of its own.
- A tool's status that shows the refusal, and the page's sync banner.
- The number of the refused event in the store's log. The cloud's words
  name the event by its name alone.

## Decisions

### 1. The health holds the push refusal as a fifth part

`CloudSync` gains `push_refusal: Option<PushRefusal>`:

```rust
pub struct PushRefusal {
    /// The name of the event that the cloud refused, as the store's
    /// schema names it.
    pub event: String,
    /// The cloud's words, which name the event and say why.
    pub reason: String,
    /// When the cloud first refused the event for this reason, on the
    /// store's clock.
    pub since: OffsetDateTime,
}
```

`PushRefusal` derives `Debug`, `Clone`, `PartialEq` and `Eq`, as the
other parts do, and lives in `src/health.rs`. The memory keeps it beside
the last error and the token refusal, under the same lock:

- `refused(event, reason)` keeps a refusal. Where the memory holds a
  refusal with the same event and reason, it keeps that one with its
  `since`. Otherwise the new one takes its place, at the clock's time
  now.
- `pushed()` drops the refusal.
- Once the store's halt is set, neither keeps nor drops anything, so a
  shut store's health stays as it was at its shut.

`NoBackend` has no parts, so it has no push refusal.

Options considered: the time of the latest refusal (not taken: a retry
each 30 seconds would make the time say nothing of how long the events
have waited); a list of each refusal (not taken: one refused event holds
each event behind it, so only the first one stops the sync).

### 2. A push's failure is a refusal where the cloud's words name an event of the push

One crate-private function of `src/sync.rs` reads a push's failure,
given the names of the batch's events:

1. Only `PushError::Unknown` with no note is read. A failure that
   reached no object is `IsOffline`, and a push that weir's retries
   failed on a panic carries a note.
2. Each text that the failure's words hold as `String("…")` is read
   back from Rust's escapes.
3. The first text that begins with the name of an event of the batch,
   and a space after it, is the cloud's words. The event is that name,
   and the reason is the whole text.
4. Where no text does, the failure is no refusal.

The watch's `push` takes the names of the batch's events before it
passes the batch on. On a failure that is a refusal, it keeps the
failure as the last error, as now, and keeps the refusal too. On a push
of one event or more that goes through, it drops the refusal.

Options considered:

1. The cloud's words, read from the failure's words by the names of the
   batch's events (chosen). It reads only what weir pushed and the text
   that the cloud sent, and it names no class of the cloud's code.
2. A change to the LiveStore fork, so that the Rust client keeps a
   server's `UnknownError` cause as its words, as the TypeScript client
   decodes it. Not taken: the decision keeps LiveStore's clients as
   they are, and the fork is the person's to sign upstream. Where the
   fork gives the cause as its words, this one function changes alone.
3. The name of the cloud's error in the answer's `cause`. Not taken: it
   ties weir to a name in the cloud's code that no schema of weir's
   carries.
4. LiveStore's whole words with the batch's first event. Not taken: the
   cloud can refuse any event of the batch, and LiveStore's debug form
   is no sentence for a person.

### 3. A refusal lasts until a push goes through

Only a push that goes through drops the refusal. A connection that
falls, a pull, a token refusal, an answer that the server is ahead, and
a push failure that is no refusal leave it. A failure that is no
refusal is the last error, and the health still names the refusal that
holds the events. A push of no event says nothing of the refused one,
so it drops nothing.

### 4. The tests make the cloud's answer as LiveStore's client reads it

The tests of `src/tests/health.rs` fail the mock's pushes with a
`PushFailure` that gives
`livestore_sync_cf::map_rpc_client_error(SyncError::Unknown(json!({"cause": {"name": "PushRefused", "message": <words>}})))`,
the failure that `livestore-sync-cf` gives for the cloud's answer. A
new pin of LiveStore that renders the answer another way fails these
tests, not the person's status. One table of cases tests the reading of
a push's failure, one case for each wording of the cloud's refusal and
for each failure that is no refusal
(`wrong-input-is-one-table-of-cases-for-each-input`). Each test takes
the name of its scenario.

## Risks / Trade-offs

- [The reading depends on how `livestore-sync-cf` renders a server's
  error at weir's pin] → The tests make the answer through the
  client's own mapping, so a pin that changes it fails them. A failure
  that weir cannot read stays the last error, so a change hides a
  refusal and never shows a wrong one.
- [Two events of one name in a batch] → The cloud names the event by
  its name alone, so the refusal names the name, not the event's
  number. The count of waiting events shows how many wait behind it.
- [A secret or an argument in the reason] → The cloud's words hold no
  argument's value, and weir takes the event's name from the batch and
  nothing of its arguments. The test of a refused note with a text of
  its own looks for that text in each part and in the debug form. A
  push carries no token, statement or key
  (`no-record-of-weirs-holds-a-secret@7e353b9f1b8d`).
- [A tool's own test that builds a `CloudSync` breaks] → The field is
  new, and the compiler names each literal to change. The proposal
  marks it as breaking.

## Claims this design relies on

- `a-refused-push-waits-on-its-copy-and-is-shown@9d364b2a05c5`: the copy
  keeps the refused events, sends them again with backoff, and shows
  the refusal and its reason with the store's sync state, naming the
  event and never an argument.
- `a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend@7d15cead2bbe`:
  the health's parts and the watch. The version proposed to Boom with
  this change holds decisions 1 to 3 as its fifth part, the push
  refusal.
- `weir-resident-builds-on-livestore-tokio-and-tokio-tungstenite@59448fae95a1`
  and `each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision@ac0289e9480d`:
  the client and its pin stay.
- `a-tool-opens-its-store-for-a-drive-through-weir-resident@fc50793fcba9`
  and `the-residents-skeleton-is-the-one-weir-crate-that-keeps-state@378624c881e2`:
  the refusal lives in the store's memory, in the one crate that keeps
  state.
- `agents-read-work-through-the-tools@9eae7b9d5b05`: a tool reads the
  refusal from its resident.
- `no-record-of-weirs-holds-a-secret@7e353b9f1b8d`: no secret in the
  health.
- `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`,
  `weir-residents-kit-makes-a-unit-test-the-easy-test@370ebe06a494` and
  `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`: each
  scenario is a unit test, and the reading of a failure is one table.
- `names-use-the-domains-terms@343c9fac7fc5`: the part is a refusal of
  a push, in the words of the decision.
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`,
  `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`
  and `weirs-test-code-names-no-tool-either@eefaa714b65f`: the docs and
  the tests name the cloud and no tool.
