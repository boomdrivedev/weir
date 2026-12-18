# Verify

The verification of `weirs-ledger-reads-each-event-by-its-generated-name`
on `change/weirs-ledger-reads-each-event-by-its-generated-name` at
`0c5b735d`, cut from `bolt/weirs-ledger-names-events-from-its-generated-events`
at `be46d1e`. Verdict: the checks pass and the work meets the change.
The change is ready to archive.

## The checks

`sluice exec bolt/weirs-ledger-names-events-from-its-generated-events`,
run once with no command after it, ran the checks that the head's
changes affect since `be46d1e`. All 5 tasks passed, and sluice recorded
their results under their keys for `0c5b735`:

| task | outcome |
|---|---|
| `root:format` | passed, 853 files formatted, 0 changed |
| `root:lint-yaml` | passed |
| `ledger:format` | passed |
| `ledger:lint` (`cargo clippy -p weir-ledger --all-targets -- -D warnings`) | passed |
| `ledger:typecheck` (`cargo check -p weir-ledger --all-targets`) | passed |

The lint and the typecheck build every target of the crate, so every
test that the change touches builds.

## OpenSpec

- `openspec instructions apply --change weirs-ledger-reads-each-event-by-its-generated-name --json`
  reads 5 of 5 tasks complete, with the state `all_done`.
- `openspec validate weirs-ledger-reads-each-event-by-its-generated-name --strict`
  says the change is valid.

## The tasks against the work

- **1.1** `crates/weir-ledger/src/teams.rs` imports
  `livestore_schema::Event` as `Defined` and `crate::events::{v1, v2, v3, Event}`.
  It holds the `pub(crate)` enum `Class` (`Team`, `Nothing`) and the
  `pub(crate)` table `EVENTS: [(&str, Class); 21]`. Each entry is
  `<vN::Name as Defined>::NAME`, in the order of `events::NAMES`. The 5
  events of version 3 are `Class::Team` and the 16 others are
  `Class::Nothing`. `team_events()` filters the table by `Class::Team`.
  `Teams::read` passes `&team_events()` to `OpenStore::events`.
  `TEAM_EVENTS` is gone from the tree. No string in `teams.rs` spells an
  event's name. `change_of` keeps its 5 team arms. Its wildcard becomes
  one arm that names each of the 16 other variants of the generated
  `Event`, as `crates/weir-ledger/src/events/mod.rs` lists them. The doc
  comments of `Class`, `EVENTS`, `team_events`, `Teams::read` and
  `change_of`, and the paragraph on `Teams` in `lib.rs`, say their point
  and name
  `a-reader-names-each-event-by-its-stores-generated-definition`.
- **1.2** `tests::teams::the_readers_classes_of_events` checks 2 things.
  The names of `EVENTS`, in order, equal `events::NAMES`. And
  `team_events()` equals the `v<N>.<Name>` of each event of version 3
  of `ledger_schema()`, formed the same way as in
  `tests::events::the_team_events`.
- **2.1** In `tests/teams.rs`, `make`, `add`, `take`, `rename`,
  `remove` and `sequence` give `<v3::… as Defined>::NAME`. `by_the_rule`
  matches on those constants. Each assertion of a refusal's event names
  the constant, in `an_event_that_fails_its_check` and in each call to
  `assert_refused`.
- **2.2** In `tests/read.rs`, `release_with_m1` commits by the
  constants of `v3::TeamMade` and `v3::TeamMemberAdded`. The test of the
  tool's own schema asserts its table's names against those constants.
  `a_copy_with_no_team_event` commits and selects `v1::DriveStarted` by
  its constant.
- **2.3** In `tests/opening.rs`, `a_host_writes_no_team_event` reads its
  `TeamMade` by `<v3::TeamMade as Defined>::NAME`.

A search for a string literal `"v<N>.<Name>"` in `teams.rs`, `lib.rs`
and the three test files finds none. No file under
`crates/weir-ledger/src/events/` changes.

## The spec against the work

`ledger-teams` gains one requirement, "weir names each ledger event by
the generated definition":

- *Takes each name from the generated Rust and never spells one.* Each
  name in `EVENTS` is a generated struct's `NAME`. `change_of` matches
  the generated `Event`. No reader code holds a name string.
- *Classes each event as a team event, or as an event that carries
  nothing for the teams.* `EVENTS` classes all 21 events of the
  definition, and `change_of` names all 21 variants with no wildcard.
- *Reads the copy's log for the team events alone.* `Teams::read`
  selects by `team_events()`, the table's `Class::Team`.
- *Scenario "The reader's classes of events".* The test
  `the_readers_classes_of_events` holds the table to `events::NAMES`.
  This means that each name of the list is in exactly one class and that
  no class holds a name that the list lacks. The test also holds the
  team class to version 3 of the pinned `stores/ledger`. The test
  passes: `moon run ledger:test-files -- tests::teams::the_readers_classes_of_events`
  gives 1 passed, 0 failed. This verification ran that one test only,
  because the gate's checks run no test.

The requirements that `ledger-teams` already holds do not change, and
the diff does not change what `Teams::read` and `Teams::fold` give,
refuse or name.

## The claims

`boom query --path weir:crates/weir-ledger/src/teams.rs` gives
`a-reader-names-each-event-by-its-stores-generated-definition@0f28ed886071`,
the rule that the change applies,
`a-code-comment-says-its-point-or-names-a-claim@78105795d12c`, and
`weirs-code-names-no-tool-of-the-family-and-no-source@3e9d1926a474`.
The work holds each one. The change proposes no claim, and it needs
none.
