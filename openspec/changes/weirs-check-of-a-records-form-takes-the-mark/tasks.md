# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. `weir-schema`'s unit tests are in
`crates/weir-schema/src/tests/`. Each new test is named for its scenario
in snake case, in the file that its task names. A project's `test-files`
task passes what follows `--` to the test runner. Each doc comment says
its point or names the claims it rests on, by the names design.md gives,
and no code, doc or test names a tool of the family. A generated file is
never edited by hand.

## 1. The mark in the form

- [x] 1.1 `crates/weir-schema/src/check.rs` reads `x-skippable` at the root of a store's event as design D1 says and gives `Event::skippable`. The keyword stands at that root alone. The docs of `Event`, `Form` and `form` say what the mark means, naming `each-event-is-critical-unless-its-schema-marks-it-skippable`. `src/tests/skippable.rs`, declared in `src/tests/mod.rs`, holds each scenario of store-schema's "An event's file can mark the event skippable", and `a_mark_beneath_the_root` and `a_mark_in_the_shared_definitions` of "A file uses only the keywords both sides write". Verify: `devenv shell -- moon run schema:test-files -- tests::skippable`.
- [x] 1.2 `src/tests/calls.rs` holds `a_body_marked_skippable`, of call-schema's one modified requirement: one refusal, at the body's root, that names `x-skippable`. Verify: `devenv shell -- moon run schema:test-files -- a_body_marked_skippable`.
- [x] 1.3 `crates/weir-schema/src/records.rs` leaves `x-skippable` out of a root's shape (design D4), and its docs say so. `src/tests/records.rs` holds `the_stores_own_mark`, of store-schema's "A copy is compared by its shape". Verify: `devenv shell -- moon run schema:test-files -- the_stores_own_mark`.

## 2. The mark in the generated code

- [x] 2.1 `crates/weir-schema/src/document.rs` takes `x-skippable` out of each event's schema and gives a store's document `skippable` (design D2), its docs saying so. `crates/weir-schema/tests/fixtures/notes/schema/v1/NoteArchived.schema.json` holds `"x-skippable": true` after its `x-permission`. `a_stores_schema_read_as_a_schema_of_calls` in `src/tests/calls.rs` counts that file's second refusal. `packages/schema-effect/test/notes/documents.json` is written again by the test below with `WEIR_SCHEMA_WRITE=1`, and the documents of the test schema of calls do not change. Verify: `devenv shell -- moon run schema:test-files -- the_documents` and `devenv shell -- moon run schema:test-files -- a_stores_schema_read_as_a_schema_of_calls`.
- [x] 2.2 `crates/weir-schema/src/rust.rs` writes `SKIPPABLE` into a store's `mod.rs` and not into that of calls (design D2). The generated doc of the list says that a reader that does not know one of these events may pass over it, and that every other event is critical. `crates/weir-schema/tests/fixtures/notes/rust` is written again by `the_rust_is_the_committed_one` with `WEIR_SCHEMA_WRITE=1`, and `tests/fixtures/greetings/rust` does not change. `src/tests/rust.rs` holds `no_event_marked` and `a_mark_put_on_alone`, of schema-generation's "The Rust lists the events marked skippable". Verify: `devenv shell -- moon run schema:test-files -- tests::rust` and `devenv shell -- moon run schema:test-files -- the_rust_of_calls_is_the_committed_one`.
- [x] 2.3 `crates/weir-schema/tests/livestore.rs` holds `the_test_schemas_marked_events`, which reads the list from the generated Rust as built. Verify: `devenv shell -- moon run schema:test-files -- --test livestore the_test_schemas_marked_events`.
- [x] 2.4 `packages/schema-effect/src/emit.ts` reads `skippable` in `StoreDocument` and exports it from each `v<N>.ts` of a store after `permissions`, in the same form, its docs saying what it holds. `packages/schema-effect/test/notes/v1.ts` and `v2.ts` are written again by the emitter's test with `WEIR_SCHEMA_WRITE=1`. `test/emit.test.ts` gains "writes the map of marks", which holds the `skippable` of both versions to the events' files and to the values that the scenario gives. Verify: `devenv shell -- moon run schema-effect:test-files -- test/emit.test.ts` and `devenv shell -- moon run schema-effect:typecheck`.
- [x] 2.5 `crates/weir-schema/emitter/emit.mjs` is a fresh bundle of the emitter, written by `pnpm run bundle` in `packages/schema-effect`. Verify: `devenv shell -- moon run schema-effect:bundle`.
- [x] 2.6 `crates/weir-resident/tests/fixtures/test-store/rust` is written again by `weir schema gen` from the `schema` folder beside it, as its test's words say. Verify: `devenv shell -- moon run resident:test-files -- the_test_stores_committed_rust`.
- [x] 2.7 `crates/weir-ledger/src/events` is written again by `weir schema gen` from `$WEIR_PUBLISHED_SCHEMAS/stores/ledger`, read in weir's shell. Verify: `devenv shell -- moon run ledger:test-files -- the_committed_rust`.
- [x] 2.8 The crate doc of `crates/weir-schema/src/lib.rs`, the description in its `Cargo.toml` and its line of `README.md` name the skippable mark beside the permission: read from the event's file, and given in the Rust and in the TypeScript. Verify: `devenv shell -- moon run schema:lint`.

## 3. The mark of a stable event

- [ ] 3.1 `src/tests/stable_mark.rs`, declared in `src/tests/mod.rs`, holds one table with a case for each scenario of stable-schema-versions' "A stable event's mark never changes", each named as its scenario, with the lines of the changes and of the growths that the check gives. The docs of `stable.rs` say that a mark put on or taken off is a change, naming `a-released-schema-version-only-grows`, and its code stays as it is (design D3). Verify: `devenv shell -- moon run schema:test-files -- tests::stable_mark`.
- [ ] 3.2 `src/tests/grown.rs` gives its model of an event a mark, writes it into the file's bytes as `"x-skippable": true`, gains an edit that puts it on or takes it off, and has its oracle call a changed mark no growth. Its doc and those of the two property tests name the mark. Verify: `devenv shell -- moon run schema:test-files -- any_two_folders` and `devenv shell -- moon run schema:test-files -- any_two_sets`.
- [ ] 3.3 `each_kind_of_difference` in `src/tests/set_compare.rs` holds the cases "A mark put on a stable event" and "A mark taken off a stable event", of schema-sets' "Each change of a stable version is named". Verify: `devenv shell -- moon run schema:test-files -- each_kind_of_difference`.
- [ ] 3.4 `crates/weir-schema/tests/sets.rs` holds `publish_a_set_that_holds_a_marked_event`, of schema-sets' "A publish is one commit whose tree is the set". Verify: `devenv shell -- moon run schema:test-files -- --test sets publish_a_set_that_holds_a_marked_event`.
- [ ] 3.5 `crates/weir-schema/tests/sets.rs` holds `stable_a_mark_put_on_a_stable_event`, of schema-sets' "A publish onto stable is checked on the tip it lands on". Verify: `devenv shell -- moon run schema:test-files -- --test sets stable_a_mark_put_on_a_stable_event`.
