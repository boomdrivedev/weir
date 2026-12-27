# Tasks

One agent works these in order, after reading this change: its proposal, its design and its specs. Each new test is named for its scenario in snake case, unless a task names it. `words:test-files` and `resident:test-files` pass what follows `--` to `cargo test` of `weir-words` and `weir-resident`. A run that finds no test proves nothing, so read that it ran the ones named. No code, doc or test names a tool of the family, and each made-up token is joined from two pieces, as the tests there do.

## 1. The line of a secret

- [ ] 1.1 `crates/weir-words/src/lib.rs` has `line_of`, as design decision 4 says, with its doc. `src/tests/find.rs` holds `line_of_a_secret`, `line_of_a_private_keys_block` and `line_of_no_secret`, the three scenarios of "weir says on which line a secret opens", and `line_of_a_path_and_of_a_mixed_run`, which asks for the other two of `Held`. True when `devenv shell -- sluice exec bolt/weir-next -- moon run words:test-files -- tests::find::line_of` passes.
- [ ] 1.2 The Rust of `weir-words` is formatted with `devenv shell -- cargo fmt -p weir-words` and lint-clean. True when `devenv shell -- sluice exec bolt/weir-next -- moon run words:lint` passes.
- [ ] 1.3 `Unfit::Secret` in `crates/weir-resident/src/check.rs` holds `line`, and its words are those of design decision 3. The helper `secret` in `src/tests/checked/mod.rs` gives line 1, and one beside it takes the line. The test in `src/tests/check.rs` that reads the variant reads its line too. `src/tests/checked/words.rs` holds `a_secret_on_a_later_line`, which reads the whole words of the refusal. True when `devenv shell -- sluice exec bolt/weir-next -- moon run resident:test-files -- tests::checked::words` and `devenv shell -- sluice exec bolt/weir-next -- moon run resident:test-files -- a_secret_in_a_property_that_the_version_lacks` pass.
- [ ] 1.4 In a field for an identifier the line is that of a form that counts there. `src/tests/checked/fields.rs` holds `a_token_below_a_mixed_run_in_a_named_field`: a mixed run on line 1 and a token on line 2 of `/root` give line 2. True when `devenv shell -- sluice exec bolt/weir-next -- moon run resident:test-files -- a_token_below_a_mixed_run_in_a_named_field` passes.

## 2. Words that somebody wrote for others

- [ ] 2.1 `Fields` has `written`, in its `Debug` too, and the check reads it as design decisions 1 and 2 say. A new module of tests, `src/tests/checked/written.rs`, holds `words_that_name_paths`, `a_path_in_what_the_tool_writes_by_itself`, `each_item_of_a_list`, `a_token_in_written_words`, `a_mixed_run_in_written_words` and `a_field_named_twice`. The first reads the text back from the store's table. True when `devenv shell -- sluice exec bolt/weir-next -- moon run resident:test-files -- tests::checked::written` passes.
- [ ] 2.2 A store that can sync takes such words and sends them. `written.rs` also holds `written_words_in_a_store_that_syncs`, over the kit's fake cloud on a runtime with a real clock, as `the_syncs_state` in `src/tests/log.rs` opens it. It names `/id` and `/text` of `v1.NoteWritten` as written and commits a note whose `id` is a path, since `Cloud::log` gives back each note's id. True when `devenv shell -- sluice exec bolt/weir-next -- moon run resident:test-files -- written_words_in_a_store_that_syncs` passes.

## 3. The crate's own words

- [ ] 3.1 The docs say what the code does. In `check.rs`: the module's, that of `Fields` and its `paths`, `folders` and `written`, that of `Unfit`, and the third step of `check`. In `src/lib.rs`: the part on the check. In `src/store.rs`: the module's and that of `Opening::fields`. In `src/kit/mod.rs`: that of `store_with`. Each that lists the kinds of field lists this one, and each that says what a refusal names says the line of a secret. The Rust of `weir-resident` is formatted with `devenv shell -- cargo fmt -p weir-resident` and lint-clean. True when `devenv shell -- sluice exec bolt/weir-next -- moon run resident:lint` passes.

## Workflow follow-up

- The verify stage runs the gate's layers once, after every task is done.
- Archive the change with `openspec archive`, so that `checked-events` and `clean-words` hold its requirements.
