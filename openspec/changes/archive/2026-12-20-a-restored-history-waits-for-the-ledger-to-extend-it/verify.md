# Verify

The change `a-restored-history-waits-for-the-ledger-to-extend-it`, on
`change/a-restored-history-waits-for-the-ledger-to-extend-it` at
`22bb4711`, against `bolt/a-host-takes-only-a-ledger-head-that-extends-its-last`
at `21cab874`. The work holds, and the change archives.

## The gate

`sluice exec bolt/a-host-takes-only-a-ledger-head-that-extends-its-last`,
run once, with no command after it, ran the checks that the head's
changes affect since `21cab874`: `resident:format`, `resident:lint`,
`resident:typecheck` and `resident:test`, `ledger:format`,
`ledger:lint`, `ledger:typecheck` and `ledger:test`, `attach:test`, and
the root's `format`, `lint-yaml`, `lint-toml`, `lint-licenses` and
`changes`.

    Tasks: 14 completed (1 cached)
    passed: 14 tasks (1 replayed)
    recorded 13 results under their keys for 22bb471

It exited 0. `resident:test` passed 260 unit tests, 35 of the children's
tests and none of the end-to-end test, which needs the cloud's local
stage; `ledger:test` passed 31 and `attach:test` 292, with none failed.
`root:changes` holds the change to archive cleanly
(`open-changes-archive-cleanly`), and each crate's `tests::names` holds
its code to name no tool of the family.

## OpenSpec

- `openspec validate a-restored-history-waits-for-the-ledger-to-extend-it --strict`:
  `Change 'a-restored-history-waits-for-the-ledger-to-extend-it' is valid`.
- `openspec instructions apply --change a-restored-history-waits-for-the-ledger-to-extend-it --json`:
  `state` `all_done`, 10 of 10 tasks complete, none remaining.

## The tasks

| Task | Held by | Outcome |
|---|---|---|
| 1.1 The module `restored` and the judge | `src/restored.rs` with its doc; `roots_of` moved from `ledger_head.rs`, which calls it there; `HeadAt`'s doc names any log's head; `judged` answers `Stands`, `Refused { root }` or `Behind { restored }` from `weir_tree::chain_of` alone; `tests::restored::judge::any_history_and_any_ledger_head`, `tests::ledger_head::any_log_and_any_two_heads` | pass |
| 1.2 `OpenStore::head()` | `head()` over `history()`, up to the leader's upstream head for a synced store and every event for one with no backend, through `synced_events`; `tests::restored::head` (3 tests) | pass |
| 2.1 `Opening`'s ledger head and `Lost`, and `restored::Entry` | `Opening::ledger_head`, `Opening::lost`, `Lost { name, input }`, both none from `Opening::new` and `Opening::ledger`; `Entry::args` and `Entry::read` with `deny_unknown_fields` and padded base64; the tests' backup, restore and `v2.HistoryRestored` schema in `tests/restored/mod.rs`; `tests::restored::opening::no_ledger_head` | pass |
| 2.2 The opening's judge and `OpenError::Unextended` | `restored::judge`, called by `open_with` where a ledger head is given, shuts the store on `Refused`; `tests::restored::opening` (4 tests) | pass |
| 2.3 The loss entry, `Unrecorded` and `Entry` | the entry committed through `OpenStore::commit` with the tool's maker, kept for `OpenStore::loss()`; the crate's and `store.rs`'s docs name the head, the ledger's head, the judge and the entry with their claims; `tests::restored::loss` (6 tests) | pass |
| 3.1 The fake object | `src/tests/object.rs` refuses a number of upgrades with a status, takes an event in place, records each ask and push, with its doc; `resident:lint` | pass |
| 3.2 The hold and the proof's pull | `Hold` held, gone or refused on a `watch` channel; `Watched`'s `connect`, `pull`, `push` and `ping` wait on it and end at the halt; `kept_open` opens no socket until it goes; the opening lets it go with no head, on `Stands` and at a restored head of none; `prove` on the store's tracker takes the backend through the watch's slot and pulls from the restored head with `live: false`; `a_restored_copy_that_waits_for_its_proof`, `a_copy_that_holds_none_of_its_objects_events` | pass |
| 3.3 The proof's judge and `CommitError::Restore` | `prove` judges the restored events then the object's with `judged`; `Stands` lets the hold go, `Refused` and `Behind` refuse with `Unproved::Root` or `Unproved::Short` and set the hold to refused; `commit` refuses with `CommitError::Restore`; `a_synced_copy_restored`, `a_restored_copy_that_the_objects_events_do_not_extend`, `an_object_short_of_the_ledgers_head` | pass |
| 3.4 The proof tried again | each failed try is `Memory::failed`, the sync's last error; LiveStore's `Backoff` with jitter of 0.8 to 1.2, ended at the halt; `sync.rs`'s doc names the hold and the proof with their claims; `a_proof_tried_again`, `a_store_shut_while_its_proof_waits`, on the paused clock | pass |
| 4.1 The health's proof | `CloudSync::proof`, `Proof::Waits` and `Proof::Refused(RestoreRefusal)`; `caught_up` false while either stands; `behind` names the proof or the refusal; the refusal's time from the store's clock; `health.rs`'s doc names the proof; `tests::restored::health` (3 tests), `tests::names` | pass |

## The specs

Each requirement and scenario of the two delta specs is met by the work
and held by a test of the scenario's own name, which the gate ran.

- `restored-histories`:
  - "An open store gives its head": `the_head_of_a_store_with_no_backend`
    holds the head at size 3 to the root that `weir_tree` gives over the
    three notes; `the_head_of_a_synced_store` holds a copy with two taken
    events and one held push to the object's head at 2;
    `the_head_of_a_store_that_is_shut` holds `ReadError::Shut` naming
    `notes_local`.
  - "A tool gives the ledger's head for its store at the opening":
    `no_ledger_head` opens with two notes, no entry and no loss.
  - "A store that holds the ledger's head opens only where its events
    give it": `a_history_restored_at_its_ledger_head` opens with three
    notes and no entry; `a_copy_past_the_ledgers_head` opens five synced
    events at a head of 3 and syncs on to event 7;
    `a_history_that_the_ledgers_head_does_not_cover` holds
    `OpenError::Unextended` naming the store, the head at size 2 and the
    root that the events give at 2, the log still at three events and the
    lock taken again by a later opening.
  - "A store with no backend that is behind the ledger's head records its
    loss": `a_loss_recorded` holds one entry after the three notes,
    `loss()` naming the heads at 3 and 5, and the head then at 4.
  - "A loss is recorded once": `a_loss_opened_again` and
    `a_loss_one_event_short` hold one entry and no loss at the second
    opening, the second of a store one event short not refused.
  - "A loss with no entry to record it is refused":
    `a_loss_that_the_tool_cannot_record` holds `OpenError::Unrecorded`
    naming the store and both heads, three events left and the lock gone.
  - "A loss entry holds weir's fields": `the_entrys_arguments` holds the
    entry's JSON to `restored` and `ledger` with padded base64 roots, and
    refuses another field and an unpadded root;
    `an_entry_that_the_stores_check_refuses` holds `OpenError::Entry`
    naming `v2.HistoryRestored` and the check's words, three events left.
  - "A synced store behind the ledger's head holds its sync until its
    proof": `a_restored_copy_that_waits_for_its_proof` holds the commit
    returning, the copy at three events and no push;
    `a_copy_that_holds_none_of_its_objects_events` holds the five events
    synced with no pull of `live: false`.
  - "A synced store's proof pulls its object's events and takes none":
    `a_synced_copy_restored` holds the proof's pull from 3, the copy's
    note at the object as event 6 with parent 5, and the proof's pull
    asked before the first push.
  - "A synced store whose proof fails is refused":
    `a_restored_copy_that_the_objects_events_do_not_extend` holds the
    refusal naming the store, the heads at 3 and 5 and the root at 5, a
    later commit refused with that refusal, and no push;
    `an_object_short_of_the_ledgers_head` holds `Unproved::Short` at event
    5 against the head at 7, a commit refused, and no push.
  - "A proof that does not reach the object is tried again":
    `a_proof_tried_again` holds three upgrades or more, the proof's pull,
    the failure as the last error and the copy at five events;
    `a_store_shut_while_its_proof_waits` holds the shut returning within
    its step, the leader gone and no push.
  - "Each judge follows the rule for every history":
    `any_history_and_any_ledger_head` holds `judged` over generated
    histories, heads over them or over a changed log up to past their
    length, and loss entries that name the head or others.
- `store-sync-health`:
  - "A store's health names the proof that its restored history waits
    on": `a_proof_that_waits_in_the_health` holds `Proof::Waits` with the
    heads at 3 and 5, not caught up, and the words naming both heads;
    `a_proof_that_holds_leaves_the_health` holds no proof once the copy
    takes five events, and the store caught up.
  - "A store's health names the restore that its proof refused":
    `a_refused_restore_in_the_health` holds `Proof::Refused` with both
    heads, the root at 5 and a time no earlier than the opening, not
    caught up, and the words holding the refusal's.

The claim the change rests on for the entry,
`weir-alone-spells-a-restored-historys-loss-entry@8b85cbc086e9`, stands
proposed in Boom, as the proposal says, until the person accepts it.

## Choices of the apply stage

- `OpenError::Log` names a log that does not read while the opening
  judges it; the opening shuts the store first, so its lock goes, as for
  each other refusal of the judge.
- The hold holds the watch's `ping` as well as `connect`, `pull` and
  `push`, so no call of the leader's reaches the object while the sync
  is held.
- `restored::Loss`, the loss that `OpenStore::loss()` answers, is
  `restored::Entry`, since the loss and the entry name the same two
  heads.
