# Design

## Context

See proposal.md for why. What stands at the change's base, `ebd2824e`:

- `weir-resident` gives a synced store's leader LiveStore's Cloudflare
  backend, changed by `tried_again` so that a failed pull is tried again,
  and wrapped in the watch (`Watched`), which keeps each failure and the
  cloud's refusal of a push in the store's sync health.
- LiveStore's leader, at weir's pin `fc59cee` of the fork, answers a
  push's `ServerAheadError` by holding the push's events
  (`PushState::AwaitingPull`). Only a page of its pull that carries
  events takes them out of that state, through the rebase that replaces
  its push. It starts no pull of its own.
- The leader's pull task waits for `is_connected` after each page that
  comes, and its push task waits for it before each push. The Cloudflare
  backend opens its socket again only in a call: a pull, a push, a
  connect or a ping. The leader pings never, and connects once, at its
  boot.
- The cloud's object sends a pushed batch to each live pull that its
  socket lists, and lists a live pull after the pull's first read. A
  live pull that it lists late, or loses, gets no page of a push that
  came between. The push of a client with such a pull meets the answer
  that the object is ahead, and its leader then waits for a page that
  never comes. The person's local copy of LiveStore holds fixes of the
  object in progress (a push that lands before a live pull's final
  catch-up read); the client must not wait on them.
- The leader counts a pushed event as waiting until a page of its pull
  brings it back, whatever the object answered. A run that opens the
  store and pushes at once, such as a job's follow right after its
  publish, on one state folder, can push before the object lists its
  live pull. The object takes the push, and that pull never gets its
  page, so the event waits for ever with no error and no answer that the
  object is ahead.
- The health keeps no answer of the object's but a refusal. A server's
  answer that it is ahead is no failure, by
  `a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend`.

The design rests on these claims, as `boom query --path` gives them for
`crates/weir-resident/src/sync.rs` and `src/health.rs`:

- `a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend@7d15cead2bbe`:
  the health is read from LiveStore's leader and a watch of weir's own on
  its backend, and LiveStore's code stays at weir's pin. Its decision 6
  turns down a change to the fork: the fork is the person's to sign
  upstream.
- `a-stores-leader-records-its-cause-and-pulls-again-after-a-failed-pull@2f671635d510`:
  weir changes LiveStore's behaviour through the backend it gives the
  leader, and a pull that did not reach the object is pulled again on
  LiveStore's backoff.
- `each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision@ac0289e9480d`:
  each tool takes the sync at weir's pin, so a fix in weir reaches each.
- `a-refused-push-waits-on-its-copy-and-is-shown@9d364b2a05c5`: events
  wait on the store and are shown until the object takes them.
- `an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff@947e1b7e17c7`:
  a remote is tried again on a bounded backoff with jitter, never with
  no pause.
- `no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit@a058456263de`:
  each connection's open stops at `TRY_FOR`.
- `a-stores-sync-keeps-the-clouds-refusal-of-its-token-for-an-hour@829ea74a901e`:
  a connection within the hour of a refusal asks for no token.
- `weirs-code-names-no-tool-of-the-family-and-no-source` and
  `weirs-test-code-names-no-tool-either`.

The design departs from none of them. Its decisions are proposed to Boom
as `a-push-that-meets-a-server-ahead-pulls-again-from-the-stores-head@ebc5703a60ae`,
which the code names.

## Goals / Non-Goals

**Goals:** a push that meets a server ahead gets its events to the
object with no page it waits on; a push that the object takes comes back
to the store whether or not its page came; a closed socket is opened again with
nothing else to ask for it; the wait of a tool that runs out names the
object's last answer and how many events wait.

**Non-Goals:** the object's own fixes, which are LiveStore's upstream; a
change of LiveStore's fork; a change of any tool, whose wait takes the
words when it moves its pin of weir; making the clients of one store
take turns, which they never do.

## Decisions

### 1. The watch ends each pull at the object's answer that it is ahead

The watch counts the object's answers that it is ahead in a `watch` of
its own. Each pull it gives subscribes to the count as it begins, and
ends at the first answer after that, with LiveStore's `IsOfflineError`
in the words `the object is ahead of the store's push, so the sync pulls
again from the store's head`. That item is the watch's own, so the
health keeps it as no error, as a server ahead is none. The leader takes
it as a pull that did not reach the object: after its backoff, a second
or so with jitter, it pulls from its head, which carries the events the
store lacks, rebases its waiting events on them, and pushes them again.

The answer passes on to the leader as it came, so the leader holds the
stale batch and never pushes it twice; the pull that ends brings the
rebase that pushes it.

- Not taken: a change of the fork's processor, to pull on the answer. It
  moves weir's pin for a behaviour that the backend gives, and the fork
  is the person's to sign upstream (the claim's decision 6).
- Not taken: a pull that the watch starts again inside the stream, from
  the last number it passed on. It would save the backoff's second, but
  it puts a cursor of weir's own beside the leader's head, and the leader
  already pulls from its head after a pull that ends.
- Not taken: a push that the watch gives as failed, so the leader pushes
  again. The leader would push the stale batch again, and meet the same
  answer, until a page came.

### 1b. The watch ends each pull where a push that the object took does not come back

The watch keeps the highest number of an event that any of its pulls
passed on. At each push that the object takes, it starts a task that
waits for that number to reach the push's last event, for
`TAKEN_COMES_BACK_WITHIN`, 5 seconds. Where it does not, the task asks
for a pull again as an answer that the object is ahead does, through
the same count, so each pull ends and the leader pulls from its head.
That pull's first read holds the event, and the leader confirms it.

The object sends a push's page to each live pull before it answers the
push, so a pull that it lists has the page before the answer comes. The
5 seconds leave room for a leader that is slow to take its pages; a pull
that ends when the page was on its way costs a pull of the events after
the head, and nothing else.

- Not taken: a page that the watch makes of the push's own events. The
  leader would confirm events with no number from the object, and a page
  of the object's in flight would then come twice.
- Not taken: a wait of each tool's, after its open, for the first page
  of its pull. It narrows the window and leaves it open, as the object
  can list a pull late after any read.

### 2. The watch opens a closed socket again

Each backend that the watch makes starts one task on the store's
runtime, `kept_open`. Once the socket is closed, it waits LiveStore's
backoff, `Backoff::default()`, a second for its first try and doubling
to 30 seconds, times a jitter of 0.8 to 1.2 from LiveStore's
`StdRandom`, as the leader waits before a pull again. flume host opens
its own socket again on the same backoff
(`flume-host-holds-a-socket-for-each-attached-account-and-sends-each-change-of-its-capacity-once@f2b3518610fa`),
so the family opens a dropped socket again by one rule. Where the socket is
still closed, it connects the backend through the watch, so a failure is
the health's last error, and each connection carries a token as any
other does. An open socket starts the backoff again from a second. The
task holds the backend weakly, and ends once the store's halt is set at
its shut, or the backend is gone.

The Cloudflare backend opens one socket at a time under its lock, so a
connection of the task's and one of the leader's never open two sockets,
and an open that runs to `TRY_FOR` holds the next try until it ends.
Within the hour of the cloud's refusal of a token, a try asks for no
token and fails with the refusal.

- Not taken: a pull that ends where a page comes on a closed socket, so
  the leader pulls again. It closes the common order, and leaves open
  the one where the socket closes between the watch's look and the
  leader's.
- Not taken: a change of the fork's backend, to keep its socket open as
  LiveStore's TypeScript client does; as in decision 1.

### 3. The health keeps the object's last answer, and gives the words of what waits

`CloudSync` gains `last_answer: Option<PushAnswer>`, the answer's words
and its time on the store's clock. The watch keeps it at each push of
one event or more that the object answers:

- that it took it: `the object took the push of <n> event(s)`;
- that it is ahead of it: `the object is ahead of the push (<LiveStore's
  error>), so the sync pulls again from the store's head`;
- that it refused it, where `refusal_of` reads a refusal: `the object
  refused the push: <the cloud's words>`.

A push that reaches no object, and any other failure, leaves the answer
as it was; that failure is the last error, as before. Nothing else
clears the answer, and after the halt it stays as it was at the shut.

`CloudSync::waits(store)` gives, where events wait, the words of what
waits: the store and how many of its events wait; the object's last
answer and its time in RFC 3339, or that no push has had one; that the
store is not connected, where it is not; and the last error with its
time, where there is one. Where nothing waits, it gives none. A tool's
wait gives these words where it runs out, so no tool writes them again.

- Not taken: the answer that the object is ahead as the last error. The
  sync gets past it, and the claim says it is no failure.
- Not taken: words of each tool's own. Each would say a part of the
  health, as the one of 2026-12-18 said none of the object's answer.

### 4. The proof is a fake of the object on 127.0.0.1

`src/tests/object.rs` serves LiveStore's sync protocol over a WebSocket
on 127.0.0.1, as the cloud's object speaks it: one log; a pull answered
with the events after its cursor and then listed as live; a push taken
where its first event's parent is the head, its page sent to each live
pull and then answered, or else answered that the object is ahead. Each
client is named by its token. The test can leave a client's first live
pull off the list, list a client's next live pull only after the next
push that it takes, close a client's socket after the object answers its
push that it is ahead, and close a client's socket after the page of a
push. Both clients are stores that weir opens, each in its own folder
and synced as its tool gives, so the proof runs the opening, the backend
and the leader that a tool runs.

- Not taken: the cloud's local stage (`resident:cloud`). No gate runs
  it, and it cannot leave a pull off its list on the test's word.
- Not taken: LiveStore's mock backend. It speaks no socket, its live pull
  is one queue per client, and it opens nothing again; it proves the
  health's parts and the socket that nothing opens, and no more.

## Risks / Trade-offs

- A push that meets a server ahead now waits about a second for its
  pull, even where the object's page was on its way.
- A push that the object takes and never sends back waits 5 seconds and
  about a second more before the store holds it as taken. Many clients that
  push at once each pay that second until they get through.
- A store whose cloud is down now tries a connection on its own, at most
  each 30 seconds or so, besides the leader's pulls; each fails at once
  or at `TRY_FOR`, as theirs do.
- A tool that builds a `CloudSync` in its own code adds `last_answer`
  when it moves its pin.
- A pin of LiveStore that changes the leader's answer to a pull that did
  not reach the object, or that keeps its own socket open, makes a
  decision of this design moot; the tests of the ahead order and of the
  socket then still hold the behaviour.
