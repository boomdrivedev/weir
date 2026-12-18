# Proposal

## Why

A reader of a store's events takes each event's name from the
definition that weir generates from the store's schema, and a reader or
a test that selects events by name holds its selection to the
definition's list of names in a test
(`a-reader-names-each-event-by-its-stores-generated-definition@0f28ed886071`).
weir's ledger reader spells its own: `TEAM_EVENTS` in
`crates/weir-ledger/src/teams.rs` lists the five team events as strings,
`"v3.TeamMade"` and the rest, and the fold's `change_of` passes over
every other event through a wildcard. The review that found this claim's
breaches named weir's ledger reader among them. A renamed event, or a
new event of the ledger's definition, would pass the reader's build and
its tests, and the reader would read no team in silence. The crate's
tests make their events with the same spelling, so they hold the reader
to itself and not to the ledger.

## What Changes

- **The reader classes each event of the ledger's definition.** One
  table in `teams.rs` holds each event of the generated definition by
  its generated name, `<v3::TeamMade as livestore_schema::Event>::NAME`
  and the like, each with its class: a team event that the read reads,
  or an event that carries nothing for the teams. `Teams::read` selects
  the copy's log by the team class of that table, and spells no name.
- **The fold names every event of the definition.** `change_of` matches
  each variant of the generated `Event`, with no wildcard: the five team
  variants give their change, and every other variant gives none. A
  renamed event, or a new one, fails the crate's build until the reader
  classes it.
- **A test holds the classes to the definition.** The test
  `the_readers_classes_of_events` holds that the table names each name
  of the generated list `events::NAMES` once and no other, and that the
  team class is the events of version 3 of the pinned schema.
- **The crate's tests name each event by its generated name.** The
  tests of `teams.rs`, `read.rs` and `opening.rs` under
  `crates/weir-ledger/src/tests/` make, select, commit and assert each
  event by the generated struct's name, and the independent rule of the
  property test matches on those names too. No test of the crate spells
  a `v<N>.<Name>`.

No other code of weir matches a store's event by a name it spells:
design decision 4 surveys each match on an event name in weir and why
each stands.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `ledger-teams`: a requirement that weir names each ledger event by the
  generated definition and classes each event of it, with the scenario
  "The reader's classes of events".

## Impact

- `crates/weir-ledger/src/teams.rs`: the table of the reader's classes,
  the selection taken from it, the exhaustive `change_of`, and their
  doc comments.
- `crates/weir-ledger/src/tests/teams.rs`, `tests/read.rs` and
  `tests/opening.rs`: each event named by its generated name, and the
  new test of the classes.
- `openspec/specs/ledger-teams/spec.md`, through this change's delta.
- No schema, generated file, public API, dependency or moon task
  changes. No claim is proposed: the rule is
  `a-reader-names-each-event-by-its-stores-generated-definition`, and
  the table and the match are what this change builds.
