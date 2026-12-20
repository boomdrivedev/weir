# Design

## Context

See proposal.md for why. The bolt's head, `21cab874`, holds the take of
an account ledger's head (`ledger-heads`) and the crate `weir-tree`, the
one tree of a store's log (`store-tree`). weir judges no store against
the ledger at its opening.

- A store opens through `weir_resident::store::open`. The opening checks
  its name, drive and build, takes its backend and folder, takes
  `leader.lock`, and boots LiveStore's leader. LiveStore's boot awaits the
  constructor of the sync's backend, then connects, pulls and pushes on
  tasks of its own, with `InitialSyncOptions::Skip`, so the opening waits
  on no network (`store-sync`, "An opening waits on no network").
- The watch, `Watched` in `sync.rs`, wraps the backend that LiveStore
  makes. It passes each `connect`, `pull` and `push` to it, keeps the
  failures and the object's answers in the store's health, and opens the
  socket again once it closes, on LiveStore's backoff with jitter, a
  second at first and at most 30 seconds (`kept_open`).
- `OpenStore::synced_events(until)` reads the store's log, with no
  client-only event, as `weir_tree::Event`s up to an event, and
  `ledger_head::roots_of` gives the tree's root at each size through
  `weir_tree::chain_of`. `HeadAt` is a head's size and root.
- The ledger holds a store's heads as `v1.HeadWritten`, which a host
  writes for a store kept on it after each write, and
  `v1.HourlyHeadWritten`, which a synced store's object writes. Each
  names the store by its name and its drive, with the head's size and
  its root in base64
  (`each-store-writes-its-signed-head-into-the-ledger`). No tool writes
  either yet. `weir-ledger` reads a ledger copy that `weir-resident`
  opened, so `weir-ledger` takes `weir-resident`, and `weir-resident`
  cannot take `weir-ledger`.
- `calls/sync` version 1 holds the snapshot ask alone. The cloud serves
  no consistency proof of a store's tree.
- No published schema holds an event that records lost events.

## Goals / Non-Goals

**Goals:**

- A history restored from a backup syncs only once the ledger's head
  extends the restored head, and records one entry for the events that
  only its host held and lost
  (`a-restored-history-syncs-only-once-the-ledgers-head-extends-it@b8ae64fee8c0`).
- One head of a store, which the tool writes into the ledger and the
  judge reads, built on the one tree
  (`a-capability-is-built-once-in-the-context-responsible-for-it`,
  `a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments`).
- An opening that waits on no network, and a refused restore shown in the
  store's health
  (`a-refused-push-waits-on-its-copy-and-is-shown`,
  `a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up`).

**Non-Goals:**

- No reader of the ledger's heads. weir's one reader of the ledger copy
  (`weir-reads-the-hosts-copy-of-the-ledger-for-every-tool`) gives a tool
  the head that the tool passes to the opening.
- No tool writes its store's head into the ledger in this change, and no
  tool's schema takes the loss entry. Each is the tool's own unit.
- No signature of a ledger's store head is checked: the ledger keeps each
  head as written and verifies none of it, and the judge reads its size
  and root.
- No account ledger copy is judged at its opening. Its heads are its
  take's (`ledger-heads`), and `Opening::ledger` gives no ledger head.
- No event of a synced store's own that the host lost before its object
  took it is recorded. No ledger head holds such an event, so no judge
  sees its loss.
- No restored copy is removed or pulled again from the start. A refused
  restore stays on the host, and a person decides what to do with it.

## Decisions

### 1. A store's head is weir's

`OpenStore::head()` gives the store's `HeadAt`: the number of events of
its history and the root of the tree over them, through
`weir_tree::chain_of`. A store whose backend is the cloud's object, or a
sync of its tool's own, has as its history its events up to the leader's
upstream head, as `synced_events` reads them. A store with no backend
has every event of its log, with no client-only event. A shut store
refuses with `ReadError::Shut`.

The tool writes this head into the ledger after each write of a store
kept on its host, and the judge computes the restored head the same way,
so the two never differ by how each was made. `ledger_head::roots_of`
moves into the new module `restored.rs`, and the take of a ledger head
calls it there. `HeadAt`'s doc names any log's head, not the ledger's
alone.

- Not taken: each tool computes its store's head. Two computations can
  differ, and the judge would then refuse every restore of one tool.

### 2. The tool gives the ledger's head and the loss's event at the opening

`Opening` gains two fields, which `Opening::new` and `Opening::ledger`
leave as none:

- `ledger_head: Option<HeadAt>`: the newest head that the host's copy of
  its ledger holds for the store. For a store with no backend, it is the
  newest `HeadWritten` that this host wrote for the store's name and
  drive. For a synced store, it is the newest head that its object wrote.
  The tool reads it through weir's reader of the ledger copy.
- `lost: Option<Lost>`: the event of the tool's store that records a
  loss. `Lost` holds its `name`, `v<N>.<Name>`, as the tool's generated
  definition gives it
  (`a-reader-names-each-event-by-its-stores-generated-definition`), and
  `input`, the tool's maker of an event's input from its name and its
  arguments, `fn(&str, Value) -> Result<EventInput, Refused>`, as the
  store's generated Rust reads an event and gives its input
  (`Event::read`, then `input`). LiveStore builds an `EventInput` only
  from a typed event, so weir, which spells the entry's arguments, commits
  them through the tool's type.

With no ledger head, the opening judges nothing and opens the store as
it does today.

- Not taken: weir-resident reads the ledger copy. `weir-ledger` takes
  `weir-resident`, so the read would close a cycle of crates, and the
  ledger copy is a store of its own, which its own leader holds.
- Not taken: an opening that takes an `OpenStore` of the ledger copy. A
  tool opens its copy where its own claims say, and a test of a store
  would open a second store to give a number and a root.
- Not taken: the event's name alone. LiveStore's one constructor of an
  input from a name and arguments, `EventInput::raw`, is its tests' alone,
  behind its feature `testing`.

### 3. The judge is one pure function

`restored::judged(history, ledger, recorded)` takes the store's history
as `weir_tree::Event`s, the ledger's head, and the ledger heads that the
store's loss entries name. It answers:

- `Stands`, where `recorded` holds the ledger's head, or where the history
  holds n events or more, n the head's size, and its root at n is the
  head's;
- `Refused { root }`, where the history holds n events or more and its
  root at n is another, `root`;
- `Behind { restored }`, otherwise, with the history's own head as the
  restored head.

The same judge holds the proof of a synced store, over the restored
events and then the object's (decision 5). One property test generates
histories, a ledger head over the history or over a history with one
event changed, at any size up to past the history's length, and loss
entries that name the head or another, and holds the judge to this rule
(`a-rule-over-every-input-is-one-property-test`).

### 4. The opening judges before the store syncs or takes a commit

Where a ledger head is given, the opening boots the leader with the sync
held (decision 5), and, before it returns:

1. reads the store's history as decision 1 gives it, and the arguments
   of each event of its log that `lost` names, each read as weir's entry
   (decision 6); an event that does not read so names no head;
2. judges them;
3. on `Stands`, lets the sync go;
4. on `Refused`, shuts the store as its end does and fails with
   `OpenError::Unextended`, naming the store, the ledger's head and the
   root that the history gives at its size, so the lock goes;
5. on `Behind` with no backend, commits the loss entry (decision 6) and
   answers it from `OpenStore::loss()`, or, where `lost` is none, shuts
   the store and fails with `OpenError::Unrecorded`, naming the store, the
   restored head and the ledger's head; an entry that the store's check
   refuses shuts the store and fails with `OpenError::Entry`, naming the
   event and the check's words;
6. on `Behind` with a backend, and a restored head of one event or more,
   starts the proof on the store's tracker and returns with the sync
   held; with a restored head of none, lets the sync go, since every head
   extends the empty tree.

Every read is of the host's own disk, so the opening still waits on no
network.

- Not taken: an opening that waits for the proof. It would wait on the
  network, and an offline host could not open a copy that is behind.
- Not taken: a judge of a store with no backend through a proof. Only its
  host held the events after the restored head, so nothing else can give
  them.

### 5. The watch holds the sync, and the proof pulls past the hold

The watch gains a hold, a `watch` channel of three states: held, gone and
refused. While the hold is not gone, its `connect`, `pull` and `push`
each wait, and `kept_open` opens no socket, so no connection of the
leader's opens, no pull of the leader's takes an event and no push
leaves. Each wait ends at the store's halt. Where no ledger head is
given, or the judge answers `Stands`, the hold is gone before the opening
returns.

The proof runs on the store's tracker and ends at the store's halt:

1. It takes the backend that LiveStore made, through a slot that the
   watch fills when it makes it, and calls the backend that the watch
   wraps, past the hold. Its connection carries the store's own sync
   token from the store's own source, as each upgrade does.
2. It connects, and pulls from the restored head's number, with no live
   pull, until it holds the events up to the ledger head's size or an
   answer says that no more remain. It reads each event as a
   `weir_tree::Event` and passes none to the leader.
3. It judges the restored events, then the object's, with decision 3's
   judge. `Stands` makes the hold gone, and the leader's pull takes the
   object's events after the restored head, rebases the store's waiting
   events on them, and pushes them. `Refused` refuses the restore with
   the root. `Behind` refuses it with the object's head, the number of
   its last event.
4. A try that does not reach the object, a connection, a pull's failure
   or a socket that closes, is the sync's last error in the health, and
   the proof tries again on LiveStore's backoff with jitter, a second at
   first and at most 30 seconds, as `kept_open` does
   (`an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff`).

A refused restore sets the hold to refused: the sync stays held while the
store is open, and each later commit fails with `CommitError::Restore`,
naming the refusal. The store's events on the host stay as they are.

- Not taken: a second backend for the proof. It would open a second
  socket and ask a second token, and LiveStore makes the backend from the
  leader's own arguments.
- Not taken: the leader's own pull, judged after. Its events enter the
  store before the proof, which syncs a restored history without it.
- Not taken: a consistency proof that the cloud serves. `calls/sync`
  serves none, and the restored events with the object's give the root,
  as the take of a ledger head proves its heads from the copy's events
  (`a-host-takes-a-ledger-head-only-when-it-extends-the-last-it-took`).
- Not taken: the hold in the backend's constructor. LiveStore's boot
  awaits the constructor, so the opening would wait on the proof.

### 6. The loss entry is the tool's event with weir's fields

`restored::Entry` spells the entry's arguments once:

```json
{
  "restored": { "size": 3, "root": "<root at size 3, base64>" },
  "ledger": { "size": 5, "root": "<root at size 5, base64>" }
}
```

Each root is its 32 bytes in base64 with its padding, as a checkpoint and
the ledger's `root` write it. The entry is read with no other field. The
opening makes the entry's input with the tool's maker,
`(lost.input)(&lost.name, args)`, and commits it through the store's own
commit, so the store's check, its maker's rule and the commit's bound of
30 seconds hold as for any commit. Each tool's store holds the event in a
version of its own schema
(`weir-alone-spells-a-restored-historys-loss-entry@8b85cbc086e9`,
proposed with this change; `every-tools-records-for-a-drive-are-its-livestore-store`,
`each-stores-events-have-one-schema-and-one-generator`). The opening
answers the loss it recorded from `OpenStore::loss()`, as a `Loss` of the
restored head and the ledger's head, so the tool writes the store's head
after it, as after each write.

A store that recorded its loss holds an entry that names the ledger's
head. Until the tool writes its next head, each opening finds the entry
and records none again, though the store's size may then pass the ledger
head's size with another root.

- Not taken: an event that weir adds to every store's schema, as it adds
  the table `build`. The cloud speaks each store's schema as published,
  so a store that later syncs would push an event that its schema lacks.
- Not taken: the entry in the ledger. The claim records the loss in the
  history that lost the events.
- Not taken: an opening that goes on without an entry where the tool
  names no event. A loss that no entry records breaks the claim.

### 7. A refusal is named in the opening, the commit and the health

`CloudSync` gains `proof: Option<Proof>`. `Proof::Waits { restored,
ledger }` stands from the opening of a synced store behind the ledger's
head until the proof holds or is refused. `Proof::Refused(RestoreRefusal)`
names the store, the restored head, the ledger's head, why, as the root
that the events give at the ledger head's size or the object's head, and
the time on the store's clock, for as long as the store is open. While
either stands, the store is not caught up, and `CloudSync::behind` says
that the copy waits for the proof that the ledger's head extends its
head, or names the refusal. A store with no backend has no proof. The
heads are public, so no refusal holds a secret
(`no-record-of-weirs-holds-a-secret`).

### 8. The tests restore a folder and drive the fake object

`src/tests/restored/` holds the tests, one module for each part:
`judge`, `head`, `opening`, `loss`, `proof` and `health`. A test backs a
store up by copying its folder while it is shut, and restores it by
putting the copy back in place of the folder. It takes the ledger's head
from `OpenStore::head()` before the restore, or from the fake object's
log through `weir_tree`.

The fake object of `src/tests/object.rs` also refuses a number of a
client's upgrades with a status, takes an event in place of one of its
log, and records each push that it takes. The loss tests open the test
store with a schema of the tests' own: the cloud's test store and one
event more, `v2.HistoryRestored`, whose check takes version 1 through the
test store's generated check and the entry through `restored::Entry`.
One test's check refuses the field `restored`. No test reaches the
network, and no test names a tool of the family
(`weirs-test-code-names-no-tool-either`).

### 9. The crate's docs name the judge, the hold and the entry

The docs of `restored.rs`, of the crate, of `store.rs`, of `sync.rs` and
of `health.rs` name the store's head, the ledger's head that the tool
gives, the judge, the hold, the proof and the loss entry, and the claims
that each rests on
(`a-code-comment-says-its-point-or-names-a-claim`,
`weirs-code-names-no-tool-of-the-family-and-no-source`). The module
stays in `weir-resident`, the one weir crate that keeps state
(`the-residents-skeleton-is-the-one-weir-crate-that-keeps-state`).

## Risks / Trade-offs

- [No tool writes its store's head into the ledger yet] → No tool's store
  is judged until its tool gives a ledger head. The tests give heads, and
  each tool's unit gives its own.
- [weir cannot tell a restored copy from one that lags] → Every synced
  copy behind its object's head in the ledger proves before it syncs.
  The proof pulls the events that the sync pulls next, so a copy that
  lags pulls them twice.
- [A copy far behind holds the object's events for the proof] → The proof
  keeps the events only until it judges them. A copy with no synced event
  proves nothing.
- [A tool gives a head of another host or of another store] → The judge
  refuses or records a loss against it. Decision 2 names the head that
  the tool gives, and the reader of the ledger is weir's one reader.
- [A store with no backend whose newest ledger head is its object's] →
  A store that left the cloud would record events as lost that its object
  holds. Decision 2's head of a store with no backend is the newest one
  that its host wrote.
- [A refused restore takes commits until its proof refuses it] → Commits
  that the store took while its proof waited stay on the host and never
  sync. Its health names the refusal, so a person sees it.
- [A tool's schema without the loss entry] → weir refuses to open the
  tool's restored store that lost events. The proposed claim
  `weir-alone-spells-a-restored-historys-loss-entry` binds each tool's
  schema to hold it.
