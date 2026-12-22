# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. Each new test is named for its scenario in
snake case. A project's `test-files` task passes what follows `--` to
`cargo test -p weir-kinds`; a run that finds no test proves nothing, so
read that it ran the ones named. Each doc that rests on a claim names it,
and no code, doc or test names a tool of the family. Leave
`starts_unready` of the statechart format as it is, in code, docs and
tests.

## 1. The key in both formats

- [ ] 1.1 `crates/weir-kinds/src/kinds.rs` reads `change_reader` of a simple kind through `read_change_reader`, as design D1 to D3 say: the public field on `Kind`, the key in `KIND_FIELDS` and `DECLARING_FIELDS`, read after `max_landing_fixes`. The docs of the field, of the function and of `read_kinds` say what the name is, that none is returned as none, and that the plugin is the reader's to find. A new module `src/tests/change_reader.rs`, declared in `src/tests/mod.rs`, holds in its inner module `simple` each scenario of kinds' "A kind may name its change reader", "A change reader left out is returned left out" and "A change reader is a plugin's name" but the one of any text, with `a_change_reader_refused_after_the_kinds_other_fields` and `agents_beside_a_change_reader_with_no_stages`. True when `devenv shell -- moon run kinds:test-files -- tests::change_reader::simple` passes.
- [ ] 1.2 `crates/weir-kinds/src/statechart.rs` reads the same key of a statechart kind through the same function, read last: the public field on `StatechartKind`, the key in `KIND_FIELDS`, which becomes a slice (design D4), and the walk's order in the doc of `read_statechart_kind`. `src/tests/change_reader.rs` holds in its inner module `statechart` both scenarios of statechart-kinds' "A statechart kind names its change reader by a plugin's name" and `a_statechart_kinds_change_reader_is_refused_last`. True when `devenv shell -- moon run kinds:test-files -- tests::change_reader::statechart` passes.
- [ ] 1.3 In `crates/weir-kinds/src/tests/statechart.rs`, `a_statechart_kind_reads_with_every_field` declares `change_reader = "openspec"` and reads it, with `owner` alone unread, and `a_statechart_kinds_fields_left_out` reads none. `a_regions_states_refused_beside_its_initial` is new and holds the scenario of that name, with no change to the walk of a region. True when `devenv shell -- moon run kinds:test-files -- tests::statechart::a_statechart_kind` and `devenv shell -- moon run kinds:test-files -- a_regions_states_refused_beside_its_initial` pass.
- [ ] 1.4 `src/tests/change_reader.rs` holds `any_text_is_read_or_refused_by_the_one_rule_of_a_name`, a `proptest` over both formats that gives any text, written as a TOML string, and texts of a name's characters alone, and holds each read to `check_name`. True when `devenv shell -- moon run kinds:test-files -- any_text_is_read_or_refused_by_the_one_rule_of_a_name` passes.
- [ ] 1.5 The crate doc in `crates/weir-kinds/src/lib.rs` says that a kind of either format may name its change reader by the plugin that gives it, that a kind that names none reads no change, and that finding the plugin is the caller's, naming `a-kind-names-its-change-reader-by-the-plugin-that-gives-it`. True when `devenv shell -- moon run kinds:lint` passes.

## 2. The package and the lock

- [ ] 2.1 `crates/weir-kinds/src/tests/package_dir.rs` holds both scenarios of kind-packages' "A package names its change reader by a plugin's name and no part of it", as `a_package_of_a_kind_that_names_its_change_reader` over a package of each format and `a_package_that_names_a_change_reader_by_a_path`. The doc of `crates/weir-kinds/src/package.rs` says that the name is no part of the package (design D5). True when `devenv shell -- moon run kinds:test-files -- change_reader_by_a_path` and `devenv shell -- moon run kinds:test-files -- a_package_of_a_kind_that_names_its_change_reader` pass.
- [ ] 2.2 `crates/weir-kinds/src/tests/lock.rs` holds both scenarios of kind-locks' "A lock records nothing of a kind's change reader", as `a_locked_kind_that_names_its_change_reader` and `a_change_reader_changed_in_a_locked_package`. The doc of `crates/weir-kinds/src/lock.rs` says that a lock records nothing of the plugin (design D5). True when `devenv shell -- moon run kinds:test-files -- tests::lock` passes.

## 3. The pack's cases

- [ ] 3.1 In `crates/weir-kinds/src/tests/pack.rs`, `ExpectKind` and `ExpectStatechart` take `change_reader`, left out where the kind names none, and `kind_differences` and `statechart_differences` hold the kind read to it. `a_case_whose_kind_differs_in_its_change_reader_is_named` holds the scenario of that name over a case of each format. True when `devenv shell -- moon run kinds:test-files -- a_case_whose_kind_differs_in_its_change_reader_is_named` passes.
- [ ] 3.2 `pack/kinds/every-field-of-a-kind/case.toml` and `pack/kinds/every-field-of-a-statechart-kind/case.toml` declare `change_reader = "openspec"` and expect it. `pack/kinds/a-package-of-a-kind-that-names-its-change-reader/case.toml` holds `acme/propose@1`, a simple kind with one stage, its prompt and the change reader `openspec`, and expects its content hash, computed apart from the crate as kind-packages gives it. `pack/kinds/a-change-reader-that-is-no-plugins-name/case.toml` holds a simple kind and a statechart kind that each name a path, and expects each kind's `change_reader` refused. Each new case says its point in a comment, names its claim, and cites in `satisfies` the clauses that its nearest neighbours cite. `the_cases_of_a_change_reader` in `src/tests/pack.rs` holds the scenario of that name. True when `devenv shell -- moon run kinds:test-files -- the_cases_of_a_change_reader` passes and, with the four files staged, `devenv shell -- moon run root:lint-toml` passes.

## Workflow follow-up

- The verify stage runs the gate's layers once, after every task is done.
- Archive the change with `openspec archive`, so that the four specs hold
  its requirements.
