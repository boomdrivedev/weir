# Proposal

## Why

weir holds the one reader of the host's copy of an account's ledger,
for each team's members and for each member's keys, and timber and
sluice count approvals through it
(`weir-reads-the-hosts-copy-of-the-ledger-for-every-tool@5adddd8af51f`).
weir-ledger reads the teams today, and it reads no key and no store's
head. So no tool can yet ask weir which keys stood for a principal at
an entry, or whether an act counts for good
(`an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation@efe950d61624`).
weir now takes the ledger copy's head and keeps the last one taken
(`a-host-takes-a-ledger-head-only-when-it-extends-the-last-it-took@1c316b47995e`),
and the copy's own events prove each entry under that head. So the
reader can count each key event with its domain's proof
(`a-key-event-counts-only-with-its-domains-proof@6f92d06faf1e`).

## What Changes

- weir-ledger reads the copy once, up to the last head that the copy
  took. It checks again that the copy's events give that head's root.
  Every answer names that head, and it counts no entry past it. A copy
  that has taken no head answers behind. A copy with no backend
  answers no team, no key and no head, and says that it has no backend.
- The read stops just before an event that weir's pinned definition
  lacks. It answers up to the entry before that event, marks the answer
  stale and names the event
  (`each-event-is-critical-unless-its-schema-marks-it-skippable@1784b1d74f9f`).
  The pinned set, `ac3cdcf1`, marks no event skippable.
- The read checks each key event again, as every copy does:
  - each principal's chain of `previous` digests;
  - no key registered twice;
  - a revocation names a key that stands for its principal;
  - a machine event's `size` and `head`;
  - each `timber-key` signature, under a key that stands for its signer;
  - a host's signed registration, over its call's rebuilt context.
- Any event that fails a check refuses the whole copy: no team, no key
  and no head. The refusal names the entry, the event and why
  (`weir-gives-nothing-from-a-ledger-copy-whose-events-do-not-fold@ff4442467cd2`).
  **BREAKING**: `Teams::read` is replaced by the one read, which gives
  the teams with the keys and the heads.
- The reader answers each of these:
  - the domain's digest, and each principal's id;
  - a principal's standing keys at an entry;
  - a key's holder at an entry;
  - the first store's head that holds an act;
  - whether a key stood for a principal when that head entered the
    ledger: for good, revoked, on the host only or never held.
- weir-resident gives a tool two reads that the reader needs:
  - the last head that a ledger copy took;
  - the copy's synced events under that head, each with its number,
    parent, name, arguments, client and session, held again to the
    head's root.
- weir-resident's test kit serves the fake cloud that weir-resident's
  own tests use. The fake syncs a store, answers the head key and the
  snapshot ask, and writes events of its own. weir-ledger's tests read
  copies that pulled their events from it and took its head.
- weir-attach checks a host's signed statement from its fields, with
  the caller's first word, beside the statements that it signs.
- weir-sign gives other crates' tests its software keys, behind the
  feature `soft`, so that a test signs in `timber-key` as a security
  key does.
- Not in this change:
  - one copy for each host, a design of boomdrive-design's own;
  - drive access;
  - a local domain's own ledger;
  - the events that the cloud writes beyond `ac3cdcf1`;
  - any change to timber, sluice or the cloud.
- timber-verify's leaf digest and its four tests are already in
  weir-tree, which holds no LiveStore. The reader takes the leaf from
  there.

## Capabilities

### New Capabilities

- `ledger-read`: the one read of an account's ledger copy. It reads up
  to the last head that the copy took, and answers behind with no head
  and nothing with no backend. It stops before an event that the
  definition lacks, and every answer names the head.
- `ledger-keys`: each principal's key events, the checks of each event
  again, and the answers: the domain's digest, each principal's id, the
  standing keys at an entry and a key's holder.
- `ledger-store-heads`: each store's signed heads in the ledger, the
  first head that holds an act, and whether a key counted for an act
  for good.

### Modified Capabilities

- `ledger-teams`: the teams come from the one read, from the team
  events up to the last head taken. A failing event of any kind refuses
  the copy whole. The classes of the ledger's events are team, key, head
  and nothing.
- `ledger-heads`: a tool reads the last head that its copy took, and
  the copy's events under it, each with all six members that its leaf
  hashes, held again to the head's root.
- `resident-test-kit`: the kit serves a fake cloud of a store.
- `host-calls`: weir checks a host's signed statement from its fields.
- `person-signature`: weir-sign's software keys sign for other crates'
  tests.

## Impact

- `crates/weir-ledger`: a new read module and key and head modules,
  `teams.rs`, `lib.rs` and its tests. It takes `weir-tree`, `weir-sign`
  and `weir-attach`, and its tests take weir-resident's kit and
  weir-sign's soft keys.
- `crates/weir-resident`: `ledger_head.rs` and `store.rs` give the two
  reads. The fake object moves from `src/tests/object.rs` into the kit,
  and its test-only dependencies become dependencies of the feature
  `kit`.
- `crates/weir-attach`: `statement.rs` checks a statement.
- `crates/weir-sign`: `src/tests/soft.rs` moves to `src/soft.rs`
  behind the feature `soft`.
- No new crate. Every crate that the change takes is already in the
  workspace, so `deny.toml` is unchanged.
- timber's and sluice's moves to the reader are units of their own
  after a weir release.
