# Proposal

## Why

When a store's object in the cloud refuses a push, LiveStore's client
keeps the events and sends them again with backoff, and each event
behind the refused one waits. A store's sync health shows only that a
push failed, in LiveStore's words, so the person cannot see which event
the cloud refused or why.
`a-refused-push-waits-on-its-copy-and-is-shown@9d364b2a05c5` decides
that the copy keeps the refused events and shows the refusal and its
reason with the store's sync state until the push goes through. The
change that made the health left the refused event to a later piece of
weir. This change is that piece.

## What Changes

- A store's sync health gains a fifth part, the cloud's refusal of the
  store's push: the name of the event that the cloud refused, the
  cloud's reason, and when the cloud first refused it.
- weir-resident's watch on LiveStore's backend reads a push's failure
  as the cloud's refusal where the failure holds the cloud's words and
  those words begin with the name of an event of the refused push. Any
  other failure of a push stays the last error alone.
- A refusal with the same event and reason as the one the health holds
  keeps its first time. A refusal with another event or reason takes
  its place. The first push that goes through drops it.
- A refused push leaves the store open with its events. Its commits go
  on, and its sync sends the events again on LiveStore's backoff until
  the object takes them. weir takes back no event and drops none.
- The refusal holds the event's name and the cloud's words alone, and
  no value of an event's arguments.
- A store with no backend has no push refusal, and a shut store keeps
  the push refusal that it had at its shut.
- **BREAKING** for a tool that builds a `CloudSync` in its own tests:
  the struct gains the field `push_refusal`.

Not in this change: the check of each event before the commit, which
`weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store`
covers in a change of its own; each tool's status, which reads the
health; and the page's sync banner in boomdrive-cloud.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `store-sync-health`: the health answers a fifth part, the cloud's
  refusal of the store's push, which names the refused event and the
  cloud's reason, keeps when it came, and goes once a push goes through.
  The store with no backend and the shut store answer it as they answer
  the other parts.
- `store-sync`: a push that the cloud's object refuses waits on the
  store, which keeps its events and sends them again on LiveStore's
  backoff until the object takes them.

## Impact

- `crates/weir-resident/src/health.rs`: the type `PushRefusal`, the
  field `CloudSync::push_refusal`, and the memory that keeps the
  refusal and drops it.
- `crates/weir-resident/src/sync.rs`: the reading of a push's failure
  as the cloud's refusal, and the watch's push, which keeps the refusal
  on a refused push and drops it on a push that goes through.
- `crates/weir-resident/src/lib.rs`: the crate's docs, which name the
  parts of the health.
- `crates/weir-resident/src/tests/health.rs`: the tests of the new
  scenarios, over LiveStore's mock backend, with the cloud's answer made
  through `livestore-sync-cf`'s own mapping of a server's error.
- No new dependency, and LiveStore's crates stay at weir's pin.
