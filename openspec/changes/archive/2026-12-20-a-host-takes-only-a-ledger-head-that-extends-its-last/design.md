# Design

## Context

See proposal.md for why. The bolt's head, `c666cb51`, pins
`boomdrivedev/schemas` at `ac3cdcf1`, which holds `calls/sync` version
1, stable: `SnapshotAnswer` and `LedgerSnapshot`, and no request body.
weir reads no part of `calls/sync` yet, asks no snapshot and checks no
head.

The cloud, at boomdrive-cloud's main `118720c8`:

- answers a store's snapshot at `GET /sync/snapshot?storeId=<id>`, at the
  host's sync door, on the store's sync token, `Authorization: Bearer
  bds1.<secret>`. It answers `SnapshotAnswer` as JSON, and 404 or 401
  with no body for a store it does not speak or another credential;
- signs each head as a C2SP checkpoint in a C2SP signed note, with an
  Ed25519 key whose key name is the checkpoint's origin,
  `boomdrive.dev/<objectClass>/<store id>`. An account's ledger's class
  is `Ledger`, so its origin is `boomdrive.dev/Ledger/ledger_<account>`.
  The key id is the first four bytes of the SHA-256 of the origin, a
  newline, the byte 1 and the public key (`keyIdOf`);
- serves its one tree-head key at
  `GET /.well-known/boomdrive/tree-head-key`: 200, `text/plain`, one
  line, the base64 of the byte 1 and the 32-byte public key, the third
  field of a C2SP verifier key. The unit that serves it,
  `the-cloud-serves-its-tree-head-key`, is planned, and the tests' fake
  cloud stands in for it (design's ruling, item 1).

The tree exists twice outside weir. timber-verify's `src/export.rs`, at
timber's main `e6edd1cd9`, holds the tree and checkpoint code on
`tlog_tiles =0.2.0` and `signed_note =0.2.0`: lines 1 to 676 (the
document, the event, the hash, the leaf, the chain with its right edge,
the head key, the head's read and check, the consistency and inclusion
proofs, and `proved`) and their tests, lines 1166 to 1917. The rest of
the file reads timber's own steps and the export, and stays in timber.
Boom's `crates/judge/src/tree.rs`, at Boom's main `c3f2f763`, holds a
leaf of its own, with the test `the_claims_example_leaf` of the claim's
example.

A host's copy of the ledger holds every event from the ledger's first
(`compaction-moves-old-events-to-the-archive@fdf9ec45ac30`, item 5), and
weir opens every store with no snapshot
(`tool-stores`, "A host keeps every event of its store and takes no
snapshot's tables"). LiveStore's event log holds each event's number,
parent, name, arguments, client id and session id, and the leader's sync
state holds the head of the object's events that the copy holds. Each
event past that head is the host's own and waits to go.

weir's code and tests name no tool of the family: the word `boomdrive`,
in any case, as a whole word, is ruled out
(`weirs-code-names-no-tool-of-the-family-and-no-source@3e9d1926a474`,
`weirs-test-code-names-no-tool-either@eefaa714b65f`). The cloud's origin
domain, its key's address and timber-verify's moved fixtures `flume_d1`,
`FlumeStore` and the cloud's vector origin hold such words.

## Goals / Non-Goals

**Goals:**

- One tree of a store's log in weir, which weir-resident and, in units of
  their own, timber and Boom take, with no second copy of it
  (`a-capability-is-built-once-in-the-context-responsible-for-it@978c1dd5fda6`,
  `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`).
- A host takes a ledger head as
  `a-host-takes-a-ledger-head-only-when-it-extends-the-last-it-took@1c316b47995e`
  and `a-hosts-snapshot-ask-cuts-its-account-ledger@8a56cea46103`, item 8,
  give it, with each head's signature checked
  (`each-stores-log-is-proved-by-a-hash-tree@2f243ef0d07d`).
- A refused head is named to the tool that asked and in the copy's
  health, so a person sees it
  (`a-refused-push-waits-on-its-copy-and-is-shown@5c931fec158d`, which the
  health already follows for a push).

**Non-Goals:**

- No change to timber, Boom or the cloud. timber-verify and Boom's judge
  keep their own tree until their units take `weir-tree`.
- No tool calls the take in this change, and weir asks no head on a
  schedule of its own.
- weir reads no `LedgerSnapshot`: a host never starts its copy from a
  snapshot.
- No inclusion proof of a key event from the take
  (`a-key-event-counts-only-with-its-domains-proof@6f92d06faf1e`); the
  crate gives what such a proof needs, and a later change builds it.
- No check across hosts: a cloud that shows two hosts two ledgers passes
  each host's check (`the-chain-head-is-anchored-in-a-public-log@f6b0d21c480a`).

## Decisions

### 1. `weir-tree` holds the tree, moved from timber-verify as it is

A new crate, `crates/weir-tree`, project `tree`, holds lines 1 to 676 of
timber-verify's `export.rs` and their tests, lines 1166 to 1917, in its
`src/lib.rs` and `src/tests/`, with the same items, bodies and test
names. The changes are only those that weir's rules force:

- `timber_seams::Digest::of(..).hex()`, the arguments' hash, becomes the
  crate's own lowercase hex SHA-256, on the workspace's `sha2`.
- `Document::origin` takes the domain from its caller,
  `origin(&self, domain: &str)`, and `proved` takes it too, beside the
  keys (decision 2).
- `leaf` hashes a new `leaf_data`, the RFC 8785 object of the six
  members, as Boom's judge does, so Boom's `the_claims_example_leaf`
  runs against the crate's `Event` as written, holding both the object's
  text and the leaf
  (`a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments@de1d4c36d8d4`).
- `HeadKey` also reads the served line, the base64 of the byte 1 and 32
  bytes (`HeadKey::served`), beside `HeadKey::parse`, the trusted root's
  32 bytes.
- The fixtures that name a tool take a neutral name: `flume_d1` and
  `FlumeStore` become `notes_d1` and `NotesStore`, and the tests' origins
  take the domain `example.dev`. The comments that cite boomdrive-cloud's
  tests cite "the cloud's test" of the same file.
- `head_verifier_key_is_the_clouds_vector` keeps the cloud's local
  vector, its seed and its key, and holds the verifier key under the
  tests' origin to the origin, the key id that SHA-256 gives by the
  formula, and the served line. The cloud's origin names a tool, so the
  test does not hold the vector's key id `e9bb61a6`; the signed note
  reference test holds the key id's formula against Go's sumdb example,
  `c74f20a3`.

The crate keeps the exact pins of timber: `tlog_tiles =0.2.0`,
`signed_note =0.2.0`, and `serde_json_canonicalizer 0.4`. It reads no
file, clock, network or random source, and its task `build-wasm` builds
it for wasm32-unknown-unknown, where timber's page module and Boom's
judge run the tree; `drive-id:build-wasm` is its pattern. A names test
reads every file of the crate but itself.

- Not taken: a new tree in weir beside the two. It is the third copy that
  `a-capability-is-built-once-in-the-context-responsible-for-it` rules
  out.
- Not taken: Boom's tree, on hex strings, as the base. timber-verify's
  holds the checkpoint checks and the proofs that the take needs.
- Not taken: the tree inside weir-resident. timber's page and Boom's
  judge build for WebAssembly and keep no store.

### 2. The caller gives the words of the cloud's heads

The domain of each head's origin, `boomdrive.dev`, and the word of the
key's address, `boomdrive`, name the family's distribution. weir takes
both from its caller, as it takes the calls' first word and scheme
(`weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller@e0594a4578d6`).
weir-attach holds them as `HeadWords::new(domain, word)`, checked before
any call: the domain non-empty with no `/`, `+`, space or control
character, as a key name allows; the word lowercase letters, digits and
`-`, starting with a letter. Each tool passes the same two words, beside
its own words of the calls. The tests pass `example.dev` and `example`.

- Not taken: a new version of the names rule that allows the two words.
  The person declined that for the calls' words in
  `weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller`.
- Not taken: one word, with the domain formed as `<word>.dev`. The domain
  and the address are two words of the cloud's, and weir would spell a
  rule of the cloud's.

### 3. weir-attach reads the key and asks the snapshot

Two calls join weir-attach, each at the cloud's origin that its caller
gives, each try at `TRY_FOR` and the caller's halt, under the sync token
call's policy, reading the answer to 64 KiB
(`weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy`,
`no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit`,
`every-call-to-a-remote-runs-under-one-retry-policy`):

- `tree_head_key(origin, &HeadWords, halt)`:
  `GET <origin>/.well-known/<word>/tree-head-key` with no credential. A
  200 answer of type `text/plain` whose body is one line, with or without
  its newline, gives `weir_tree::HeadKey::served(line)`; any other 200
  fails as unreadable, naming why.
- `snapshot(origin, &SyncToken, halt)`:
  `GET <origin>/sync/snapshot?storeId=<id>`, the token's store,
  URL-encoded, with `Authorization: Bearer <token>`, as the file calls
  send a sync token. A 200 answer is held to `v1.SnapshotAnswer` through
  the generated check, and its store to the token's.

Both try again after 429, 502, 503 and 504, and after a try that reached
no cloud; any other status ends the call at once, naming the status, as
weir-attach reads a status whose body is no refusal. `Call` gains
`TreeHeadKey` and `Snapshot`, whose words name each call; neither is a
`/host/v4/` path, so each forms its own. No error or debug form holds
the token (`no-record-of-weirs-holds-a-secret`).

The bodies are `crates/weir-attach/src/sync_bodies/`, which
`weir schema gen "$WEIR_PUBLISHED_SCHEMAS/calls/sync" --calls --rust
crates/weir-attach/src/sync_bodies` writes: tried in a scratch folder
while this change was written, it wrote `mod.rs` and `v1.rs` with
`v1.LedgerSnapshot` and `v1.SnapshotAnswer`. A test holds the folder to
the generator's output, another holds version 1 to the copy's stable
marks, and the crate's names test passes over the folder as it passes
over `src/bodies`, since its examples are the cloud's words
(`weirs-code-names-no-tool-of-the-family-and-no-source@3e9d1926a474`).

- Not taken: the calls in weir-resident. weir-attach holds every call to
  the cloud but the socket, with its client, its TLS and its policy.

### 4. weir-resident takes the ledger copy's head

`OpenStore::take_ledger_head(&self, words: &HeadWords, within: Duration)`
takes the head of an open ledger copy, the store `ledger` whose backend
is the cloud's object, through `host.toml` or a sync of the tool's own.
Any other store is refused with no request. The take:

1. reads the kept last head (decision 5);
2. reads the key at the copy's origin, and asks the snapshot on a token
   from the copy's own source of sync tokens, by the same rule as each
   upgrade, so a held token that is not due is used again
   (`a-sync-token-is-renewed-five-minutes-before-its-end`); its calls end
   at the store's shut;
3. with no snapshot, takes nothing;
4. checks the head before the copy: its checkpoint's origin is
   `<domain>/Ledger/<store id>`, read through `weir_tree::read_head` with
   the key served, which verifies the note under the verifier that weir
   makes from that origin and the key, and refuses another origin; and
   its size is the snapshot's event. A head that fails is not taken, and
   the take fails, naming why. There is no other path to a head and no
   switch that skips the check (design's ruling, item 1);
5. waits, within `within`, until the leader holds the object's events up
   to the larger of n and m, n the new head's size and m the last head's,
   as `caught_up` waits on the leader's state;
6. reads the copy's events up to the leader's upstream head, in the log's
   order, with no client-only event and none past that head, each as a
   `weir_tree::Event` of its number, parent, name, arguments, client id
   and session id;
7. judges the head (decision 6), and keeps a head taken (decision 5) or
   keeps a refusal in the health (decision 7).

The ledger's class, `Ledger`, is a constant of weir-resident beside
`LEDGER`, the cloud's class of an account's ledger, as the published
`SnapshotAnswer`'s example names it. The take checks the last head's
size and root against the copy, and not its signature again: it was
checked when it was taken, and a key the cloud serves later would
otherwise refuse every head that the copy still produces.

The answer is a taken head with the head before it, the last head kept
with the head answered, or no snapshot; or a failure: refused, with both
heads (decision 7); behind, naming the events held and needed; not
checked, naming why; a call's error; a kept head that does not read or
cannot be written, naming its file; not a ledger copy; or shut.

- Not taken: the take in weir-ledger. The take keeps the last head, and
  weir-resident is the one weir crate that keeps state
  (`the-residents-skeleton-is-the-one-weir-crate-that-keeps-state@378624c881e2`,
  `no-crate-keeps-state-or-outlives-its-call@b1554fa01d59`).
- Not taken: a take at each pull, or on a timer. A tool asks when it
  needs a head, and each ask cuts the ledger
  (`a-hosts-snapshot-ask-cuts-its-account-ledger@8a56cea46103`).
- Not taken: the key kept between takes. It is read at each take, over
  the connection that the host syncs by, and the crate keeps nothing of
  it.

### 5. The last head lies in the copy's folder as the cloud signed it

The file `ledger-head` in the copy's folder holds the last head taken,
its signed note byte for byte. weir writes it whole, to `ledger-head.new`
beside it, renamed into place, as the client id is kept. A missing file
is no head yet; a file that does not read as a note and a checkpoint of
the copy's origin fails the take, naming the file, and is never read as
no head. The store's one leader is the one writer
(`tool-stores`, "One leader holds a store"). The file is the cloud's
note, not a record that weir spells, so it carries no `format:` line, as
`client-id` holds LiveStore's id
(`every-record-names-its-format-and-major@ee7b4c0dedc1`).

- Not taken: a `weir-ledger-head/1` record around the note. It adds a
  form of weir's own around bytes that the cloud signs and that are read
  whole.
- Not taken: the head in a table of the copy. The copy keeps no table of
  the ledger's, and its tables are rebuilt from its log.

### 6. The judge is one pure function, held by one property test

The judge takes the copy's synced events, the last head's size and root
or none, and the new head's, and answers: taken, where the root of the
first n events is the new head's, the root of the first m the last
head's, and n is greater than m, or where there is no last head and the
root at n matches; kept, where both match and n is m or less; and
refused otherwise, naming which root the events do not produce. It
computes the roots with `weir_tree::chain_of`, never a tree of its own.
One property test generates logs, a last head or none, and a new head,
each over the log or over a log with one event changed, at any size up to
the log's, and holds the judge to this rule
(`a-rule-over-every-input-is-one-property-test`). The take's tests
through the fake cloud show each answer once.

### 7. A refused head is named in the take's answer and the health

A refusal names the store, the new head's size and root, the last head's
where there is one, and which root the copy's events do not produce.
`CloudSync` gains `head_refusal`, which the health's memory keeps with
the time on the store's clock: a later refusal replaces it, a head taken
drops it, and nothing else does while the store is open. A store that is
not a ledger copy never holds one. The heads are public, so the refusal
holds no secret.

- Not taken: a file of refusals in the copy's folder. While the cloud
  answers the head, each take refuses it again, so a new opening shows it
  at its first take.
- Not taken: the refusal in the answer alone. A tool that drops the
  answer would leave no report
  (`a-host-takes-a-ledger-head-only-when-it-extends-the-last-it-took`,
  "a refused head that no report names").

### 8. The tests' fake cloud answers the key and the snapshot

weir-resident's fake object, `src/tests/object.rs`, which speaks
LiveStore's sync, also answers plain `GET`s at its origin: the key's
address with the line of a test seed's key, and the snapshot ask with a
head that the test seed signs over the object's log at its size, under
`example.dev/Ledger/<store id>`, through `weir-tree`. The test sets the
answers that each scenario needs: another key, another origin, a size
that is not the event, a changed event, an older head, no snapshot, or a
status. weir-attach's Worker stand-in answers its own calls' tests. No
test reaches the network.

### 9. The workspace takes the crate

`Cargo.toml` lists `crates/weir-tree` among its members and in its list
of crates, and takes `tlog_tiles`, `signed_note` and
`serde_json_canonicalizer` with their reasons. `.moon/workspace.yml`
names the project `tree`, whose tasks are `format`, `lint`, `typecheck`,
`test`, `test-files` and `build-wasm`, each with its layer and inputs
(`each-part-is-a-moon-project`, `one-task-per-check`). The projects
`attach`, `resident` and `ledger` add `/crates/weir-tree/**/*` to their
inputs. `CLAUDE.md`'s `check-fast` row, `.moon/workspace.yml`'s comment
and `rust-toolchain.toml`'s comment name `tree:build-wasm` beside
`drive-id:build-wasm`. Each new license, BSD-3-Clause for `tlog_tiles`
and `signed_note`, MIT for `serde_json_canonicalizer`, is on
`deny.toml`'s list (`a-tools-dependencies-leave-its-license-free`).

## Risks / Trade-offs

- [The cloud's key address is not served yet] → The take fails at the
  key's read against a live cloud, naming the call and its status, and
  takes no head, until `the-cloud-serves-its-tree-head-key` lands. No
  tool calls the take in this change.
- [The key is trusted on the connection that the host syncs by] → A
  cloud that serves another key and signs with it passes the signature
  check. The copy's own events still bind each head, and the check across
  hosts is the public log's (`the-chain-head-is-anchored-in-a-public-log`).
- [`signed_note` and `tlog_tiles` are young, pinned exactly] → timber
  pins the same releases, so the family holds one copy, and
  `tree:build-wasm` fails a release that stops building for WebAssembly.
- [The moved vector test no longer holds the cloud's key id] → The key id
  formula is held against Go's sumdb example, and the cloud's key bytes
  against its local vector.
- [A copy that never catches up] → The take ends at the tool's bound,
  naming the events held and needed, and takes and refuses nothing.
- [Each take cuts the ledger where it took an event] → A tool asks only
  when it needs a head; the cost is the cloud's, as
  `a-hosts-snapshot-ask-cuts-its-account-ledger` gives it.
