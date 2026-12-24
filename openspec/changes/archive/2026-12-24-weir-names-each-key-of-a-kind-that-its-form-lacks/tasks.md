# Tasks

`test-files` runs the tests of `weir-kinds` whose names hold the words after the last `--`. A filter that names no test passes, so each task's tests carry the names that its check gives. The new tests lie in `crates/weir-kinds/src/tests/unknown.rs`, which `tests/mod.rs` lists.

## 1. An unknown key and its suggestion

- [x] 1.1 `crates/weir-kinds/src/unknown.rs` holds `UnknownKey`, exported from `lib.rs`, with `table`, `key`, `is_table` and `suggestion`, and its `Display` is the field's path as `fields::field` spells it. One function turns a `sections` table, its path and its table's names into entries in name order, `is_table` true for a table alone. The suggestion follows the spec's rule by `weir_policy::closest`, which becomes public, with `weir-policy` in `crates/weir-kinds/Cargo.toml` and in the `dependsOn` of its `moon.yml`. `doc`, `note` and a key equal to a name get none. The test `a_suggestion_is_the_closest_name` is one table of cases that holds each key of the scenarios "Keys that are close to one of the format's" and "Keys that are close to none", and a tie. Verify: `devenv shell -- sluice exec bolt/every-tool-reads-a-condition-and-a-time-in-one-form -- moon run kinds:test-files -- a_suggestion_is_the_closest_name`.

## 2. The list of a simple kind and of settings

- [x] 2.1 `Kind::unknown_keys` gives the keys of the kind's own table, against its names and `elaboration`, and then those of each stage in the order written. `fix` and `max_fixes` on the kind's own table suggest `landing_fix` and `max_landing_fixes`. The tests cover each scenario of the spec `kinds` that a simple kind meets, with `sections` as before, and reuse the fixtures `the-fields-old-spellings.toml`, `unknown-field.toml` and `profiles.toml`. Verify: `devenv shell -- sluice exec bolt/every-tool-reads-a-condition-and-a-time-in-one-form -- moon run kinds:test-files -- tests::unknown::a_simple_kind`, with each test's name beginning `a_simple_kind`.
- [x] 2.2 `KindSettings::unknown_keys` gives each key of the settings' table but `agents`, suggesting from the names of a kind's own table in both formats, and none of the keys inside `agents`. Verify: `devenv shell -- sluice exec bolt/every-tool-reads-a-condition-and-a-time-in-one-form -- moon run kinds:test-files -- settings_give_their_unknown_keys`.

## 3. The list of a statechart kind

- [x] 3.1 `StatechartKind::unknown_keys` gives the keys of the kind's own table, each region, state, decision, effect and transition, at any depth and in the order that the spec `statechart-kinds` gives, each against its own table's names. The renamed keys of 2.1 are suggested here too. Tests cover the nine keys in order, the misspelled keys of a transition and a state, and `doc` and `note` on an effect. Verify: `devenv shell -- sluice exec bolt/every-tool-reads-a-condition-and-a-time-in-one-form -- moon run kinds:test-files -- tests::unknown::a_statechart_kind`, with each test's name beginning `a_statechart_kind`.
- [x] 3.2 An unnamed key of a state's `params`, of an effect's `args` or of an entry of `agents` is on no list and is returned as written. A `note` in a guard refuses the declaration naming that `when`, and a `note` on the transition is an unknown key of it. Verify: `devenv shell -- sluice exec bolt/every-tool-reads-a-condition-and-a-time-in-one-form -- moon run kinds:test-files -- what_is_no_unknown_key`.

## 4. A package, and every table

- [x] 4.1 `PackageKind::unknown_keys` gives its kind's list, in either format, and the package's identity and content hash are as before. Verify: `devenv shell -- sluice exec bolt/every-tool-reads-a-condition-and-a-time-in-one-form -- moon run kinds:test-files -- a_packages_kind_gives_its_unknown_keys`.
- [x] 4.2 One property test takes a simple kind and a statechart kind that hold every table of the format and no unnamed key, adds one generated key to one table chosen from a list of them all, and finds that key alone, with that table's path. The generated key is no name of the table, no retired key of a stage, and neither `stages` nor `regions` on a kind's own table, each of which the read judges. Before a key is added, both kinds give an empty list. Verify: `devenv shell -- sluice exec bolt/every-tool-reads-a-condition-and-a-time-in-one-form -- moon run kinds:test-files -- any_key_in_any_table_is_found_there`.

## 5. The crate's words

- [x] 5.1 The documentation of `lib.rs`, of `UnknownKey` and of each method says what the list holds, that weir refuses none of it, that the tool that runs the kind refuses a key but `doc` and `note`, that a table with no suggestion is another tool's, and that a key of `params` is on no list, each with its claim's slug. It names no tool of the family. Verify: `devenv shell -- sluice exec bolt/every-tool-reads-a-condition-and-a-time-in-one-form -- moon run kinds:lint`.
