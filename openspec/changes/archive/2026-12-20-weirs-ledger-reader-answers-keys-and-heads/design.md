# Design

## Context

See proposal.md for why. This design reads the bolt's head, `21cab874`,
which pins `boomdrivedev/schemas` at `ac3cdcf1`.

**weir-ledger today**

- It gives `opening`, `schema`, `spoken` and `Teams`.
- `Teams::read(copy)` asks `OpenStore::events` for the five team events
  by name. It reads them from the whole log, with no head, and folds
  them through `Teams::fold`.
- `EVENTS` in `teams.rs` classes each of the 25 generated events as
  `Team` or `Nothing`.
- Its tests open the copy with no backend and commit to it.

**weir-resident today**

- It takes a ledger copy's head through `OpenStore::take_ledger_head`,
  and keeps the last head taken in the copy's `ledger-head` file.
- `kept_head` reads that file, and `synced_events(until)` reads the
  copy's events with all six members. Both are crate-private. So is
  `roots_of`, the judge's root of the events at each size.
- The fake cloud that its tests sync with is `src/tests/object.rs`. It
  speaks LiveStore's sync, answers the key's address and the snapshot
  ask, and takes events only by a client's push.

**The other crates**

- weir-tree already holds timber-verify's leaf, `leaf`, with its four
  tests as they were moved. It holds no LiveStore.
- weir-sign's software keys are in `src/tests/soft.rs`, private to its
  own tests.
- weir-attach forms each host statement through a crate-private
  `context`, and checks none.

**The pinned set's events**

- Key events:
  - `v1.FirstKeyRegistered`, `v1.MemberKeyRegistered` and
    `v1.MemberKeyRevoked`;
  - `v1.HostKeyRegistered` and `v1.HostKeyRevoked`;
  - `v2.MachineKeyRegistered` and `v2.MachineKeyRevoked`;
  - `v3.HostKeyRegistered`, a host's registration signed by its own
    key. The cloud writes it at the attach, or at the host's next
    connection or sync where the ledger holds no signed registration of
    the host. So it may sign again a key that a `v1.HostKeyRegistered`
    registered, naming that entry as its `previous`.
- Head events: `v1.HeadWritten` and `v1.HourlyHeadWritten`.
- No schema of the set holds `x-skippable`, and no answer of
  `calls/host` v4 carries a spoken list of events.

**What each event's description lists**

- Each `timber-key` signature is over lines of the event's fields and
  the domain's digest, each ending in a newline. The cloud builds the
  same lines in `workers/control-plane/src/ledger/key-messages.ts`.
- `v3.HostKeyRegistered.signed` is one of three host statements:
  - the attach: the origin, the code's digest and the key;
  - the connect: the origin, the key, the time and the nonce;
  - the sync: the connect's fields and the store.

**What LiveStore does with an unknown event.** LiveStore's schema meets
a pulled event that it does not define with `UnknownEventHandling::Warn`
by default. It keeps the event in the log and leaves it out of the
tables, so a full read of the log sees it.

**boomdrive-design's answers of 2026-12-20**

- Build the reader over the copy that its caller opens
  (`a-tool-opens-its-store-for-a-drive-through-weir-resident@816b9eb228c1`).
  One copy for each host is a design of its own.
- The reader counts a key event only under the last head that the copy
  took.
- The reader checks no head's signature, since the take checked it. A
  copy that has taken no head answers behind.

## Goals / Non-Goals

**Goals:**

- One read of the copy gives every answer: its teams, its keys and its
  store heads, each up to the last head taken
  (`weir-reads-the-hosts-copy-of-the-ledger-for-every-tool@5adddd8af51f`,
  `a-key-event-counts-only-with-its-domains-proof@6f92d06faf1e`,
  `a-host-takes-a-ledger-head-only-when-it-extends-the-last-it-took@1c316b47995e`).
- Each key event is checked again, as every copy checks it
  (`each-principals-key-events-form-their-own-chain@e8b54a71c64c`,
  `a-key-the-ledger-has-held-is-never-registered-in-it-again@5e88f2ea3bb9`,
  `a-policy-pins-its-trust-domain-by-its-first-entry@ef5317f04584`).
  One failing event refuses the whole read
  (`weir-gives-nothing-from-a-ledger-copy-whose-events-do-not-fold@ff4442467cd2`).
- Each question asked at an entry past the head answers behind, and the
  read guesses nothing (`a-gate-check-fails-what-it-cannot-read@8591711fbf84`).
- An act's key is judged where its store's head entered the ledger
  (`an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation@efe950d61624`,
  `each-store-writes-its-signed-head-into-the-ledger@5798e98d8d10`,
  `each-account-has-one-ledger-of-its-keys-and-its-stores-heads@f041d4b90d8d`).
- Each part has one owner, which the reader calls
  (`a-capability-is-built-once-in-the-context-responsible-for-it@978c1dd5fda6`,
  `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`):
  - weir-tree owns the leaf;
  - weir-resident owns the kept head and its root;
  - weir-sign owns a person's signature;
  - weir-attach owns a host's statement.

**Non-Goals:**

- No change to where the copy lies or which process syncs it, and no
  copy for each host.
- No take of a head from the read. A tool takes a head with
  `take_ledger_head` when it needs a fresher one, and then reads.
- No check of a head's signature, of a store's checkpoint or of a
  store's tree. The ledger keeps each store's head as written.
- No judge of a signer's role. The ledger's object judged the role
  before it wrote the event, and the read counts only events under a
  head.
- No read of drive access, of a local domain's own ledger, or of the
  events beyond `ac3cdcf1`.
- No command line. weir's code names no tool
  (`weirs-code-names-no-tool-of-the-family-and-no-source@3e9d1926a474`,
  `weirs-test-code-names-no-tool-either@eefaa714b65f`).
- No change to timber, sluice or the cloud.

## Decisions

### 1. One read, bounded by the last head taken

`weir_ledger::Ledger::read(copy: &OpenStore, words: &Words) -> Result<Ledger, Unread>`
is the one read. `Words::new(head: HeadWords, calls: CallLabels)` holds
two things that weir names neither of
(`weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller@e0594a4578d6`):

- the words of the cloud's heads, which give the kept head's origin;
- the calls' first word, which a host's statement begins with.

The read takes these steps, each answer of a later step resting on the
earlier:

1. A copy whose backend is `Backend::None` is refused with
   `Unread::NoBackend { store }`.
2. It reads the copy's events under its last head taken, through
   weir-resident (decision 2):
   - no head taken refuses with `Unread::NoHead { store }`, whose words
     say that the copy is behind and has taken no head;
   - weir-resident's failure refuses with `Unread::Head(HeadError)`.
3. It walks the events in the log's order, number 1 to n:
   - An event whose name is not in the generated list ends the walk
     just before it (decision 4).
   - Any other event is read through its version's check, the generated
     `Event::read`, and classed (decision 5).
   - A team event goes to the team fold, as `Teams::fold` folds it
     today.
   - A key event goes to the key fold (decision 6).
   - A head event goes to the heads (decision 8).
   - The first fault of any kind refuses the whole read with
     `Unread::Entry { number, event, why }`.
4. It answers from the folds (decisions 7 and 8).

`Ledger` holds the head taken, the stop where there is one, the
domain's digest, the teams, the keys and the heads. It keeps nothing
after the call, and opens or writes nothing
(`the-residents-skeleton-is-the-one-weir-crate-that-keeps-state@378624c881e2`,
`no-crate-keeps-state-or-outlives-its-call@b1554fa01d59`).

- `Teams::read` is removed. `Ledger::teams()` gives the `Teams` of the
  team events that the read counts, and `Teams::fold` stays as the pure
  fold. So no path reads a team past the head, and a fault in any event
  refuses the teams too.
- Not taken: the teams read from the whole log, beside keys read under
  the head. Two boundaries in one read would let a team event that no
  head proves count where a key event cannot.
- Not taken: LiveStore's upstream head as the boundary, the brief's
  "confirmed head". The object's sync proves no event to the host. A
  head that the copy's events produce does
  (`a-host-takes-a-ledger-head-only-when-it-extends-the-last-it-took@1c316b47995e`,
  design's ruling 1).

### 2. weir-resident gives the head taken and the events under it

`ledger_head.rs` gains two public reads, beside the take:

- `OpenStore::ledger_head(&self, words: &HeadWords) -> Result<Option<LedgerHead>, HeadError>`
  reads the kept head as the take reads it, through `kept_head` at the
  copy's origin, `<domain>/Ledger/<store id>`. A store that is not a
  ledger copy whose backend is the cloud's object is refused with
  `HeadError::NotALedgerCopy`.
- `OpenStore::under_ledger_head(&self, words: &HeadWords) -> Result<Option<UnderHead>, HeadError>`
  answers `UnderHead { head: LedgerHead, events: Vec<weir_tree::Event> }`:
  - It reads the kept head, then `synced_events(head.size())`.
  - It holds the events to the head: their count must be the head's
    size, and their root at that size, through the judge's `roots_of`,
    must be the head's root.
  - It refuses otherwise with a new `HeadError::Unproduced { store, head, root }`,
    naming the head and the root that the events give, or that they
    are too few.

This root is the inclusion proof of every event under the head at once.
The tree that the host computes at the head's size has the head's
signed root, so each event's path in it verifies
(`a-key-event-counts-only-with-its-domains-proof@6f92d06faf1e`). The
take made the same check, and the read makes it again because the
copy's folder is read anew. weir-ledger calls `under_ledger_head` alone.

- Not taken: the root check in weir-ledger. The judge's roots and the
  kept head live in weir-resident, and a second computation of the root
  would be a second owner.
- Not taken: `synced_events` made public with its own spec requirement.
  No tool needs the copy's events past the head.
- Not taken: each event's inclusion proof through `weir_tree`. It is the
  same proof, n times over.

### 3. Each answer names the head, and an entry past it is behind

Each answer about keys or heads is an `Answer<T> { value: T, head: HeadAt, stale: Option<Stop> }`.
A question that names an entry takes an `At`:

- `At::Entry(e)` with `e` from 1 to n, the head's size, is answered
  from the entries before `e`.
- `At::Entry(e)` with `e` past n answers
  `Err(Behind { asked: e, head: HeadAt })`, naming both.
- `At::Head` answers from every entry that the read counts.

`Ledger::head()` and `Ledger::stop()` name the boundary of the teams
too, since the teams' answers keep their form.

### 4. The read stops just before an event that the definition lacks

The pinned set marks no event skippable, and no answer of the calls
carries the cloud's spoken list. So the read meets every unknown event
as critical
(`each-event-is-critical-unless-its-schema-marks-it-skippable@1784b1d74f9f`:
"A reader that cannot learn an unknown event's flag meets it as
critical").

At the first such event, entry k, the walk ends:

- `Stop { number: k, event }` names the event.
- Every fold holds entries 1 to k−1.
- An answer at `At::Entry(e)` with `e` at most k needs nothing at or
  past k, and is exact.
- An answer at an entry past k, or at the head, carries the stop as
  `stale`.
- The teams' answers are as of k−1, and `Ledger::stop()` names the
  stop.

The read never records an answer from the unknown event. The cloud's
six newer events reach weir only through a new pinned set (design's
ruling 2).

- Not taken: an unknown event read as a fault that refuses the copy.
  The claim serves the tables as of the entry before.
- Not taken: skipping an unknown event with a warning. The set marks
  none as skippable.

### 5. Four classes of the ledger's events

`EVENTS` becomes `[(&str, Class); 25]` with
`Class::{Team, Key, Head, Nothing}`, in the generated list's order.
`the_readers_classes_of_events` in `tests/teams.rs` holds it to that list
(`a-reader-names-each-event-by-its-stores-generated-definition@0f28ed886071`).

| Class | Events |
|---|---|
| Key | `v1.FirstKeyRegistered`, `v1.MemberKeyRegistered`, `v1.MemberKeyRevoked`, `v1.HostKeyRegistered`, `v1.HostKeyRevoked`, `v2.MachineKeyRegistered`, `v2.MachineKeyRevoked`, `v3.HostKeyRegistered` |
| Head | `v1.HeadWritten`, `v1.HourlyHeadWritten` |
| Team | the five team events of version 3 |
| Nothing | `v1.DriveStarted`, `v1.FirstRoleRegistered`, `v1.RoleGranted`, `v1.RoleRemoved`, `v2.LocalDomainMade`, `v2.LocalOwnerKeyRegistered`, `v2.LocalOwnerKeyRevoked`, `v3.DriveAccessGranted`, `v3.DriveAccessRemoved`, `v3.LocalDomainJoined` |

A local owner's key events and a local domain's join carry nothing,
since a local domain's ledger is kept whole beside the account's
(`a-hosts-ledger-joins-once-and-is-kept-whole-and-frozen@140ba14943e6`).
Each event of every class passes its version's check. `change_of`
becomes a match over every generated variant with no wildcard, which
answers the class's step, so a new event fails the build until it is
classed.

### 6. The key fold checks each key event again

A principal is `Member(String)`, `Machine(String)` or `Host(String)`,
by the id, the name or the id that its events give. Keys are compared
by `ssh_key::PublicKey`'s key data, read from the OpenSSH line, never
by the comment. A key line that does not read is a fault.

The fold keeps, for each principal:

- its chain: the digest of its last key event;
- each key it was ever registered, with the registration's entry, a
  passkey's credential and the revocation's entry.

It also keeps every key that the ledger ever held, with its holder. An
event's digest is `sha256:` and the lowercase hex of
`weir_tree::leaf(event)`. The domain's digest is entry 1's digest.

The checks, each a `Fault` that refuses the read at the event:

- **Its chain.**
  - A first event: `v1.FirstKeyRegistered`, or a `v2.MachineKeyRegistered`
    or a host registration with no `previous`. It names a principal
    that has no key event.
  - Every other key event's `previous` is its principal's last digest.
  - Faults: `Fault::Chain { principal, named, last }`.
- **No key twice.** A registration of a key that the ledger held for any
  principal is `Fault::HeldAlready { key, holder }`. The one exception
  is a `v3.HostKeyRegistered` of the key that stands for its host from
  a `v1.HostKeyRegistered`. It signs that registration: the key keeps
  its first entry, and the event joins the host's chain.
- **What a revocation names.** A revocation of a key that does not
  stand for its principal before its entry is `Fault::NotHeld { key }`.
- **The machine's head.** In a machine event, `size` must come before
  the event's entry, and `head` must be entry `size`'s digest. Faults:
  `Fault::MachineHead { size, head }`.
- **Each signature.** Each signature is checked over its message
  (below) in the namespace `timber-key`, with `weir_sign::verify`. The
  key that a signature carries, read with `weir_sign::signing_key`,
  must be one that stands for the signer before the event's entry.
  The signature is then verified under that standing key, so the
  signer is named from a key that stands for them and verifies
  (`who-signed-is-read-from-the-key@b2256fbe7d64`). Faults:
  `Fault::Signature { part, signer, why }`, `part` being `signature`
  or `possession`.
  - A `v1.MemberKeyRegistered`'s `signature` is the member's, and its
    `possession` verifies under its new key.
  - A `v1.MemberKeyRevoked`'s and each machine event's signature is
    `by`'s.
  - A `v1.HostKeyRevoked` by a member carries that member's signature,
    and one with none is `Fault::Unsigned`. One by `test-drives:<id>`
    is a reset's and carries none.
  - `v1.FirstKeyRegistered` and `v1.HostKeyRegistered` carry no
    signature: the sign-in and the attach code are their proofs.
- **A host's signed registration.** A `v3.HostKeyRegistered`'s `signed`
  is checked with weir-attach's `check_statement` (decision 10). It
  uses the event's own key and the calls' first word that the tool
  gives. A failure is `Fault::Statement { why }`.

The messages, each line ending in `\n`, as the schema descriptions list
them:

| Event | Lines |
|---|---|
| `v1.MemberKeyRegistered` `signature` | `timber-key/1`, `registered`, domain, member, key, credential or empty, previous |
| `v1.MemberKeyRegistered` `possession` | `timber-key/1`, `holds`, member, key |
| `v1.MemberKeyRevoked` | `timber-key/1`, `revoked`, domain, member, key, previous, by |
| `v2.MachineKeyRegistered` | `timber-key/1`, `machine-registered`, domain, machine, key, kms or empty, previous or empty, size, head, by |
| `v2.MachineKeyRevoked` | `timber-key/1`, `machine-revoked`, domain, machine, key, previous, size, head, by |
| `v1.HostKeyRevoked` | `timber-key/1`, `host-revoked`, domain, host, key, previous, by |

`timber-key` and `timber-key/1` are the ledger's own words, which its
schema fixes, and neither is a word that the names test rules out. The
fold reads no signer's role.

- Not taken: a signer named from the key that its sshsig carries. Any
  key makes a signature that verifies against itself.
- Not taken: the `v1`-then-`v3` registration of one host key refused as
  a key registered twice. The schema names that sequence, and the
  cloud's examples write it.

### 7. The key answers

- `Ledger::domain() -> &str`, the domain's digest.
- `Ledger::id(&Principal) -> Option<String>`, the digest of the
  principal's first key event.
- `Ledger::keys(&Principal, At) -> Result<Answer<Vec<StandingKey>>, Behind>`.
  It gives each key registered before the entry and not revoked before
  it. `StandingKey { key, registered, credential }`.
- `Ledger::holder(&PublicKey, At) -> Result<Answer<Option<Held>>, Behind>`.
  It gives the one principal that the key was registered for before the
  entry, and the revocation where one comes before it.
  `Held { principal, registered, revoked }`.

The standing answers rest on one pure fold of key steps, each a
registration or a revocation of a key for a principal at an entry,
after the order checks of decision 6. One property test generates any
sequence of steps that the fold takes, and holds `keys` and `holder` at
every entry to the rule. A key stands exactly where its registration
comes before the entry and no revocation of it does
(`a-rule-over-every-input-is-one-property-test@e907c4f925b9`). The
signature checks run before the steps, so the property test needs no
signatures.

### 8. Store heads and an act's standing

Each head event under the head is a `StoreHead`:

- its entry, its store, its drive and its host (a `v1.HeadWritten`
  names one, a `v1.HourlyHeadWritten` none);
- its size, its root and its checkpoint, as written.

There is no check of a checkpoint or of a store's tree.

- `Ledger::holding(&Act) -> Answer<Option<StoreHead>>`, with
  `Act { store, drive, host, number }`, gives the first head of that
  store and drive with a size of at least `number`. For the drive
  `local`, it gives only a `v1.HeadWritten` of `host`.
- `Ledger::counts(&PublicKey, &Principal, &Act) -> Answer<Counted>`
  gives one of four answers:
  - `Counted::ForGood { entry }`, `Counted::Revoked { entry }` or
    `Counted::NeverHeld`, judged at the holding head's entry E, from
    the key steps before E;
  - with no head that holds the act, `Counted::HostOnly` where the key
    stands for the principal at the head, `Revoked` where its
    revocation comes under the head, and `NeverHeld` otherwise.

A registration for the principal that comes after E is `NeverHeld`.
The head that held the act entered the ledger before the key, so the
act never counts. Behind and refused come from the read itself.

### 9. weir-sign's software keys behind the feature `soft`

`src/tests/soft.rs` moves to `src/soft.rs`, item for item, as
`pub mod soft` under `#[cfg(feature = "soft")]`:

- The feature `soft` takes `ed25519-dalek` as an optional dependency.
  The module's other crates, `base64`, `sha2`, `ssh-key` and `p256`,
  are dependencies already.
- weir-sign's own tests take the module from there. The project `sign`
  runs its `lint`, `typecheck`, `test` and `test-files` with
  `--all-features`, as the project `resident` runs its own, so that each
  check builds the module.
- weir-ledger's tests take weir-sign with `features = ["soft"]` in its
  dev-dependencies alone.
- A test of the module holds `person-signature`'s new scenario.

- Not taken: a second software signer in weir-ledger's tests. It would
  be a second copy of OpenSSH's signature format.

### 10. weir-attach checks a host's statement

`statement.rs` gains `pub fn check_statement(labels: &CallLabels, key: &[u8; 32], statement: &Statement, signature: &str) -> Result<(), StatementRefused>`.

`Statement` is one of three, in the forms of the published `signed`:

- `Attach { origin, digest }`;
- `Connect { origin, time, nonce }`;
- `Sync { origin, time, nonce, store }`.

The check:

- rebuilds the context with the same `context` that the signing calls
  use: the attach's origin, digest and key, the connect's origin, key,
  time and nonce, and the sync's fields with its store after them;
- decodes the nonce, 16 bytes, and the signature, 64 bytes, from
  base64url with no padding;
- verifies under the key with `ed25519-dalek`'s strict verify.

A field of no form, or a NUL byte in one, is refused, naming the field,
and a signature that does not verify is refused. `CallLabels` and the
new names are exported. The forming and the checking share one
`context`, so one owner holds the statement's form.

### 11. The kit serves the fake cloud

`src/tests/object.rs` moves to `src/kit/cloud.rs` as `kit::Cloud`,
under the feature `kit`, item for item:

- `pub` in place of `pub(crate)`, each with its doc;
- `SEED`, `OTHER_SEED`, `DOMAIN`, `head_note` and `signed` with it.

Its dependencies, `signed_note`, `ed25519-dalek` and `base64`, become
optional dependencies that the feature `kit` takes. Its other crates
are dependencies already.

It gains two calls:

- `Cloud::write(&self, name, args)` appends an event of the object's
  own, its client and session fixed words of the fake, after its head.
  It sends the event to each live pull, as the cloud's Ledger object
  writes the events that no client pushes
  (`an-event-a-method-writes-comes-from-no-client-push@ab949890553d`).
- `Cloud::attached(&self, folder: &Path, account: &str) -> Attached`
  writes a `host.toml` in `folder` that attaches the host to `account`
  at the fake's origin, with a source of tokens that the fake takes, as
  `tests/ledger_head.rs`'s `copy` does today.

weir-resident's own tests take `kit::Cloud` in place of
`tests::object::Object`. The kit's tests hold the new scenario
(`weir-residents-kit-makes-a-unit-test-the-easy-test@370ebe06a494`,
`no-credential-in-the-repository@a349a974ad13`: the seeds sign no real
head).

- Not taken: LiveStore's mock sync backend, as the brief suggested. A
  copy that takes a head needs the key's address and the snapshot ask
  at its origin, which the fake already answers.

### 12. weir-ledger's tests

The tests open each copy through `weir_ledger::opening`, attached with
`Cloud::attached`, on their own runtime. Each test:

1. writes its events with `Cloud::write`;
2. waits until the copy holds them;
3. takes the head with `take_ledger_head` and the words `example.dev`
   and `example`;
4. reads with `Ledger::read`, with the calls' first word `example`.

- `tests/read.rs` moves onto the fake, and gains the new teams
  scenarios.
- `tests/teams.rs` keeps its pure fold tests and its property test.
- New `tests/keys.rs`, `tests/heads.rs` and `tests/stop.rs` hold
  `ledger-read`, `ledger-keys` and `ledger-store-heads`.
- `tests/examples.rs` builds each message of the schema's examples.
  Each takes its domain from the `$comment` of its version's shared
  definitions, `sha256:b79633…` or `sha256:7d790f…`, and verifies under
  the carried key.
- Chains that need more keys sign in `timber-key` with weir-sign's soft
  keys.
- A `v3.HostKeyRegistered` signs with RFC 8032's first test key under
  the word `example`.
- No test names a tool: the store of an act is `notes`, and the account
  is `acct-1`.

## Risks / Trade-offs

- [A copy reads only as far as its last take] A tool that never takes
  a head reads nothing. → Each answer names the head, and a tool takes
  a head when it needs a fresher answer. The take is the one path to a
  head.
- [The root is computed at each read] The cost is linear in the
  ledger's size. → The ledger grows by key events and heads, and the
  take already computes the same root.
- [A production ledger may hold an unsigned member removal written
  before the cloud signed removals] The read would refuse every copy of
  that account. → The schema says that a member's removal carries the
  signature, and the read follows the schema. A refusal names the
  entry, so the account's case is seen, not hidden.
- [The cloud's six newer v3 events] A ledger that holds one stops the
  read before it, marked stale, until a new pinned set → design's
  ruling 2. The stop names the event.
- [`timber-key` names a tool's word] The names test rules out the
  family's listed names as whole words, and `timber-key` is the
  ledger's namespace, which its schema fixes. → The test keeps passing,
  and `RULED_OUT` is unchanged.
- [**BREAKING** `Teams::read` is removed] timber and sluice, which do
  not take this revision yet, call `Ledger::read` when they move to the
  release, as the brief's dependants section gives.
