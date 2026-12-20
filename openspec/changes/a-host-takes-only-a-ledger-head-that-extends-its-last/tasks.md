# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. Each task names the tests that hold its
scenarios; a project's `test-files` task passes what follows `--` to
`cargo test -p <crate>`, so `-- <path>` runs the tests whose path holds
it, and each task leaves its crate and all its tests building. Each doc
comment says its point or names the claims it rests on, by the names
that design.md gives (`a-code-comment-says-its-point-or-names-a-claim`).
No code, doc or test of weir names a tool of the family: a test's
Account is `acct-1`, its cloud's origin a local server's, the domain of
its heads `example.dev` and the word of its key's address `example`
(`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`). The generated folder
`crates/weir-attach/src/sync_bodies/` is written only by
`weir schema gen`, never by hand. The moved code is timber-verify's
`crates/timber-verify/src/export.rs` at timber's main `e6edd1cd9`, read
with `git --git-dir=<timber's repository> show e6edd1cd9:crates/timber-verify/src/export.rs`;
Boom's test is `the_claims_example_leaf` of `crates/judge/src/tree.rs`
at Boom's main `c3f2f763`. Neither repository is changed.

## 1. The crate weir-tree

- [x] 1.1 `crates/weir-tree` is a crate and a moon project (design 1, 9):
  `Cargo.toml` lists it in `members` and in its list of crates, and
  takes `tlog_tiles = "=0.2.0"`, `signed_note = "=0.2.0"` and
  `serde_json_canonicalizer = "0.4"` among the workspace's dependencies,
  each with its reason; the crate's `Cargo.toml` takes them, `sha2`,
  `base64`, `ed25519-dalek`, `serde` and `serde_json` from the workspace,
  with `doctest = false` and the workspace's lints; its `moon.yml` has
  `format`, `lint` and `typecheck` tagged `check-fast` and
  `check-static`, `test` and `build-wasm` tagged `check-fast`, and
  `test-files` with no layer, as `crates/weir-drive-id/moon.yml` has
  them, each declaring its inputs, `/devenv.nix`, `/devenv.lock`,
  `/.prototools` and `/rust-toolchain.toml` among them; and
  `.moon/workspace.yml` names the project `tree`. `src/lib.rs` holds the
  crate's doc and `#![deny(missing_docs)]`. `Cargo.lock` takes the
  crates as `cargo` writes it. True when
  `devenv shell -- moon run tree:typecheck`,
  `devenv shell -- moon run root:lint-toml` and
  `devenv shell -- moon run root:lint-yaml` pass.
- [x] 1.2 `src/lib.rs` holds lines 1 to 676 of the moved `export.rs`,
  item for item, with only design 1's changes: the arguments' hash on
  the workspace's `sha2`, `Document::origin(&self, domain)` and
  `proved(document, domain, keys)`, `leaf_data` with `leaf` its hash,
  `HeadKey::served` beside `HeadKey::parse`, each doc naming the claims
  it rests on and the domain as the caller's, and no word that names a
  tool. True when `devenv shell -- moon run tree:lint` and
  `devenv shell -- moon run tree:build-wasm` pass.
- [x] 1.3 `src/tests/` holds the moved tests, lines 1166 to 1917, with
  design 1's renames (`notes_d1`, `NotesStore`, the domain
  `example.dev`, the cloud's test cited by role) and
  `head_verifier_key_is_the_clouds_vector` as design 1 gives it; Boom's
  `the_claims_example_leaf`, against the crate's `Event` and
  `leaf_data`; and a new `head_key_served_reads_only_its_form`. They
  hold the scenarios of `store-tree`: "The claim's example"
  (`leaf_of_the_claims_example`, `the_claims_example_leaf`), "An event
  with no arguments" (`leaf_of_no_arguments`), "Arguments in another
  order", "A field more" (`leaf_drops_a_field_more`), "A document with
  only a whole log", "A document with a member of no form", "The vectors
  of RFC 9162's tree" (`chain_root_at_each_size_is_rfc_9162s`), "Five
  events in order", "A missing event", "A wrong parent", "A chain from
  the subtrees before it", "A head of a given key", "A head of another
  key", "A head of another store", "A head with no checkpoint", "The
  cloud's key of the local stage", "Text that is no key"
  (`head_verifier_key_is_the_clouds_vector`,
  `head_key_served_reads_only_its_form`), "Signed note's own example",
  "Heads over the events held", "A head after an altered event", "A head
  tied by consistency", "A head with no proof", "A consistency proof
  changed", "Subtrees that no head gives", "An event held alone" and "An
  event at a size with no head", each by its moved test. True when
  `devenv shell -- moon run tree:test-files` passes.
- [x] 1.4 `src/tests/names.rs` reads every file of the crate but itself
  for the family's names, each a whole word in any case, as
  `crates/weir-ledger/src/tests/names.rs` does, and holds "The crate's
  files". True when
  `devenv shell -- moon run tree:test-files -- tests::names` passes.
- [x] 1.5 Each crate that `weir-tree` takes in is under a licence of
  `deny.toml`'s list. True when
  `devenv shell -- moon run root:lint-licenses` passes.
- [x] 1.6 `CLAUDE.md`'s `check-fast` row, `.moon/workspace.yml`'s comment
  and `rust-toolchain.toml`'s comment name weir-tree's build for
  wasm32-unknown-unknown, `tree:build-wasm`, beside weir-drive-id's,
  and its reason: timber's page and Boom's judge run the tree there.
  True when `devenv shell -- moon run root:toolchain` and
  `devenv shell -- moon run root:format` pass.

## 2. weir-attach's words, key and snapshot

- [x] 2.1 `crates/weir-attach/src/sync_bodies/` holds what
  `devenv shell -- sh -c 'cargo run -q -p weir -- schema gen "$WEIR_PUBLISHED_SCHEMAS/calls/sync" --calls --rust crates/weir-attach/src/sync_bodies'`
  writes, and a module `sync_bodies.rs` takes it with a check of a body
  against version 1, as `bodies.rs` does for `calls/host` (design 3).
  `tests/schema.rs` holds "The committed Rust of the sync calls"
  (`the_committed_sync_rust`) and "The sync calls' version is stable"
  (`the_sync_version_is_stable`), and `tests/names.rs` passes over
  `src/sync_bodies` as it passes over `src/bodies`. weir-attach takes
  `weir-tree` by path, with its reason, and the inputs of the projects
  `attach`, `resident` and `ledger` take `/crates/weir-tree/**/*`. True
  when `devenv shell -- moon run attach:test-files -- tests::schema` and
  `devenv shell -- moon run attach:test-files -- tests::names` pass.
- [x] 2.2 `HeadWords::new(domain, word)` takes the words of the cloud's
  heads and checks their form before any call (design 2), exported by
  the crate. `tests/head_key.rs` holds "The words of the tests"
  (`the_words_of_the_tests`) and "A word of no form"
  (`a_word_of_no_form`). True when
  `devenv shell -- moon run attach:test-files -- tests::head_key::the_words_of_the_tests`
  and `devenv shell -- moon run attach:test-files -- tests::head_key::a_word_of_no_form`
  pass.
- [x] 2.3 `tree_head_key(origin, words, halt)` reads the key at
  `<origin>/.well-known/<word>/tree-head-key` with no credential, under
  the sync token call's policy, limit and halt, as `Call::TreeHeadKey`
  (design 3). `tests/head_key.rs`, on the Worker stand-in of
  `tests/worker.rs`, holds "The key served" (`the_key_served`), "A key
  served as JSON" (`a_key_served_as_json`), "A key of 31 bytes"
  (`a_key_of_31_bytes`), "No key at the address"
  (`no_key_at_the_address`) and the key's half of "A halted ask"
  (`a_halted_read_of_the_key`). True when
  `devenv shell -- moon run attach:test-files -- tests::head_key` passes.
- [x] 2.4 `snapshot(origin, token, halt)` asks
  `GET <origin>/sync/snapshot?storeId=<id>` on the sync token, under the
  same policy, limit and halt, as `Call::Snapshot`, and reads the answer
  through `v1.SnapshotAnswer`'s check into the store and its snapshot or
  none (design 3), exported by the crate. `tests/snapshot.rs` holds "An
  ask for the ledger's snapshot" (`an_ask_for_the_ledgers_snapshot`), "A
  snapshot answered" (`a_snapshot_answered`), "No snapshot answered"
  (`no_snapshot_answered`), "A snapshot of another store"
  (`a_snapshot_of_another_store`), "A snapshot not of its schema"
  (`a_snapshot_not_of_its_schema`), "A busy cloud asked a snapshot"
  (`a_busy_cloud_asked_a_snapshot`), "A snapshot ask refused"
  (`a_snapshot_ask_refused`), the ask's half of "A halted ask"
  (`a_halted_ask`) and "A refused ask's words"
  (`a_refused_asks_words`). True when
  `devenv shell -- moon run attach:test-files -- tests::snapshot` and
  `devenv shell -- moon run attach:lint` pass.

## 3. weir-resident's take of a ledger head

- [x] 3.1 The judge of a head (design 6) is one pure function over the
  copy's synced events as `weir_tree::Event`s, the last head's size and
  root or none, and the new head's, computing roots with
  `weir_tree::chain_of` alone. weir-resident takes `weir-tree` by path,
  and its tests take `signed_note` and `ed25519-dalek` to sign heads,
  each with its reason. `tests/ledger_head.rs` holds "Any log and any
  two heads" (`any_log_and_any_two_heads`), one property test. True when
  `devenv shell -- moon run resident:test-files -- tests::ledger_head::any_log_and_any_two_heads`
  passes.
- [x] 3.2 The fake object of `tests/object.rs` answers plain `GET`s at
  its origin (design 8): the key's address with the line of a test
  seed's key, and the snapshot ask with a head that the seed signs over
  its log at its size under `example.dev/Ledger/<store id>`, through
  `weir-tree`, or with what the test sets: another key, another origin, a
  size that is not the event, a log with a changed event, a head at an
  older size, no snapshot, or a status; and it can hold a client's pulls
  past a number of events. Its doc says so. True when
  `devenv shell -- moon run resident:lint` passes.
- [x] 3.3 `OpenStore::take_ledger_head(words, within)` takes the head of
  a ledger copy whose backend is the cloud's object, and refuses any
  other store with no request; it reads the key and asks the snapshot
  at the copy's origin, on a token from the copy's own source by the
  upgrade's rule, and checks the head's note, origin and size before the
  copy (design 4, steps 1 to 4), with `LEDGER_CLASS`, `Ledger`, beside
  `LEDGER`. `tests/ledger_head.rs` holds "A store that is not the
  ledger's copy" (`a_store_that_is_not_the_ledgers_copy`), "The calls of
  a take" (`the_calls_of_a_take`), "A head of another key"
  (`a_head_of_another_key`), "A head of another store"
  (`a_head_of_another_store`), "A head whose size is not its snapshot's
  event" (`a_head_whose_size_is_not_its_snapshots_event`), "No snapshot"
  (`no_snapshot`) and "No key at the address"
  (`no_key_at_the_address`). True when
  `devenv shell -- moon run resident:test-files -- tests::ledger_head`
  passes.
- [x] 3.4 The take waits within its bound for the leader to hold the
  object's events up to the larger of n and m, reads the copy's events up
  to the leader's upstream head with no client-only event, judges the
  head, and answers taken, kept or refused (design 4, steps 5 to 7).
  `tests/ledger_head.rs` holds "An event of the host's own that waits"
  (`an_event_of_the_hosts_own_that_waits`), "A copy that catches up"
  (`a_copy_that_catches_up`), "A copy that stays behind"
  (`a_copy_that_stays_behind`), on tokio's paused clock, "The first
  head" (`the_first_head`), "A head that extends the last"
  (`a_head_that_extends_the_last`), "The same head again"
  (`the_same_head_again`), "An older head" (`an_older_head`), "A head
  over a changed ledger" (`a_head_over_a_changed_ledger`) and "A first
  head that the copy does not produce"
  (`a_first_head_that_the_copy_does_not_produce`). True when
  `devenv shell -- moon run resident:test-files -- tests::ledger_head`
  passes.
- [x] 3.5 The last head taken lies in `ledger-head` of the copy's folder,
  its note byte for byte, written to `ledger-head.new` and renamed into
  place, read at each take, and a file that does not read fails the
  take, naming it (design 5). `tests/ledger_head.rs` holds "A head kept
  through a new opening" (`a_head_kept_through_a_new_opening`) and "A
  kept head that does not read" (`a_kept_head_that_does_not_read`). True
  when `devenv shell -- moon run resident:test-files -- tests::ledger_head`
  passes.
- [ ] 3.6 `CloudSync` gains `head_refusal`, which the health's memory
  keeps with the time on the store's clock, replaced by a later
  refusal and dropped by a head taken (design 7); each place that builds
  a `CloudSync` gives it. `tests/ledger_head.rs` holds "A refused head in
  the health" (`a_refused_head_in_the_health`), "A head taken after a
  refusal" (`a_head_taken_after_a_refusal`) and "A take that fails after
  a refusal" (`a_take_that_fails_after_a_refusal`). True when
  `devenv shell -- moon run resident:test-files -- tests::ledger_head`
  passes.
- [ ] 3.7 The docs of weir-resident's crate, of `store.rs` and of
  `health.rs` name the take, the kept head and the head refusal, and the
  claims they rest on. True when
  `devenv shell -- moon run resident:lint` and
  `devenv shell -- moon run resident:test-files -- tests::names` pass.

## Workflow follow-up

- The verify stage runs the gate once, after every task is done.
- Archive the change with `openspec archive`, so that `store-tree`,
  `ledger-heads`, `sync-calls` and `store-sync-health` hold its
  requirements.
