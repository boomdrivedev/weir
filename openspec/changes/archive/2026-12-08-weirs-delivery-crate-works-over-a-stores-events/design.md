# Design

## Context

See proposal.md, Why. `weir-delivery` holds four records, a delivery
under its key, a handover, a confirmation and a known name, with the
earlier majors of the delivery and the confirmation read and
upgraded. Each call takes a deliverer's records, reads them into a log
of the crate's own (`src/log.rs`), and numbers each delivery one past
the log's last number. A confirmation holds the number of its reader's
position. `weir-pack` runs the 28 cases under `pack/delivery/` through
weir's crate and through a store its caller hands it, whose seam reads
and adds records with no number.

LiveStore numbers each event of a store in one total order. Its
leader's `events_stream` gives the events its sync backend confirmed,
each with its global sequence number, from a number given. A copy's
local events stand after the events it pulls from upstream, so their
numbers can change until they settle.

The claims this design rests on, as `boom query --path weir:<file>`
gives them for `crates/weir-delivery`, `crates/weir-pack` and
`pack/delivery`:

- `flumes-and-sluices-inboxes-share-one-delivery-form-and-one-crate-in-weir@752e18fde580`,
  `a-deliverys-records-name-four-formats@96a18c0cc247` and
  `a-reader-keeps-its-own-position@17a93cd4be84`: the change's sources.
  Each delivery event is an event of its tool's store, numbered by the
  store's settled order, and the crate keeps no log of its own.
- `a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position@7b0157774496`,
  `a-delivery-is-recorded-once-per-key-and-never-changes@5bedab8cb0fc`,
  `a-second-record-under-a-held-key-returns-the-delivery-that-stands@61c22dee15af`,
  `a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown@2b19422319e1`,
  `an-answer-of-what-is-pending-says-whether-the-readers-name-is-known@4608b88358c9`
  and `a-reader-with-storage-reads-the-log-after-its-position-through-read-after@c00886b004e7`:
  the form's rules, which stand.
- `a-prune-keeps-each-readers-position-and-the-logs-last-number@f233d5c99815`:
  a prune drops done deliveries from a deliverer's tables, and the
  store's log keeps every event.
- `weir-delivery-alone-spells-a-deliverys-records@714e5d3e55eb`,
  `each-stores-events-have-one-schema-and-one-generator@6d8c3ff23647`
  and `every-tools-records-for-a-drive-are-its-livestore-store@97ca19913d11`:
  the crate gives the events' fields, and each tool's store holds them.
- `the-delivery-calls-are-functions-over-records-and-times@3b985f956d3b`,
  `no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1` and
  `weir-judges-no-capture-and-starts-no-agent@33483cf9a8ae`: what a
  call reads and never does.
- `weirs-delivery-form-uses-the-terms-of-message-logs@a73fe918c9f0`
  and `names-use-the-domains-terms@343c9fac7fc5`: the words.
- `every-record-names-its-format-and-major@3f35f0f82cd3` and
  `records-are-recutils-at-rest-and-json-in-flight@6cd01331cb88`: the
  majors and the spellings. This design departs from both; see D7.
- `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`
  and `weirs-test-code-names-no-tool-either@eefaa714b65f`: no doc, test
  or case names a tool of the family.
- `every-pack-case-is-one-folder-under-its-shape-and-cites-what-it-exercises@5445f048e0cd`
  and `every-profile-host-and-adapter-passes-the-pack@d6eb58473840`:
  the pack's cases.
- `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`,
  `a-rule-over-every-input-is-one-property-test@e907c4f925b9`,
  `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d` and
  `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`: the
  tests and the doc comments.

This design proposes four new versions to Boom, each with the cause
`a-reader-keeps-its-own-position@17a93cd4be84`, and rests on each:

- `a-deliverys-records-name-four-formats@007c702ce988`: the events'
  names and majors, and each tool's schema files (D1, D6).
- `a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position@e456e29b4d6d`:
  a confirmation moves a position only to a delivery before it that
  names its reader (D2).
- `a-delivery-is-recorded-once-per-key-and-never-changes@84c2ad7446f6`:
  the first delivery under a key in the store's order stands (D2).
- `the-delivery-calls-are-functions-over-records-and-times@00896afcc3dc`:
  the calls take numbered events, and `prune` names what the tables
  drop (D3, D4).

## Goals / Non-Goals

**Goals:**

- Every call counts a delivery at the number its store gives its
  event, and the crate makes, stores and upgrades no number.
- A reader's position is the number of the delivery its confirmation
  names, so a confirmation's event holds no number.
- The pack holds a deliverer's store to the cases whatever numbers the
  store gives, as long as they rise.

**Non-Goals:**

- How a tool reads its store's settled events, commits the events a
  call returns, or keeps the tables a prune drops from. Each is the
  tool's, through `weir-resident` and its own store's schema, in the
  change that moves its weir pin.
- The JSON Schema files of the four events in a tool's store (D6).
- Any change to the form's rules: when a delivery is pending, when it
  is done, a known name, an expiry, a refusal and its field stand as
  the specs hold them.

## Decisions

### D1. Four events with no number, named in their tool's store

`Record` becomes `Event`, with the variants `Delivery`, `Handover`,
`Confirmation` and `Known`. `Delivery` drops `number`, `Confirmation`
drops `number`, and the `Earlier` variants go. `Event::name()` gives
`Delivery`, `Handover`, `Confirmation` or `Known`, which a tool's store
version `N` holds as `v<N>.<Name>`.

The delivery and the confirmation are now `weir-delivery/3` and
`weir-confirmation/3`: a field dropped is a new major
(`every-record-names-its-format-and-major`), and `/3` lies after every
major a release wrote, so no `/2` text ever reads as the current form.
The handover and the known name keep their fields and `/1`.

Not taken: `weir-delivery/2` with no number, which a reader could not
tell from a `/2` that holds one; and event names in the past tense, as
LiveStore's examples name them, which the decision's four names rule
out (`weirs-delivery-form-uses-the-terms-of-message-logs`).

### D2. A call takes the store's events, each with its number

Every call takes `&[Numbered]`, where `Numbered { number, event }` is
one event of the store with its number in the store's settled order,
in that order. A `Number` is a whole number from 1. A call refuses
numbers that do not rise, naming `number`, and takes any gap between
them: a tool's store numbers its other events between its deliveries.
The caller filters its store's events to the four names.

A delivery is the first one under its key in the store's order, and a
later one under that key is passed over. Two `record` calls that both
ran before either delivery settled give two events under one key, and
the store's order alone says which stands.

A reader's position is the highest number among the deliveries its
confirmations name by key. A confirmation moves it only where its key
names a delivery numbered before the confirmation that names its
reader. Any other confirmation is passed over and moves nothing. The
store's log never changes, so a refusal of one such event would refuse
every later call of its deliverer for good; passing it over loses no
delivery, which stays pending and may be delivered again.

Not taken: a number the crate counts among the form's own events,
which is the second numbering the decision rules out; and the
confirmation's own number as its reader's position, which would count
deliveries recorded after the one confirmed as taken.

### D3. The calls read the store's log, never its tables

The calls read every event of the form that the store's log holds. The
log keeps every event (`a-prune-keeps-each-readers-position-and-the-logs-last-number`),
so a confirmation's key always names its delivery's number. A reader
with storage of its own gives `read_after` only the events after its
position.

`prune(events, keys)` gives each delivery under a key given, by key
and number, in number order, and refuses a key not done, naming a
reader whose position lies before it. It returns nothing to add and
nothing that stays. The deliverer drops what it names from its own
tables, and the next call reads the log as before.

Not taken: calls over a deliverer's tables after a prune, which would
need each position to hold the number of a delivery the tables no
longer hold, and so a number in a confirmation again.

### D4. The answers

- `record` gives `Recorded::Add(Delivery)`, the one event to commit,
  or `Recorded::Held { number, delivery }`. It looks for a held key
  before any field but the key, as now.
- `deliver` and `confirm` give the events to commit, or
  `AlreadyConfirmed(Position)`. `Position { reader, number, key, at }`
  replaces the confirmation that held a number.
- `pending` gives each reader's pending deliveries, each with its
  number, the keys done and each position. It gives no last number.
- `read_after` gives each delivery after the number given, with its
  number, and the last number: that of the last event given after it,
  or the number given where none lies after it. The reader saves it
  with its act on what it read.
- `prune` gives the deliveries to drop, by key and number.
- `upgrade` goes.

### D5. Settled events alone

A caller gives only the events its store has settled, as
`events_stream` gives them. A delivery, a handover or a confirmation
that a call returned and the tool committed is not given until it
settles. Until then its delivery stays pending and may be delivered
again, so a rebase never counts a delivery taken that its reader did
not confirm
(`a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position`).

### D6. The fields in a tool's store

`weir-delivery`'s JSON object of each event is that event's arguments
in its tool's store, `format` first. The crate reads an event from its
arguments alone, and refuses a field missing or one its format does
not name. A tool's store schema holds four event files with those
fields. A file that adds, renames or leaves out a field makes the
store's events unreadable to the crate, so the pack's run over that
tool's store fails (`weir-delivery-alone-spells-a-deliverys-records`).

Not taken: four schema files shipped in `weir-delivery`. A store's
event file names its tool's permission in `x-permission`, which weir
does not choose, and a reference never leaves its version's folder, so
a tool writes its own files either way.

### D7. The spellings, and the claims this departs from

JSON is the events' arguments in a tool's store. recutils spells the
pack's case files, which are records at rest in the tree, and still
passes `recfix`. Neither spelling holds a number.

The delivery events at rest are in each tool's store, not in recutils.
This departs from `records-are-recutils-at-rest-and-json-in-flight`
for the form's events, as
`every-tools-records-for-a-drive-are-its-livestore-store` holds.

No call reads `weir-delivery/1`, `weir-delivery/2`,
`weir-confirmation/1` or `weir-confirmation/2`, and a record of one is
refused, naming `format`. This departs from
`every-record-names-its-format-and-major`, whose reader of a later
major reads every earlier one: the accepted decision
`flumes-and-sluices-inboxes-share-one-delivery-form-and-one-crate-in-weir@752e18fde580`
says weir reads no earlier major of the form's records, and a
breaking release of a deliverer starts with no state.

### D8. The store seam and the pack's stores

`Store::read` gives `Vec<Numbered>`, every event the store holds in
its settled order, the numbers rising. `Store::add(&[Event])` commits
the events given, all or none, and the store numbers them after every
event it holds. A store drops no event from what `read` gives.

The pack's tests run the cases through four stores: a list numbering
each event by its place, recutils text, JSON lines, and a list
numbering each event 10 times its place. Three faulty stores stand for
the run's failures: one that drops expired deliveries, one that adds
no known name, and one that numbers every event 1.

### D9. The pack's cases

A case's events hold no number. A number a case writes is a place
among the store's events, from 1, and 0 before every event. The run
maps each place to the store's own number before it calls, and each
number of the answer back to its place before it compares. So one case
runs through a store numbering 1, 2, 3 and one numbering 10, 20, 30.

`kept.rec` goes. A `prune` case names the keys `prune` gives under
`[prune] keys`. The cases change so:

| Case | Now |
|---|---|
| `a-number-after-a-prune`, `deliveries-numbered-in-order` | removed: the crate makes no number |
| `an-earlier-log-loses-nothing-pending` | removed: no earlier log is read |
| `a-prune-keeps-each-position` | `a-prune-of-a-done-delivery`, expecting `[prune]` |
| none | `a-later-delivery-under-a-held-key-is-passed-over`, calling `pending`, citing 101 and 105 |
| every other | the same name, its events in the current majors with no number |

Clauses 100, 102, 105 and 107 stay cited by the cases that remain.

## Risks / Trade-offs

- [A deliverer that reads its whole log on each call pays for all its
  history] → a reader with storage reads only after its position, and
  a call reads each event once, so the cost grows with the log and not
  its square.
- [A store with no backend confirms nothing upstream] → its leader's
  order is the only order, and no rebase moves it. What that store's
  read gives as settled is the tool's, behind the store seam.
- [A confirmation that names no earlier delivery of its reader is
  passed over without a word] → it moves no position, so its delivery
  stays pending and is delivered again, which the rule allows.
- [flume and sluice break on the new crate] → each takes it in the
  change that moves its weir pin, and a breaking release of each
  starts with no state
  (`an-upgrade-of-flume-or-sluice-starts-with-no-state`).

## Migration Plan

No state migrates. A deliverer that moves its weir pin past this
change records its deliveries as events of its own store, and its
breaking release starts with no state. Rollback is the earlier pin.
