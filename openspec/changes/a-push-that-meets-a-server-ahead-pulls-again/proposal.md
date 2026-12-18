# Proposal

## Why

On 2026-12-18, on the cloud's production, two repositories published to
one drive's store of releases at once, as they may by design. The second
job's push met the object's answer that it is ahead, at 03:35:20Z. The
job then neither pulled nor pushed again. Its wait ran out 74 seconds
later, saying only that the store held 1 event its object had not taken,
and that it had waited 60 seconds. The store was connected, and its
health held no error.

Three faults of the sync in `weir-resident` stand behind it:

- **A push that meets a server ahead waits for a page that may never
  come.** LiveStore's leader holds the push's events after that answer
  until its live pull brings the events after the store's head. It pulls
  nothing of its own. Here the store had missed the other job's events
  in the first place, as a live pull does where the object lists it only
  after a push or loses it. So no page came, and the event waited for
  ever.
- **A socket that closes as a page comes is never opened again.**
  LiveStore's Rust client opens its socket again only when its leader
  pulls or pushes. Its leader waits for an open socket before it pushes,
  and before it takes a page that came. Where the socket closes as a page
  comes, the leader waits for a connection that nothing opens. A test of
  this change found it in about one run of six.
- **The wait says nothing of why.** The store's health keeps no answer
  of the object's but a refusal. A tool's wait that runs out cannot name
  the object's last answer, so it names only its own bound.

Many repositories write one drive's stores at once, by design, so the
fix is the client's, and it never makes them take turns. Each tool takes
the sync through its pin of weir
(`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`).

## What Changes

- The watch on a store's backend ends each live pull at the object's
  answer to a push that it is ahead. The leader then pulls the events
  after the store's head after LiveStore's backoff, rebases its waiting
  events on them, and pushes them again, with no act of the tool and no
  later event.
- The watch opens the store's socket again once it closes, after
  LiveStore's backoff with jitter, a second at first and at most 30
  seconds, until it is open or the store shuts. The leader then pulls
  from its head on the new socket and pushes each waiting event.
- The store's health keeps the object's last answer to a push, with its
  time: that it took the push, that it is ahead of it, or that it refused
  it. `CloudSync::waits` gives the words of what waits to go: the store,
  how many of its events wait, the object's last answer, whether it is
  connected, and the sync's last error.
- A fake of the store's object on 127.0.0.1, speaking LiveStore's sync
  protocol, proves each in an order the test forces.

Nothing changes in LiveStore's fork, which stays at weir's pin.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `store-sync`: a push that meets a server ahead pulls again from the
  store's head; a socket that closes is opened again.
- `store-sync-health`: the health keeps the object's last answer to a
  push, and gives the words of what waits.

## Impact

- `crates/weir-resident`: `src/sync.rs` (the watch's pull, push and
  socket), `src/health.rs` (`CloudSync::last_answer`, `PushAnswer`,
  `CloudSync::waits`), and the tests `src/tests/object.rs`,
  `src/tests/ahead.rs` and `src/tests/health.rs`.
- A tool that builds a `CloudSync` in its own code adds `last_answer`
  when it moves its pin of weir. A tool's wait on its sync gives
  `CloudSync::waits` where it runs out, in place of words of its own.
