# Proposal

## Why

A host can restore a store's history from a backup that is older than
the store's head in the ledger. The history then syncs only once the
ledger's head for it extends the restored head, and it records one entry
for the events that only its host held and lost
(`a-restored-history-syncs-only-once-the-ledgers-head-extends-it@b8ae64fee8c0`).
weir opens every tool's store and syncs it
(`a-tool-opens-its-store-for-a-drive-through-weir-resident`), and today
it opens and syncs a restored history as it opens any other, with no
look at the ledger. So a restored copy syncs with no proof, a history
that the ledger's head does not cover still opens, and a store kept on
its host carries on past its lost events with no entry to show the loss.

## What Changes

- An open store gives its head: the size and the root of the tree over
  its history, through `weir-tree`. A synced store's history is its
  events that its object took. A store with no backend's history is
  every event of its log. The tool writes this head into the ledger after
  each write (`each-store-writes-its-signed-head-into-the-ledger`), and
  weir judges a restored history by the same head.
- A tool gives, at each opening, the newest head that the host's copy of
  the ledger holds for the store, and the event of its store that records
  a loss: its name and the tool's maker of its input. weir judges the store's head against the ledger's
  head before the store syncs or takes a commit.
- A store that holds the ledger's head opens only where its events give
  the head's root at its size. Otherwise weir refuses the opening, naming
  both heads.
- A store with no backend that is behind the ledger's head has lost the
  events after its restored head, since only its host held them. The
  opening commits one entry, the tool's event with weir's fields, that
  names the restored head and the ledger's head. A store that already
  records the loss records none again. A loss that the tool gives no
  event for refuses the opening.
- A synced store that is behind the ledger's head opens at once, and its
  sync holds every connection, pull and push of the store. weir pulls the
  object's events after the restored head through the store's backend,
  takes none of them into the store, and checks that the restored events
  and the object's give the ledger's head. Only then does the sync go on.
  A proof that fails leaves the sync held and the store taking no commit,
  and the store's health names the refusal.
- The store's health names a proof that waits and a restore refused.
- One property test holds the judge to its rule over every history.

## Capabilities

### New Capabilities

- `restored-histories`: a store's head, the ledger's head that a tool
  gives at the opening, the judge of the one against the other, the loss
  entry of a store with no backend, and the proof that holds a synced
  store's sync.

### Modified Capabilities

- `store-sync-health`: an open store's health names the proof that its
  restored history waits on, and the restore that its proof refused.

## Impact

- `crates/weir-resident`: a new module `restored`, the judge, the loss
  entry and the proof; `Opening` gains the ledger's head and the loss
  event's name; `OpenStore` gives its head and the loss its opening
  recorded; the watch on a store's backend holds its sync until the
  proof; `CloudSync` gains the proof; `OpenError` and `CommitError` gain
  their refusals; the tests' fake object answers each restore's pull.
- No other crate changes. `weir-ledger` reads the ledger's heads for a
  tool, which gives the head to the opening, since `weir-ledger` takes
  `weir-resident`.
- Each tool's store holds the loss entry in its own schema, as
  `weir-alone-spells-a-restored-historys-loss-entry@8b85cbc086e9`,
  proposed with this change, gives it. Each tool's schema is its own
  unit.
