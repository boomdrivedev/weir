# Design

## Context

See proposal.md for why. weir's shell pins the published schemas at
`f3135766`, production's set, whose ledger holds versions 1 to 3.
`798835a0`, staging's set, against it, in the folders that a weir crate
reads:

| Folder | `f3135766` | `798835a0` |
|---|---|---|
| `calls/host` | versions 1 to 7, stable | the same files |
| `calls/sync` | version 1, stable: 2 bodies | version 1, stable: also `ConnectedHostsAnswer`, `HostFacts` and `Refusal`, and more shared definitions |
| `stores/ledger` | versions 1 to 3, stable | version 4 too, beta: 8 events. One description of version 1 differs |

weir's generator writes the Rust of both folders at `798835a0` with no
change of its own, tried in a scratch folder: a new `v4.rs`, with version
4's member events as the variants `V4MemberKeyRegistered` and
`V4MemberKeyRevoked`, `V4RoleGranted`, and its local domain's three with
the same prefix.

What the cloud holds a version 4 entry to, in
`workers/control-plane/src/ledger/` of its repository:

- A signed first key (`first-key.ts`): the event's key signed the lines
  of `first-key` with a touch, and the ledger holds no key of the member.
- A member's key (`member-keys.ts`): version 1's messages. `signature`
  needs a touch, whatever the setting, so a member's plain key signs no
  entry. A plain key's own `possession` needs none. A plain key is
  registered only while the setting allows it, and revoked under either.
- The setting (`plain-keys.ts`): `previous` is the last setting's digest
  or absent, and an owner's touch signs it. A ledger with no setting
  forbids.

The key fold, `KeyFold` in `keys.rs`, holds each key event to its chain
and its signatures and then gives the pure fold `Keys` one step.
`Ledger::counts` answers an act from `Keys` and the store heads.

## Goals / Non-Goals

**Goals:**

- The read and the cloud agree on which keys stand and which acts count,
  for each entry that the cloud writes of version 4.
- A tool that asks for an act's standing gets the setting's answer without
  asking for the setting.

**Non-Goals:**

- weir judges no signer's role, so it checks no `v4.RoleGranted`, as it
  checks no `v1.RoleGranted`, and does not judge whether the signer of a
  setting is an owner. The ledger's object judged it before it wrote the
  entry (`weir-reads-the-hosts-copy-of-the-ledger-for-every-tool@5adddd8af51f`).
- Version 4's three events of a local domain carry nothing for the read,
  as version 2's do: an account's ledger takes none, and the read is of an
  account's ledger. The acts of a local domain that joined an account are
  checked against its own frozen ledger, which this read does not open.
- weir-attach's own types of a host's facts stay. That the generator can
  now write them is left as it is.
- No schema is added or changed, and weir writes no version 4 event.

## Decisions

### 1. The pin names staging's set, and one test keeps it off main

`devenv.yaml` names `798835a0f216e0868badea45c47f75fe9b0fc399`, and
`devenv update schemas` writes the lock
(`weir-pins-the-published-schemas-as-an-input-of-its-shell@8c006c5f9bcb`).
No set of production holds version 4 yet. Work on a new version pins a
beta set on its bolt, and the bolt lands once production speaks the
version (`each-tool-offers-only-schema-versions-the-cloud-speaks@1d0eeebff959`,
`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@59acd681838a`).

The opening speaks each event that the pinned copy holds. A separate test
holds each version of the pinned `stores/ledger` to the mark stable, and
names each that is not. While the pin names a beta version it fails, and
nothing else does. A bolt's gate runs no test and `main`'s runs each, so
the test is what holds the bolt until its pin moves to production's set.
A beta version can still change (`a-released-schema-version-only-grows@0255d45b5e20`),
and the move of the pin runs the generator's test again, which finds it.

Not taken: an opening that speaks only the stable versions, a list by hand
that must change once more when the mark does; and no test of the marks,
which would let `main` pin a beta set unseen.

### 2. A member's two key events are read in one form

`KeyEvent::MemberRegistered` and `KeyEvent::MemberRevoked` each hold one
struct of `keys.rs` with the event's fields as text, which `change_of`
fills from version 1's type or version 4's. Their messages are the same
lines in both versions, so one builder, one check and one chain read both
(`each-principals-key-events-form-their-own-chain@e8b54a71c64c`). The read
takes a security key at version 4 too, since the schema allows it, though
the cloud writes one at version 1.

Not taken: a variant for each version, which writes each check twice.

### 3. A signed first key is checked under its own key

`KeyEvent::FirstSigned` takes the chain's first place, as
`v1.FirstKeyRegistered` does. Its signature is checked by
`weir_sign::verify` under the key that the event names, which refuses
another key's signature and one made with no one present
(`weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace@68734275cc7c`).
This is the one key event that no standing key signs: the cloud checked
that the key stands for the member in another ledger, and no copy can
(`the-cloud-writes-a-first-key-only-at-a-sign-in@4e0c6190ecfc`). The key
signs its own entry alone, so `who-signed-is-read-from-the-key@b2256fbe7d64`
holds for every act after it.

### 4. The pure fold holds the setting

`Keys` takes a third kind of step, a setting at an entry, and answers the
setting before an entry as the public enum `PlainKeys`: `Allowed { entry }`
or `Forbidden { entry: Option<u64> }`, `None` where the ledger holds no
setting. `KeyFold` keeps the digest of the last setting, holds the next
one's `previous` to it, and refuses a break with a fault of its own,
`Fault::Setting`, since a setting is on no principal's chain.
`v4.PlainKeyPolicyChanged` is classed as a key event: `timber-key` signs
it and the key fold reads it.

`Keys::step` refuses a registration of a plain key for a member while the
setting before its entry forbids it, `Fault::PlainForbidden`, after the
check that the ledger never held the key, in the cloud's order. A key is
plain where `weir_sign::check_key_type` answers `Touch::No`, and the rule
is of `Principal::Member` alone. With the rule in the pure fold, one
property test holds it for every sequence
(`a-rule-over-every-input-is-one-property-test@e907c4f925b9`).

The read does not refuse a setting that repeats the one that stands. The
cloud writes none, and one would change no answer.

Not taken: a skipped registration in place of a refusal. A copy with an
entry that breaks a check gives nothing
(`weir-gives-nothing-from-a-ledger-copy-whose-events-do-not-fold@ff4442467cd2`).

### 5. Only a touch signs a key event

`KeyFold::signed_by` refuses a signature for which `weir_sign::verify`
answers `Touch::No`, as a fault of the `signature` that says that no touch
signed it. It covers each event that a member signs: a key's registration
and revocation, a machine's two events, a host's removal and the setting.
Before version 4 no plain key could stand for a member, so no ledger that
the read took is refused by it. The cloud takes each of these from a touch
alone (`a-person-signs-each-act-with-the-key-itself@e7f76c31c695`). A
`possession` is checked under the new key and takes either.

### 6. An act's answer reads the setting where it reads the key

`Ledger::counts` finds the entry before which it reads the key: that of
the first head that holds the act, or past the ledger's head where none
does. It reads the setting before that same entry
(`a-signers-standing-is-read-where-its-acts-head-entered-the-ledger@d3802eb1f32c`,
`an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation@efe950d61624`).
A plain key of a member that the setting there forbids answers
`Counted::Forbidden { entry }`, after never held and revoked and before
for good and on the host. Its `entry` is an `Option`, as `PlainKeys`
gives it, so the answer never falls through to one that counts; a read
always names an entry, since a plain key stands only after one allowed it.

`Ledger::plain_keys(at)` answers the setting as every other question is
answered: with the head, stale past a stop, and behind past the head
(`a-gate-check-fails-what-it-cannot-read@8591711fbf84`). `StandingKey` and
`Held` gain `forbidden: bool`, read at the entry asked, so that a tool
that finds a signer by its keys sees the setting where it sees the key.

Not taken: leaving a forbidden key out of the standing keys. It still
stands for its member: it is revoked by name, and it counts again once an
owner allows plain keys.

### 7. The opening takes the eight events

`schema()` takes each with a materializer that writes nothing. `MAKERS`
names `member` for `v4.FirstKeySigned` and `v4.MemberKeyRegistered`, and
`by` for `v4.MemberKeyRevoked`, `v4.PlainKeyPolicyChanged` and
`v4.RoleGranted`, as the cloud's definition does; the local domain's three
name none (`an-event-that-names-its-maker-is-pushed-by-its-maker@2ad4f8c4d86b`).
`IDENTIFIERS` names each `key`, `credential`, `signature` and
`possession` of the eight
(`weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store@af7d6c0dd600`).
`EVENTS` classes each by its generated name
(`a-reader-names-each-event-by-its-stores-generated-definition@0f28ed886071`).

Three events have no example in the set, since a touch signs each. Their
tests build them with `weir_sign::soft`'s keys, as the tests of version
1's events do.

## Risks / Trade-offs

- [The bolt cannot land until production's set holds version 4] → The
  test of decision 1 says so by name. Once production publishes the set,
  the pin moves to it, the generator writes both folders again, and the
  test passes.
- [A beta version can change before production speaks it] → The
  generator's test and the examples' test fail at the new pin, naming the
  file.
- [`Counted::Forbidden` breaks a tool's match] → A tool that took weir
  and passed over the new case would count what the cloud refuses. The
  build that stops is the wanted outcome.
- [A ledger entry that weir refuses and the cloud took refuses the whole
  read] → Each new check is one that the cloud makes before it writes the
  entry, over the same fields.
