# Design

## Context

See proposal.md for why. The change builds the person's decision
`weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy@b57e81d39f71`,
which supersedes
`weir-attach-builds-on-ed25519-dalek-ureq-and-macos-security@36fea090777c`.

Today `weir-attach`'s three calls are blocking functions. Each builds a
`ureq` agent whose whole timeout is `TRY_FOR`, reads the halt once
before its one try, and fails a try in flight only at the limit
(`an-in-process-call-to-a-remote-reads-its-halt-before-its-try@328c7f7f8e7b`).
`CallError::is_tried_again` tells a caller whether to try again on its
own backoff. `weir-resident`'s sync calls its `Tokens` on tokio's
blocking pool before each connection, and remembers a refusal until the
store opens again (`a-host-has-no-runner@d655f73900fe`).

Each try of the sync token and forge token calls carries a statement
whose nonce the cloud takes once
(`a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach@47e68fef4e8d`).
A try whose answer was lost may have had its nonce taken, so a second
try with the same request comes back refused `statement`.

The claims this design rests on:

- `no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit@a058456263de`
- `an-in-process-call-to-a-remote-reads-its-halt-before-its-try@328c7f7f8e7b`
- `weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote@9ed3e27c7f2f`
- `no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1`
- `an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff@947e1b7e17c7`
- `every-call-to-a-remote-runs-under-one-retry-policy@eed044751088`,
  sluice's
- `a-sync-token-is-renewed-five-minutes-before-its-end@194b6af68fe9`
- `no-record-of-weirs-holds-a-secret@7e353b9f1b8d`
- `weir-resident-builds-on-livestore-tokio-and-tokio-tungstenite@59448fae95a1`
- `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`
  and `weirs-test-code-names-no-tool-either@eefaa714b65f`
- `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`,
  `a-rule-over-every-input-is-one-property-test@e907c4f925b9` and
  `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`

## Goals / Non-Goals

**Goals:**

- One retry policy, in `weir-attach`, for the sync token and forge
  token calls, so that no caller keeps a backoff of its own for them.
- A caller's halt ends a call at once, at any point: before a try,
  during a try and during a wait.
- Each call is `async` on its caller's runtime, so `weir-resident` asks
  for its token on the store's runtime.

**Non-Goals:**

- flume's attach and flume host. They call the async calls in flume's
  own change, when flume takes weir's next revision.
- The host's socket. `weir-attach` still builds its upgrade and opens
  nothing.
- LiveStore's reconnect backoff. It still spaces the store's
  connections. weir's policy works inside one connection's ask.
- A `Retry-After` given as an HTTP date.

## Decisions

### `reqwest` on the caller's runtime, one client for each call

Each call is an `async fn` on the caller's tokio runtime. `weir-attach`
starts no runtime and no thread. Each call builds one
`reqwest::Client`, which ends with the call:

- No redirect: `redirect::Policy::none()`. A 3xx answer is read as any
  other status.
- No proxy: `no_proxy()`, and the crate takes `reqwest` with no default
  features, so no system proxy is read either. The crate reads no
  environment.
- No idle connection: `pool_max_idle_per_host(0)`. hyper drives each
  connection in a task on the caller's runtime. With no idle
  connection, that task ends with the call's last answer, so no
  connection outlives the call (`no-crate-keeps-state-or-outlives-its-call`).
- Each try's request has `timeout(limit)`, `TRY_FOR` in use. The answer
  is read chunk by chunk, and a body past 64 KiB fails the try as
  `Unreadable`.
- TLS: rustls on ring, given to reqwest as a whole `ClientConfig`
  (`tls_backend_preconfigured`), with webpki's roots. These are the
  provider and the roots of the store's socket
  (`weir-resident-builds-on-livestore-tokio-and-tokio-tungstenite`),
  so a tool trusts one set of roots for all its calls to the cloud. The
  config is built for the call, and `weir-attach` installs no
  process-wide provider.

`reqwest` is taken at 0.13 with `rustls-no-provider` alone, the version
`livestore-sync-cf` already takes, so a build holds one copy.

Alternatives: `reqwest`'s default features, which bring aws-lc-rs, the
system's proxy and the platform's verifier, so a tool would trust two
sets of roots. `hyper` alone, which needs code of weir's own for what
`reqwest` gives. `ureq` on tokio's blocking pool, which the person's
decision replaces.

The name's lookup runs through reqwest's resolver, `getaddrinfo` on
the runtime's blocking pool. The try's limit and the halt abandon a
lookup that hangs. The pool's thread ends when the system answers, as
`ureq`'s thread of its own did
(`an-in-process-call-to-a-remote-reads-its-halt-before-its-try`). No
code of `weir-attach` runs a blocking task.

### The policy is `backon`'s, the family's retry crate

sluice runs every call to a remote under `backon`'s exponential backoff
with jitter, from one second to thirty
(`every-call-to-a-remote-runs-under-one-retry-policy@eed044751088`).
flume host waits between its socket's opens on the same builder. weir
takes the same crate and the same bounds, so the family has one retry
design and one crate for it.

The policy is `backon`'s `ExponentialBuilder` with `with_jitter`,
`with_min_delay(1 s)`, `with_max_delay(30 s)`, `with_max_times(4)` and
`with_total_delay(Some(30 s))`, slept on tokio. A call so makes at most
five tries. The wait after the n-th try is drawn from 2^(n-1) seconds
up to twice that, and the waits a call draws add up to thirty seconds
at most. With five tries of `TRY_FOR` and four waits of thirty seconds
at most, a `Retry-After` among them, a call ends within four and a half
minutes. The policy reads no clock. The numbers are one value in
`weir-attach`, a `Policy`, and a test passes a shorter one as it passes
a shorter limit today.

`backon` runs the loop. Its closure makes one try, so each try signs a
statement of its own:

1. Read the halt. A set halt fails the try `Halted`.
2. Sign a fresh statement, at the caller's time with the time the call
   has run added, measured on tokio's clock, so a test that gives a
   fixed time gets fixed statements.
3. Make the try.

`when` lets only the failures that are tried again through. `adjust`
takes the larger of the drawn wait and the answer's `Retry-After`.
`notify` counts the tries. The whole retry future runs against
`Halt::wait`, so a halt ends a try or a wait at once.

This departs from the person's decision on one word.
`weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy@b57e81d39f71`
names full jitter, a wait drawn from zero up to the delay. `backon`
draws from the delay up to twice it. The family's rule asks one design
for one behaviour across its tools, and sluice and flume already jitter
so. The decision `weirs-retry-policy-is-the-familys-backon@07c99c918ce4`
records the departure, with Before and Now, beside the person's
decision.

Alternatives:

- `retry-policies`, whose `Jitter::Full` matches the decision's word.
  It gives the schedule alone, so the loop would be weir's own. It
  reads the wall clock for its total. The family would hold two retry
  crates.
- `reqwest-retry` with `reqwest-middleware`: it sends the same request
  again with its statement, which the cloud refuses once it took the
  nonce. It also tries again after every 5xx and after 408.
- A backoff of weir's own: the person's decision rules it out.

### What is tried again

- Tried again: `Unreached`, a try that reached no Worker or whose
  connection broke; `Stopped`, a try at its limit; and `Busy`, a new
  `Failure`, for an answer of 429, 502, 503 or 504, whatever its body.
  An edge in front of the Worker answers these with a body that is no
  refusal.
- Not tried again: `Refused`, `Unreadable`, and each error that sends
  nothing (`Given`, `NotAttached`, `Attachment`, `Key`). `Halted` ends
  the call.
- `Busy` holds its status and, where the cloud asked for a wait past
  the policy's bound, that wait. Its words name the call, the origin,
  the status and that the Worker cannot answer now.
- `CallError::Failed` gains `tries`. Where a call made more than one
  try, its words are the last try's words and then `; the call made <n>
  tries`. A call of one try keeps its words as they are.
- `is_tried_again` keeps its meaning for the caller: whether a later
  call may succeed. It answers true for `Halted`, `Stopped`,
  `Unreached` and `Busy`. Its doc says that weir has tried the call
  again under its policy already.

### `Retry-After` in whole seconds, within thirty

An answer that the policy tries again may carry `Retry-After` in whole
seconds. The next wait is the larger of the policy's draw and that. A
wait past thirty seconds, the policy's longest base, makes the try a
`Busy` that holds the wait, which `when` does not let through, so the
call ends at once: waiting longer than the policy allows would break
its bound, and a shorter wait would be refused again. A value in
another form, an HTTP date among them, is read as absent: reading a
date compares the cloud's clock with the host's, and the cloud's Worker
and its edge send seconds. The forms are one input, read by one
function, which one test proves by a table of cases
(`wrong-input-is-one-table-of-cases-for-each-input`).

Alternative: the crate `httpdate` for the date form. It adds a crate
and a clock comparison for a form that the cloud does not send.

### The attach makes one try

The attach goes through the same try, with the halt and the limit, and
no policy. Its code works once, and the person runs the attach again.

### `Halt::wait`, on tokio's `Notify`

The decision `a-halt-can-be-awaited-on-tokios-notify@57a9682f04f6`
holds this choice. `weir-bounded`'s `Halt` keeps its flag, and holds a `tokio::sync::Notify`
beside it in its `Arc`. `halt` sets the flag and wakes every waiter.
`wait` registers its waiter before it reads the flag, so a set between
the two is never missed. It returns at once where the flag is set.
`weir-bounded` takes tokio with `sync` alone, which builds no runtime
and starts no thread, so the crate's rules on threads and statics hold.
The crate names tokio at its own version with that one feature rather
than the workspace's, so a tool that takes `weir-bounded` alone builds
none of tokio's runtime. The process group's wait reads `halted` as it
does now.

Alternatives: `Halt` around tokio-util's `CancellationToken`, which
brings tokio-util into `weir-bounded` for one wake. `weir-attach`
reading the flag on an interval, a timer that wakes the runtime for
nothing and ends the call late. Calls that take a `CancellationToken`,
which would give the family two halts
(`weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote`).

### Each call's future is `Send`

A caller spawns a call, and LiveStore's header provider needs a `Send`
future. `KeyStore` takes `Send` and `Sync` as supertraits, so the calls
hold `&dyn KeyStore` across their awaits. `Keychain` is both already.
A test's store holds its keys behind a `Mutex`.

`host.toml` and the key are read once, before the first try, on the
caller's runtime: one small file, and on macOS one run of
`/usr/bin/security`.

### `Tokens` gives a future

`weir-resident`'s `Tokens::token` returns
`Pin<Box<dyn Future<Output = Result<SyncToken, CallError>> + Send + 'a>>`,
so that `Arc<dyn Tokens>` stays a trait object. `AttachedTokens` awaits
`sync_token`. `headers` awaits the ask inside the header provider's
future, with no `spawn_blocking`, and passes the store's halt, which
the store's shut sets. The refusal that the provider remembers is
unchanged: a failure that `is_tried_again` answers false for stops the
asks until the store opens again, and a `Busy` one leaves LiveStore's
backoff to ask again.

Alternatives: the crate `async-trait`, a macro crate for one trait. An
`async fn` in the trait, which is not object-safe.

### Tests

The stand-in Worker stays a server on 127.0.0.1 on a thread of the
test's own. Each test of a call is a `#[tokio::test]` that passes a
short limit and a short policy. Real time is used: a paused clock
moves on while the runtime waits for the server's thread, and would end
a try at its limit before the answer came. The policy's waits are one
property test over the draws of the policy's backoff
(`a-rule-over-every-input-is-one-property-test`). The forms of
`Retry-After` are one table of cases. The source check that no runtime
or thread starts reads `crates/weir-attach/src`, as `weir-bounded`'s
check reads its own. `tests/cloud.rs` of both crates become async, and
stay run by hand against the cloud's local stage.

## Risks / Trade-offs

- [The keychain read runs `/usr/bin/security` on the caller's runtime
  thread, tens of milliseconds, once for each call] → It runs once,
  before the first try. The sync asks at most once for each
  connection, every ten minutes or so.
- [A call now runs up to four and a half minutes where it ran up to
  thirty seconds] → The halt ends it at once. A refusal still ends it
  at once, and a connection refused at once spends its thirty seconds
  of waits at most.
- [weir's policy and LiveStore's reconnect backoff nest] → weir's ask
  ends within its bound, and LiveStore spaces the next connection. A
  store's commits stay on disk meanwhile.
- [The callers' build breaks: `attach`, `sync_token` and `forge_token`
  are async] → flume moves in its own change. No other tool takes
  `weir-attach` yet.
- [`backon`'s jitter draws from the delay up to twice it, not from
  zero] → Clients still spread their tries, as sluice's and flume's do.
  The departure waits on the person beside their decision.

## Migration Plan

No data moves. A tool that takes this revision of weir awaits the
three calls on its runtime, and gives a `Send` and `Sync` key store.
Rollback is the previous revision.
