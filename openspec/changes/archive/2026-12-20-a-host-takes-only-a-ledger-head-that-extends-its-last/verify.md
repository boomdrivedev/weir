# Verify

The change `a-host-takes-only-a-ledger-head-that-extends-its-last`, on
`change/a-host-takes-only-a-ledger-head-that-extends-its-last` at
`191aadbf`, against `bolt/a-host-takes-only-a-ledger-head-that-extends-its-last`
at `c666cb51`. The work holds, and the change archives.

## The gate

`sluice exec bolt/a-host-takes-only-a-ledger-head-that-extends-its-last`,
run once, with no command after it, ran the checks that the head's
changes affect since `c666cb51`: each crate's `format`, `lint`,
`typecheck` and `test`, the new project `tree` among them,
`drive-id:build-wasm` and `tree:build-wasm`, the `schema-effect`
project's checks, and the root's `format`, `lint-shell`, `lint-nix`,
`lint-yaml`, `lint-toml`, `lint-json`, `lint-licenses`,
`lint-licenses-cases`, `hooks`, `toolchain`, `specs`, `changes`,
`changes-cases`, `release` and `release-cases`.

    Tasks: 105 completed
    passed: 104 tasks
    recorded 104 results under their keys for 191aadb

It exited 0. `tree:test` passed 29 tests, `attach:test` 292,
`resident:test` 236 and 35, and `ledger:test` 31, with none failed. The
tests ignored are the ones that need the cloud in its local stage and
the helpers that other tests run, as before this change.

## OpenSpec

- `openspec validate a-host-takes-only-a-ledger-head-that-extends-its-last --strict`:
  `Change 'a-host-takes-only-a-ledger-head-that-extends-its-last' is valid`.
- `openspec instructions apply --change a-host-takes-only-a-ledger-head-that-extends-its-last --json`:
  `state` `all_done`, 17 of 17 tasks complete, none remaining.

## The tasks

| Task | Held by | Outcome |
|---|---|---|
| 1.1 The crate weir-tree | `crates/weir-tree` in `members`, its `moon.yml` with `format`, `lint`, `typecheck`, `test`, `build-wasm` and `test-files`, the project `tree` in `.moon/workspace.yml`; `tree:typecheck`, `root:lint-toml`, `root:lint-yaml` | pass |
| 1.2 The moved tree | `src/lib.rs` with `Document::origin(domain)`, `proved(document, domain, keys)`, `leaf_data`, `HeadKey::served`; `tree:lint`, `tree:build-wasm` | pass |
| 1.3 The moved tests | `src/tests/` `leaf.rs`, `document.rs`, `chain.rs`, `heads.rs`, `proofs.rs`, with `the_claims_example_leaf` and `head_key_served_reads_only_its_form`; `tree:test` | pass |
| 1.4 The crate names no tool | `tests::names::the_code_names_no_tool_of_the_family` | pass |
| 1.5 The licences of the tree's crates | `root:lint-licenses` | pass |
| 1.6 The build for wasm32-unknown-unknown named | `CLAUDE.md`'s `check-fast` row, `.moon/workspace.yml` and `rust-toolchain.toml`; `root:toolchain`, `root:format` | pass |
| 2.1 The sync calls' bodies | the generated `src/sync_bodies/`, `sync_bodies.rs`; `tests::schema::the_committed_sync_rust`, `tests::schema::the_sync_version_is_stable`, `tests::names`; the inputs of `attach`, `resident` and `ledger` take `/crates/weir-tree/**/*` | pass |
| 2.2 `HeadWords` | `tests::head_key::the_words_of_the_tests`, `tests::head_key::a_word_of_no_form` | pass |
| 2.3 `tree_head_key` | `tests::head_key`: `the_key_served`, `a_key_served_as_json`, `a_key_of_31_bytes`, `no_key_at_the_address`, `a_halted_read_of_the_key` | pass |
| 2.4 `snapshot` | `tests::snapshot`: the nine tests the task names; `attach:lint` | pass |
| 3.1 The judge of a head | `judged` over `weir_tree::chain_of` alone; `tests::ledger_head::any_log_and_any_two_heads` | pass |
| 3.2 The fake object's key and snapshot | `tests/object.rs`; `resident:lint` | pass |
| 3.3 The take's calls and checks | `OpenStore::take_ledger_head`, `LEDGER_CLASS`; `a_store_that_is_not_the_ledgers_copy`, `the_calls_of_a_take`, `a_head_of_another_key`, `a_head_of_another_store`, `a_head_whose_size_is_not_its_snapshots_event`, `no_snapshot`, `no_key_at_the_address` | pass |
| 3.4 The wait and the judge | `an_event_of_the_hosts_own_that_waits`, `a_copy_that_catches_up`, `a_copy_that_stays_behind`, `the_first_head`, `a_head_that_extends_the_last`, `the_same_head_again`, `an_older_head`, `a_head_over_a_changed_ledger`, `a_first_head_that_the_copy_does_not_produce` | pass |
| 3.5 The kept head | `LEDGER_HEAD`, written to `ledger-head.new` and renamed; `a_head_kept_through_a_new_opening`, `a_kept_head_that_does_not_read` | pass |
| 3.6 The head refusal in the health | `CloudSync::head_refusal`, `Memory::head_refused` and `head_taken`; `a_refused_head_in_the_health`, `a_head_taken_after_a_refusal`, `a_take_that_fails_after_a_refusal` | pass |
| 3.7 The docs | the docs of `lib.rs`, `store.rs`, `health.rs` and `ledger_head.rs`; `resident:lint`, `tests::names` | pass |

## The specs

Each requirement and scenario of the four delta specs is met by the
work and held by a test that the gate ran.

- `store-tree`: the leaf, the document, the roots, the chain, the heads,
  the head key's verifier, the proofs and the event held alone are the
  moved tree, each scenario held by its moved test; the claim's example
  leaf is `16e7186a…b138` in both `leaf_of_the_claims_example` and
  Boom's `the_claims_example_leaf`. `tree:build-wasm` builds the crate
  for wasm32-unknown-unknown, and `tests::names` finds no tool's name in
  its files.
- `sync-calls`: `HeadWords::new` refuses a domain with `/` and a word
  not in lowercase before any call. The key's read sends `GET
  /.well-known/<word>/tree-head-key` with no `Authorization`, takes one
  `text/plain` line with or without its newline, and fails on another
  type, more than one line, a key of 31 bytes, or a 404 after one
  request. The snapshot ask sends `GET /sync/snapshot?storeId=<id>`
  with `Authorization: Bearer <token>`, reads `SnapshotAnswer` through
  the generated check of version 1, and fails on another store or a
  `sha256` of no form. Both try again under the token calls' policy,
  and a halted call reaches no cloud. No error and no debug form of a
  refused ask holds `bds1.secret`. The generated Rust matches the
  pinned copy, and version 1 is marked stable with none newer.
- `ledger-heads`: a store that is not `ledger_<account>`, or a ledger
  copy with no backend, is refused with no request. A take reads the
  key, then asks the snapshot on the copy's token, at the copy's
  origin. The head's origin is checked against
  `example.dev/Ledger/<store id>`, naming both, then its signature under
  the key served, then its size against the snapshot's event, naming
  both numbers; each failure takes no head and keeps the last. The take
  waits for the leader's upstream head to reach the larger of n and m
  within the bound, and otherwise fails as `Behind`, naming the store,
  2 held and 4 needed. It reads the synced events with no client-only
  event and none of the host's own past the upstream head. The judge
  takes, keeps or refuses as the property test holds over every
  generated log and pair of heads. The last head lies in `ledger-head`
  byte for byte, survives a shut and a new opening, and a file that
  does not read fails the take, naming it. No snapshot takes nothing,
  and a 404 key fails the take with the key's read and 404.
- `store-sync-health`: a refusal is kept in the health with the time on
  the store's clock, no earlier than the copy's opening; a head taken
  drops it, and a take that fails on a 404 key keeps it.

## Choices of the apply stage

- `a_copy_that_stays_behind` runs on the real clock with its bound of 1
  second, where task 3.4 names tokio's paused clock. The test module's
  doc gives the reason: a paused clock jumps past each try's limit
  while a socket's answer is on its way, so the take's calls would stop
  at their limit. The scenario is held as its spec gives it.
- The take checks the head's origin before its signature, so a head of
  another store fails naming both origins, as its scenario asks, and
  not as a signature that does not verify.
- A kept head of another origin fails the take as a kept head that does
  not read, as a note that is no checkpoint does.
- The upgrade's headers and the take share one `TokenSource`, so a take
  asks the token held while it is not due, by the upgrade's rule.
