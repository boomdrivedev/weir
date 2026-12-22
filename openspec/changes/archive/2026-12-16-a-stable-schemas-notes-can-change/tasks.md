# Tasks

One agent works these in order, reading this change (proposal, design,
specs). A test named for a scenario holds the scenario of that name. Each
check runs as written, through the shell. A project's `test-files` task
passes what follows `--` to its `cargo test -p <crate>`. Each doc that
rests on a claim names it, by the names design.md gives. No doc or test
names a tool of the family
(`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`).

## 1. The stable check compares each schema with its notes taken out

- [x] 1.1 In `crates/weir-schema/src/check.rs`, `NAMED_SCHEMAS`, `ONE_SCHEMA` and `VARIANTS` name the keywords whose values are schemas, and `subschemas` reads them, as design decision 3 gives it. In `src/stable.rs`, `object` takes each note of `NOTES`, `description`, `examples` and `$comment`, out of the file's schema and each schema beneath it, as design decisions 1 and 2 give it. The docs of the module, `object`, `held` and the paragraph of `src/lib.rs` on the stable check say that a change of a note alone is no difference, naming `a-released-schema-version-only-grows`. True when `devenv shell -- moon run schema:format`, `devenv shell -- moon run schema:lint` and `devenv shell -- moon run schema:typecheck` each pass.
- [x] 1.2 A new module `src/tests/stable_notes.rs`, declared in `src/tests/mod.rs`, holds one table, `each_note_that_can_change`, with a row for each scenario of the stable-schema-versions requirement "A schema's notes can change" (`wrong-input-is-one-table-of-cases-for-each-input`). True when `devenv shell -- moon run schema:test-files -- --lib tests::stable_notes::each_note_that_can_change` passes.
- [x] 1.3 In `src/tests/stable_growth.rs`, the row "A description changed beside a property added" of `each_way_a_file_grows` passes with the growth of the property `summary`; in `src/tests/stable_folder.rs`, the row "The shared definitions changed" of `each_kind_of_difference` changes the `type` of the definition `text`. True when `devenv shell -- moon run schema:test-files -- --lib tests::stable_growth::each_way_a_file_grows` and `devenv shell -- moon run schema:test-files -- --lib tests::stable_folder::each_kind_of_difference` each pass.
- [x] 1.4 `src/tests/grown.rs` gives each event, shared definitions, property and definition notes or none, names a property `description` and a definition `examples`, and makes an edit `ChangeNote` that changes the notes of an event, of shared definitions, or of one property or definition; its oracle compares the models without their notes, as design decision 5 gives it. The module docs of `src/tests/stable_property.rs` and `src/tests/set_property.rs` say that they generate notes and change them. True when `devenv shell -- moon run schema:test-files -- --lib tests::stable_property::any_two_folders` and `devenv shell -- moon run schema:test-files -- --lib tests::set_property::any_two_sets` each pass.

## 2. The set compare passes a stable event whose notes alone changed

- [x] 2.1 In `src/tests/set_compare.rs`, the table `each_kind_of_difference` holds a row "A stable event's notes changed", naming no change and no growth; the module's doc says that a change of a note alone is no change. True when `devenv shell -- moon run schema:test-files -- --lib tests::set_compare::each_kind_of_difference` passes.
