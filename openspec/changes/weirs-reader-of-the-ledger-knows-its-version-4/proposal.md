# Proposal

## Why

The cloud's ledger has a version 4, which weir's definition lacks, so
weir's read of an account's ledger stops just before the first entry of
it and marks every later answer stale
(`each-event-is-critical-unless-its-schema-marks-it-skippable@1784b1d74f9f`).
An account whose ledger holds a member's first key signed at a visit, a
member's plain SSH key or an owner's setting of plain keys therefore has
keys that the cloud counts and no tool does.

## What Changes

- weir's shell pins the published schemas at `798835a0`, the newest set
  that holds the ledger's version 4, which the set marks beta. A bolt may
  pin it; `main` takes the version once production speaks it
  (`each-tool-offers-only-schema-versions-the-cloud-speaks@1d0eeebff959`).
- The read takes `v4.FirstKeySigned`, a member's first key in a second
  account, and checks that the key signed this ledger's domain
  (`the-cloud-writes-a-first-key-only-at-a-sign-in@4e0c6190ecfc`).
- The read takes `v4.MemberKeyRegistered` and `v4.MemberKeyRevoked`, whose
  key may be a plain SSH key, and checks their signatures.
- The read takes `v4.PlainKeyPolicyChanged`, checks its signature and its
  place after the setting before it, and answers the setting at an entry
  or at the head
  (`an-accounts-ledger-forbids-a-persons-plain-ssh-key-until-an-owner-allows-it@f0c3167b328b`).
- **BREAKING** An act that a member's plain key signed counts only where
  the setting allows plain keys at the act's place in the ledger; where it
  does not, the answer is a new one, forbidden. Each standing key and each
  holder that the read answers says whether the setting forbids the key
  there.
- The read refuses a plain key registered while the setting forbids it,
  and a key event or a setting that a plain key signed, as the cloud
  refuses to write either.
- The ledger's opening speaks version 4's events, each with its maker.
- weir-attach's generated sync bodies are written again from the new set,
  whose version 1 of the sync calls has grown.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ledger-keys`: a signed first key opens its member's chain and proves
  its own ledger; a member's key events of version 4 are read as version
  1's are; the account's setting of plain keys, its chain and its answer;
  a plain key registered only while allowed, and signing no key event;
  each answer of a key says whether the setting forbids it.
- `ledger-store-heads`: an act by a member's plain key counts only where
  the setting allows it.
- `ledger-teams`: the pinned copy holds version 4 of the ledger; the
  opening's spoken names and makers and the reader's classes take its
  eight events; each version that the pinned copy holds is stable.
- `sync-calls`: a host's facts stay types written by hand, held to the
  forms' examples, now that the pinned copy holds the forms.

## Impact

- `devenv.yaml` and `devenv.lock`: the pin of the published schemas.
- `crates/weir-ledger`: the generated `src/events/`, `keys.rs`,
  `heads.rs`, `read.rs`, `teams.rs`, `opening.rs`, `lib.rs` and their
  tests. `Counted` gains a case, and `StandingKey` and `Held` a field, so
  a tool that matches or builds them changes with this weir.
- `crates/weir-attach`: the generated `src/sync_bodies/`, a doc of
  `host_facts.rs` and one test. No call and no type that it gives changes:
  the set's `calls/host` is the one that weir reads today.
- The test that holds the pinned copy to stable versions fails while the
  pin names a set whose version 4 is beta. It keeps the bolt off `main`
  until the pin names a set that production speaks.
