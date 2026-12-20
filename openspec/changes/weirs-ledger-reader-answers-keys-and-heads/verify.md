# Verify

The change `weirs-ledger-reader-answers-keys-and-heads`, on
`change/weirs-ledger-reader-answers-keys-and-heads` at `1dc6cef9`,
against `bolt/a-host-takes-only-a-ledger-head-that-extends-its-last` at
`1b80fd9f`. The branch holds the bolt's head: `483c0a3a` merges it, with
#121 (`a-restored-history-waits-for-the-ledger-to-extend-it`), and
`1dc6cef9` gives #121's tests of a restored history the kit's fake cloud
(task 3.6). The checks pass, every task is done, and each scenario of the
change's specs is held by its test. The change is archived.

## The gate

`sluice exec bolt/a-host-takes-only-a-ledger-head-that-extends-its-last`,
run once, with no command after it, on the branch as it stands:

    Tasks: 87 completed (74 cached)
     Time: 43s 60ms

    passed: 87 tasks (74 replayed)
    recorded 13 results under their keys for 1dc6cef

It exited 0. The tasks run anew over the merged tree are weir-resident's
and weir-ledger's format, lint, typecheck and test, and the root's
format, `lint-licenses`, `lint-toml`, `lint-yaml` and `changes`.
`resident:test` passed 268 tests, the 24 of `tests::restored` among
them, and `ledger:test` passed 69.

## The base

The merge resolves the three conflicts with the bolt:

- `crates/weir-resident/Cargo.toml`: the package's description names
  the read of the last head taken and of the events under it beside
  #121's judge of a store's head and its restored history. `base64` is
  the bolt's plain dependency, so the feature `kit` takes
  `signed_note` and `ed25519-dalek` alone, and the tests' dependencies
  on the fake cloud's crates go with `tests::object`.
- `crates/weir-resident/src/ledger_head.rs`: `UnderHead` stands beside
  the bolt's doc of `HeadAt`, a head of any log.
- `crates/weir-resident/src/tests/mod.rs`: `mod object` goes, moved to
  `kit::Cloud` by task 3.1, and the bolt's `mod restored` stays under
  the feature `kit`.

No file of the crates names `tests::object`. `src/tests/restored/mod.rs`
takes `kit::Cloud` and `src/tests/restored/proof.rs` takes
`kit::cloud::Asked`. The fake cloud's `refuse_upgrades_of`,
`take_in_place`, `upgrades_of`, `asks_of` and `pushes_of` and `Asked`
are `pub`, each of `Asked`'s fields with a doc.

The bolt's specs that #121 wrote, `restored-histories` and
`store-sync-health`, are not among this change's eight delta specs.

## OpenSpec

- `openspec validate weirs-ledger-reader-answers-keys-and-heads --strict`:
  `Change 'weirs-ledger-reader-answers-keys-and-heads' is valid`.
- `openspec instructions apply --change weirs-ledger-reader-answers-keys-and-heads --json`:
  `state` `all_done`, 23 of 23 tasks complete, none remaining.

## The tasks

| Task | Held by | Outcome |
|---|---|---|
| 1.1 weir-sign's `soft` module | `src/soft.rs` as `pub mod soft` under `#[cfg(feature = "soft")]`, the feature `soft = ["dep:ed25519-dalek"]` with its reason | pass |
| 1.2 A software key's signature | `tests::soft::a_software_keys_signature_taken_by_the_check` | pass |
| 2.1 `check_statement` | `statement.rs`: `Statement`, `StatementRefused`, `check_statement` | pass |
| 2.2 The four statement scenarios | `tests::statement`: `an_attachs_statement_checked`, `a_statement_checked_under_another_word`, `a_syncs_statement_of_another_store`, `a_nonce_of_no_form` | pass |
| 3.1 The fake cloud in the kit | `src/kit/cloud.rs`, `kit::Cloud`, the kit's optional dependencies | pass |
| 3.2 `Cloud::write` and `Cloud::attached` | `tests::kit::a_copy_of_a_fake_clouds_own_events` | pass |
| 3.3 `ledger_head` | `tests::ledger_head`: `the_head_that_a_copy_took`, `a_copy_that_has_taken_no_head`, `a_kept_head_that_does_not_read_for_the_read`, `a_store_that_is_not_a_ledger_copy` | pass |
| 3.4 `under_ledger_head` | `tests::ledger_head`: `the_events_under_the_head`, `an_event_of_the_hosts_own_under_no_head`, `a_kept_head_that_the_copys_events_do_not_give` | pass |
| 3.5 weir-resident's docs | `tests::names`, `resident:lint` | pass |
| 3.6 The restored history's tests on the kit's fake cloud | `tests::restored`, 24 tests, on `kit::Cloud` and `kit::cloud::Asked`; `resident:lint` | pass |
| 4.1 weir-ledger's dependencies | `crates/weir-ledger/Cargo.toml`; `ledger:typecheck` | pass |
| 4.2 The classes of events | `tests::teams::the_readers_classes_of_events` | pass |
| 4.3 The one read | `Ledger::read`, `Unread`; `tests::read`: `a_synced_copy_with_no_head`, `a_copy_opened_with_no_host_toml`, `a_kept_head_that_the_copys_events_do_not_give`, `a_copy_that_is_shut` | pass |
| 4.4 The teams from the read | `tests::read`: `a_copy_opened_through_weirs_opening`, `a_copy_opened_with_a_schema_of_the_tools_own`, `a_copy_with_no_team_event`, `a_team_event_past_the_head`; `tests::teams`' seven fault tests | pass |
| 5.1 The key fold and its answers | `tests::keys`: `the_digests_of_a_copy`, `keys_at_entries`, `holders_of_the_keys_at_entries`, `any_sequence_of_key_events`; `tests::read`: `entries_pulled_past_the_head`, `a_key_event_of_the_hosts_own`, `keys_asked_past_the_head` | pass |
| 5.2 The order of key events | `tests::keys`: `a_wrong_previous`, `a_second_first_key`, `a_key_registered_for_a_second_member`, `a_revocation_of_a_key_never_held`, `a_machines_keys`, `a_head_that_is_not_its_entrys_digest`, `a_size_that_does_not_come_before_its_event` | pass |
| 5.3 The signatures | `tests::keys`: `a_signature_that_fails`, `a_signature_by_another_members_key`, `a_host_removed_by_a_member_with_no_signature`, `a_possession_that_fails`; `tests::read::a_key_event_that_does_not_fold_refuses_the_teams` | pass |
| 5.4 The schema's examples | `tests::examples::the_schemas_examples`, eight signed examples | pass |
| 5.5 A host's signed registration | `tests::keys`: `a_hosts_signed_registration_of_its_key`, `a_statement_signed_by_another_key` | pass |
| 5.6 The stop | `tests::stop`: `an_event_that_weirs_definition_lacks`, `teams_past_the_stop` | pass |
| 6.1 The store heads | `tests::heads`: `a_stores_two_heads`, `a_head_that_holds_an_act`, `an_act_that_no_head_holds_yet`, `a_hosts_own_store` | pass |
| 6.2 `Ledger::counts` | `tests::heads`: `a_key_revoked_before_the_head`, `a_key_revoked_after_the_head`, `a_key_that_the_member_never_held`, `no_head_yet_and_a_standing_key`, `no_head_yet_and_a_revoked_key` | pass |
| 6.3 weir-ledger's docs | `tests::names`, `ledger:lint` | pass |

## The specs

Each scenario of the eight delta specs has its named test, and each
test asserts what its scenario's THEN states:

- `ledger-read`: the head named and the key past it unheld; the host's
  own key event uncounted; the head the events do not give refused
  whole; no head answers behind, naming `ledger_acct-1`; no backend
  answers so; an entry past the head answers `Behind` naming entry 6
  and size 4; the stop at entry 3's `v3.DriveRetired` marks the head's
  answer stale and leaves entry 2's unmarked, and the teams past it
  stop before the addition of `m1`.
- `ledger-keys`: the domain's digest and each id are `sha256:` and the
  hex of `weir_tree::leaf`; each fault of the chain, a key held twice,
  a revocation of no standing key, a machine's `size` and `head`, a
  failing signature, possession or statement and an unsigned removal
  refuses the copy whole, naming the entry and the event; the keys
  and holders at entries are as stated; one property test holds the
  fold's rule over generated steps.
- `ledger-store-heads`: both heads read as written, with no checkpoint
  verified; the first head of size 9 holds act 7; act 12 is held by no
  head, naming the last head; the `local` head of H1 holds no act of
  H2; `counts` answers `Revoked`, `ForGood`, `NeverHeld` and
  `HostOnly` as stated.
- `ledger-teams`: the teams come from the one read, under the head; the
  classes cover the generated list exactly once, with the stated team,
  key and head events; a failing key event refuses the teams.
- `resident-test-kit`: the fake cloud's two events of its own reach the
  attached copy with the fake's client and session, and the copy takes
  the head at size 2.
- `ledger-heads`, `host-calls` and `person-signature`: each scenario
  held by its named test, as the table gives.

## Outcome

The gate passes over the tree merged with the bolt, OpenSpec takes the
change as valid with every task done, and the work meets each
requirement and scenario of its specs. The change is archived with
`openspec archive weirs-ledger-reader-answers-keys-and-heads --yes`.
