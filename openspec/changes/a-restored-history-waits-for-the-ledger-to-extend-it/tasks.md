# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. Each task names the tests that hold its
scenarios. The project's `test-files` task passes what follows `--` to
`cargo test -p weir-resident --all-features`, so `-- <path>` runs the
tests whose path holds it, and each task leaves the crate and all its
tests building. Each doc comment says its point or names the claims it
rests on, by the names that design.md gives
(`a-code-comment-says-its-point-or-names-a-claim`). No code, doc or test
of weir names a tool of the family: a test's stores are `notes_local` and
`notes_<drive>`, its cloud the fake object on 127.0.0.1, and its loss
event `v2.HistoryRestored` of the tests' own schema
(`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`). Every change is in
`crates/weir-resident`.

## 1. The store's head and the judge

- [x] 1.1 `src/restored.rs` is a module of the crate, with its doc
  (design 3): `roots_of` moves into it from `ledger_head.rs`, whose take
  calls it there; `HeadAt`'s doc names any log's head; and the judge,
  `judged(history, ledger, recorded)`, one pure function that answers
  `Stands`, `Refused { root }` or `Behind { restored }` as design 3
  gives, with roots from `weir_tree::chain_of` alone.
  `src/tests/restored/mod.rs` takes the modules `judge`, `head`,
  `opening`, `loss`, `proof` and `health`, and `judge.rs` holds "Any
  history and any ledger head" (`any_history_and_any_ledger_head`), one
  property test. True when
  `devenv shell -- moon run resident:test-files -- tests::restored::judge::any_history_and_any_ledger_head`
  and
  `devenv shell -- moon run resident:test-files -- tests::ledger_head::any_log_and_any_two_heads`
  pass.
- [x] 1.2 `OpenStore::head()` gives the store's `HeadAt` over its history
  (design 1): a synced store's events up to the leader's upstream head, a
  store with no backend's every event, neither with a client-only event,
  and a shut store refused with `ReadError::Shut`. `tests/restored/head.rs`
  holds "The head of a store with no backend"
  (`the_head_of_a_store_with_no_backend`), "The head of a synced store"
  (`the_head_of_a_synced_store`) and "The head of a store that is shut"
  (`the_head_of_a_store_that_is_shut`). True when
  `devenv shell -- moon run resident:test-files -- tests::restored::head`
  passes.

## 2. The opening's judge and the loss entry

- [x] 2.1 `Opening` gains `ledger_head: Option<HeadAt>` and
  `lost: Option<Lost>`, `Lost` the event's name and the tool's maker of
  its input, each with its doc as design 2 gives it, and
  `Opening::new` and `Opening::ledger` leave both none; an opening with
  no ledger head judges nothing. `restored::Entry` spells the loss
  entry's arguments, `restored` and `ledger`, each `size` and `root` in
  base64 with its padding, read with no other field (design 6).
  `tests/restored/mod.rs` holds the tests' backup and restore of a shut
  store's folder and the tests' schema with `v2.HistoryRestored`, whose
  check takes version 1 through the test store's generated check and the
  entry through `restored::Entry` (design 8). `tests/restored/opening.rs`
  holds "No ledger head" (`no_ledger_head`). True when
  `devenv shell -- moon run resident:test-files -- tests::restored::opening::no_ledger_head`
  passes.
- [x] 2.2 An opening with a ledger head reads the store's history and its
  loss entries by `lost`, judges them before it returns, and on
  `Refused` shuts the store and fails with `OpenError::Unextended`,
  naming the store, the ledger's head and the root that the history
  gives at its size (design 4, steps 1 to 4). `tests/restored/opening.rs`
  holds "A history restored at its ledger head"
  (`a_history_restored_at_its_ledger_head`), "A copy past the ledger's
  head" (`a_copy_past_the_ledgers_head`) and "A history that the ledger's
  head does not cover" (`a_history_that_the_ledgers_head_does_not_cover`).
  True when
  `devenv shell -- moon run resident:test-files -- tests::restored::opening`
  passes.
- [ ] 2.3 A store with no backend that the judge finds behind commits the
  loss entry through its own commit and answers it from
  `OpenStore::loss()`; with no `lost` the opening shuts the store and
  fails with `OpenError::Unrecorded`, and an entry that the store's check
  refuses with `OpenError::Entry` (design 4, step 5; design 6). The docs
  of the crate and of `store.rs` name the store's head, the ledger's head
  that the tool gives, the judge and the loss entry, with the claims each
  rests on. `tests/restored/loss.rs` holds "A loss recorded"
  (`a_loss_recorded`), "A loss opened again" (`a_loss_opened_again`), "A
  loss one event short" (`a_loss_one_event_short`), "A loss that the tool
  cannot record" (`a_loss_that_the_tool_cannot_record`), "The entry's
  arguments" (`the_entrys_arguments`) and "An entry that the store's
  check refuses" (`an_entry_that_the_stores_check_refuses`). True when
  `devenv shell -- moon run resident:test-files -- tests::restored::loss`
  passes.

## 3. The hold and the proof of a synced store

- [ ] 3.1 The fake object of `src/tests/object.rs` also refuses a number
  of a client's upgrades with a status, takes an event in place of one of
  its log, and records each push that it takes; its doc says so
  (design 8). True when `devenv shell -- moon run resident:lint` passes.
- [ ] 3.2 The watch holds the sync (design 5): its hold is held, gone or
  refused; while it is not gone, `connect`, `pull` and `push` wait and
  `kept_open` opens no socket, each wait ended at the store's halt. The
  opening of a store with a backend holds the sync from the leader's
  boot, and ends the hold before it returns where no ledger head is
  given, where the judge answers `Stands`, and where the restored head
  holds no event. A store with a backend that the judge finds behind
  starts the proof on the store's tracker, which takes the backend that
  the watch wraps through the watch's slot, connects it past the hold,
  and pulls from the restored head with no live pull, passing none of
  its events to the leader. `tests/restored/proof.rs` holds "A restored
  copy that waits for its proof"
  (`a_restored_copy_that_waits_for_its_proof`) and "A copy that holds
  none of its object's events"
  (`a_copy_that_holds_none_of_its_objects_events`). True when
  `devenv shell -- moon run resident:test-files -- tests::restored::proof::a_restored_copy_that_waits_for_its_proof`
  and
  `devenv shell -- moon run resident:test-files -- tests::restored::proof::a_copy_that_holds_none_of_its_objects_events`
  pass.
- [ ] 3.3 The proof judges the restored events, then the object's, with
  the judge of task 1.1: `Stands` ends the hold, so the leader pulls and
  pushes; `Refused` and `Behind` refuse the restore with the root or the
  object's head, set the hold to refused, and each later commit fails
  with `CommitError::Restore`, naming the refusal (design 5).
  `tests/restored/proof.rs` holds "A synced copy restored"
  (`a_synced_copy_restored`), "A restored copy that the object's events
  do not extend" (`a_restored_copy_that_the_objects_events_do_not_extend`)
  and "An object short of the ledger's head"
  (`an_object_short_of_the_ledgers_head`). True when
  `devenv shell -- moon run resident:test-files -- tests::restored::proof::a_synced_copy_restored`,
  `devenv shell -- moon run resident:test-files -- tests::restored::proof::a_restored_copy_that_the_objects_events_do_not_extend`
  and
  `devenv shell -- moon run resident:test-files -- tests::restored::proof::an_object_short_of_the_ledgers_head`
  pass.
- [ ] 3.4 A try of the proof that does not reach the object is the sync's
  last error, and the proof tries again on LiveStore's backoff with
  jitter, a second at first and at most 30 seconds, until it reaches the
  object or the store shuts (design 5, step 4). The doc of `sync.rs`
  names the hold and the proof, with the claims they rest on.
  `tests/restored/proof.rs` holds "A proof tried again"
  (`a_proof_tried_again`) and "A store shut while its proof waits"
  (`a_store_shut_while_its_proof_waits`), each on tokio's paused clock.
  True when
  `devenv shell -- moon run resident:test-files -- tests::restored::proof::a_proof_tried_again`
  and
  `devenv shell -- moon run resident:test-files -- tests::restored::proof::a_store_shut_while_its_proof_waits`
  pass.

## 4. The health

- [ ] 4.1 `CloudSync` gains `proof: Option<Proof>`, `Proof::Waits` with
  the restored head and the ledger's head and `Proof::Refused` with a
  `RestoreRefusal` of the store, both heads, why and the time on the
  store's clock; each place that builds a `CloudSync` gives it; the store
  is not caught up while either stands; and `CloudSync::behind` names the
  proof that waits or the refusal (design 7). The doc of `health.rs`
  names the proof, with the claims it rests on.
  `tests/restored/health.rs` holds "A proof that waits in the health"
  (`a_proof_that_waits_in_the_health`), "A proof that holds leaves the
  health" (`a_proof_that_holds_leaves_the_health`) and "A refused restore
  in the health" (`a_refused_restore_in_the_health`). True when
  `devenv shell -- moon run resident:test-files -- tests::restored::health`
  and
  `devenv shell -- moon run resident:test-files -- tests::names` pass.

## Workflow follow-up

- The verify stage runs the gate once, after every task is done.
- Archive the change with `openspec archive`, so that
  `restored-histories` and `store-sync-health` hold its requirements.
