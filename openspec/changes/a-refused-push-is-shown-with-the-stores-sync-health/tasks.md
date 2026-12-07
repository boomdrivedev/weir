# Tasks

One agent works these in order, reading this change (proposal, design,
specs). A test named for a scenario holds the scenario of that name.
Each check runs as written, through the shell. The project `resident`
is the crate `weir-resident`. Its `test-files` task passes what follows
`--` to `cargo test -p weir-resident --all-features`, so `-- <name>`
runs the tests whose path holds `<name>`. Each doc that rests on a
claim names it. No doc or test names a tool
(`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`).

Each test of a refused push fails the mock backend's pushes with a
`PushFailure` that gives
`livestore_sync_cf::map_rpc_client_error(SyncError::Unknown(json!({"cause": {"name": "PushRefused", "message": <words>}})))`,
the failure that LiveStore's client gives for the cloud's answer
(design, decision 4). A helper of `src/tests/health.rs` makes it from
the words.

## 1. The health holds the push refusal

- [x] 1.1 In `crates/weir-resident/src/health.rs`, add `PushRefusal` with `event`, `reason` and `since`, deriving `Debug`, `Clone`, `PartialEq` and `Eq`, and the field `CloudSync::push_refusal`. The memory keeps the refusal under its lock: `refused(event, reason)` keeps one, keeping the `since` of a held refusal with the same event and reason and taking the clock's time now otherwise; `pushed()` drops it; neither does anything once the halt is set; `cloud` gives it (design, decision 1). The docs of the module, the type, the field and the memory say this, naming `a-refused-push-waits-on-its-copy-and-is-shown` and `a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend`. The `CloudSync` of `a_store_whose_backend_takes_each_event` in `src/tests/health.rs` holds `push_refusal: None`. True when `devenv shell -- moon run resident:typecheck` passes.

## 2. The watch reads the cloud's refusal of a push

- [x] 2.1 In `crates/weir-resident/src/sync.rs`, add the crate-private function that reads a push's failure, given the names of the push's events: only `PushError::Unknown` with no note; each `String("…")` text of its words read back from Rust's escapes; the first text that begins with a pushed event's name and a space is the cloud's words, giving the event and the reason; no refusal otherwise (design, decision 2). Its docs say why weir reads LiveStore's words. Add `the_reading_of_a_pushs_failure` to `src/tests/health.rs`: one table of cases, each answer compared with the one the case expects (`wrong-input-is-one-table-of-cases-for-each-input`). A refusal for each wording of the cloud: a size over the cap, a version the store does not speak, a schema the arguments fail, a permission, a maker, a check of the tables, a file that R2 does not hold, a number out of order. Words with a quote and a backslash, read back whole. No refusal for: an answer that the object cannot check the push now, words that name an event of no push, words that begin with a shorter name than a pushed event's, a failure that reached no object, a push that weir's retries failed on a panic, a server that is ahead, a different log. True when `devenv shell -- moon run resident:test-files -- the_reading_of_a_pushs_failure` passes.
- [x] 2.2 In `src/sync.rs`, the watch's `push` takes the names of the batch's events before it passes the batch on. On a failure that the function of 2.1 reads as a refusal, it keeps the failure as the last error, as before, and keeps the refusal in the memory. On a push of one event or more that goes through, it drops the refusal (design, decisions 2 and 3). The docs of the module and of the watch say this. Add `a_push_that_the_cloud_refuses_for_a_permission` to `src/tests/health.rs`. True when `devenv shell -- moon run resident:test-files -- a_push_that_the_cloud_refuses_for_a_permission` passes.
- [ ] 2.3 The crate's docs in `crates/weir-resident/src/lib.rs` name the health's fifth part, the cloud's refusal of the store's push, and the crate holds no code that nothing calls. True when `devenv shell -- moon run resident:lint` passes.

## 3. The refusal's time and its end

- [ ] 3.1 Add `a_push_refused_again_for_the_same_reason` to `src/tests/health.rs`: the backend refuses each push with the same words and counts its refusals, and once it has refused a third push the health's refusal has the `since` that it had after the first. True when `devenv shell -- moon run resident:test-files -- a_push_refused_again_for_the_same_reason` passes.
- [ ] 3.2 Add `a_push_refused_for_a_new_reason` to `src/tests/health.rs`. True when `devenv shell -- moon run resident:test-files -- a_push_refused_for_a_new_reason` passes.
- [ ] 3.3 Add `a_refusal_whose_cause_is_fixed` to `src/tests/health.rs`. True when `devenv shell -- moon run resident:test-files -- a_refusal_whose_cause_is_fixed` passes.
- [ ] 3.4 Add `a_failure_after_a_refusal` to `src/tests/health.rs`, its second push failed with the tests' `push_fails`. True when `devenv shell -- moon run resident:test-files -- a_failure_after_a_refusal` passes.

## 4. What is no push refusal

- [ ] 4.1 Add `an_object_that_cannot_check_the_push_now` to `src/tests/health.rs`. True when `devenv shell -- moon run resident:test-files -- an_object_that_cannot_check_the_push_now` passes.
- [ ] 4.2 Add `words_that_name_an_event_of_no_push` to `src/tests/health.rs`. True when `devenv shell -- moon run resident:test-files -- words_that_name_an_event_of_no_push` passes.
- [ ] 4.3 Add `a_refused_note_with_a_text_of_its_own` to `src/tests/health.rs`, which looks for `private-text-1` in the push refusal's event, its reason and the health's debug form. True when `devenv shell -- moon run resident:test-files -- a_refused_note_with_a_text_of_its_own` passes.

## 5. A shut store, and the events that wait

- [ ] 5.1 Add `a_store_shut_while_its_push_is_refused` to `src/tests/health.rs`. True when `devenv shell -- moon run resident:test-files -- a_store_shut_while_its_push_is_refused` passes.
- [ ] 5.2 Add `two_notes_refused_until_the_cause_is_fixed` to `src/tests/health.rs`, which reads the store's notes while the backend refuses them and the backend's events once it takes them. True when `devenv shell -- moon run resident:test-files -- two_notes_refused_until_the_cause_is_fixed` passes.

## Workflow follow-up

- Archive the change with `openspec archive`, so that store-sync-health
  and store-sync hold their requirements.
