# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its spec. Each test holds the scenario whose name it
takes in snake case. The project `ledger`'s `test-files` task passes
what follows `--` to `cargo test -p weir-ledger`, so `-- <path>` runs
the tests whose path holds it, and each task leaves the crate and all
its tests building. Each doc comment says its point or names the claims
it rests on, by the names that design.md gives
(`a-code-comment-says-its-point-or-names-a-claim`). No code, doc or test
names a tool of the family
(`weirs-code-names-no-tool-of-the-family-and-no-source`). No file under
`crates/weir-ledger/src/events/` changes.

## 1. The reader's classes

- [x] 1.1 `crates/weir-ledger/src/teams.rs` classes each event of the
  ledger's definition as design decisions 1 and 2 give it: it imports
  `livestore_schema::Event` as `Defined` and `crate::events::{v1, v2, v3, Event}`;
  it holds the `pub(crate)` enum `Class`, `Team` or `Nothing`, and the
  `pub(crate)` table `EVENTS`, each of the 21 events of
  `events::NAMES` in that order as `(<vN::Name as Defined>::NAME, class)`,
  the five events of version 3 `Class::Team` and every other
  `Class::Nothing`; the `pub(crate)` function `team_events()` gives the
  names of the class `Team` in the table's order, and `Teams::read`
  passes them to `OpenStore::events`. `TEAM_EVENTS` is gone, and no
  string of `teams.rs` spells an event's name. `change_of` has no
  wildcard: its five team arms stay, and one arm names each of the
  sixteen other variants of `Event` and gives none. The doc comments of
  `Class`, `EVENTS`, `team_events`, `Teams::read` and `change_of`, and
  the paragraph on [`Teams`] in `crates/weir-ledger/src/lib.rs`, say
  that the reader names each event by the generated definition and
  classes each event of it, naming
  `a-reader-names-each-event-by-its-stores-generated-definition`. True
  when `devenv shell -- moon run ledger:lint` passes and
  `devenv shell -- moon run ledger:test-files -- tests::read` passes.
- [x] 1.2 `crates/weir-ledger/src/tests/teams.rs` holds
  `the_readers_classes_of_events`, the spec's scenario "The reader's
  classes of events", as design decision 3 gives it: the names of
  `EVENTS`, in order, equal `events::NAMES`, and `team_events()` equals
  the names `v<N>.<Name>` of version 3 of `ledger_schema()`, formed as
  `tests::events::the_team_events` forms them. True when
  `devenv shell -- moon run ledger:test-files -- tests::teams::the_readers_classes_of_events`
  passes.

## 2. The crate's tests name each event by its generated name

- [ ] 2.1 `crates/weir-ledger/src/tests/teams.rs` names each event by
  its generated name, as design decision 5 gives it: `make`, `add`,
  `take`, `rename`, `remove` and `sequence` give
  `<v3::… as Defined>::NAME` with their arguments, `by_the_rule`
  compares each entry's name with those constants and has no string of
  an event's name, and each assertion of a refusal's event, in
  `an_event_that_fails_its_check` and the tests that call
  `assert_refused`, names the constant. No string of the file spells a
  `v<N>.<Name>`. True when
  `devenv shell -- moon run ledger:test-files -- tests::teams` passes
  and `devenv shell -- moon run ledger:lint` passes.
- [ ] 2.2 `crates/weir-ledger/src/tests/read.rs` names each event by its
  generated name: `release_with_m1` commits `v3::TeamMade` and
  `v3::TeamMemberAdded` by their `Defined::NAME`, the test of the tool's
  own schema asserts the names that its table holds against those
  constants, and `a_copy_with_no_team_event` commits and selects
  `v1::DriveStarted` by its constant. No string of the file spells a
  `v<N>.<Name>`. True when
  `devenv shell -- moon run ledger:test-files -- tests::read` passes
  and `devenv shell -- moon run ledger:lint` passes.
- [ ] 2.3 `crates/weir-ledger/src/tests/opening.rs`'s
  `a_host_writes_no_team_event` reads its `TeamMade` by
  `<v3::TeamMade as Defined>::NAME`, and no string of the file spells a
  `v<N>.<Name>`. True when
  `devenv shell -- moon run ledger:test-files -- tests::opening` passes
  and `devenv shell -- moon run ledger:lint` passes.
