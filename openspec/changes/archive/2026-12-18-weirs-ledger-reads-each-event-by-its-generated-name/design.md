# Design

## Context

See proposal.md, Why. `weir-ledger` today:

- `src/events/`, which weir's generator writes from `stores/ledger` of
  the pinned published schemas and `tests::events::the_committed_rust`
  holds byte for byte: one struct per event, each deriving
  `livestore_schema::Event`, whose associated constant `NAME` is the
  event's name, `v<N>.<Name>`; the enum `Event`, one variant per event,
  `<Name>` in its lowest version and `V<N><Name>` in each later one;
  `Event::read(name, args)`, which reads an event only once it passes
  its check; and `NAMES`, each name of the definition by version and
  then by name, 21 of them at versions 1, 2 and 3.
- `src/teams.rs`: `TEAM_EVENTS`, the five team events of version 3
  spelled as strings; `Teams::read`, which asks the copy's log for those
  names through `OpenStore::events`; `Teams::fold`, which reads each
  entry through `Event::read` and folds what `change_of` gives; and
  `change_of`, which matches the five team variants and passes over
  every other through `_`.
- `src/tests/teams.rs`, `read.rs` and `opening.rs` make, commit, select
  and assert events by the same strings, and the property test's
  independent rule, `by_the_rule`, matches on them.
  `tests::events::the_team_events` holds the pinned schema to the bare
  names that the spec's scenario "The team events" states.

Claims in Boom that this design relies on. `boom query --path` gives
the repository's rules for `crates/weir-ledger/src/teams.rs` and the
tests beside it, and no claim of a context; these are the ones that
bear on the change:

- `a-reader-names-each-event-by-its-stores-generated-definition@0f28ed886071`:
  the rule this change applies, and its list of what breaks it and what
  does not.
- `each-stores-events-have-one-schema-and-one-generator@fdb635162496`:
  the generated Rust is the ledger's one definition.
- `a-stores-generated-event-is-checked-and-names-a-later-version-in-its-variant@53fa238b6479`:
  a later version's event is a new variant, `V<N><Name>`, so a match
  with no wildcard fails on it.
- `weir-reads-the-hosts-copy-of-the-ledger-for-every-tool@5adddd8af51f`:
  every tool that counts approvals reads teams through this reader.
- `weir-gives-nothing-from-a-ledger-copy-whose-events-do-not-fold@ff4442467cd2`:
  the fold still reads each entry it is given through its check, and
  refuses the copy at the first that fails.
- `a-rule-over-every-input-is-one-property-test@e907c4f925b9`: the rule
  of a team's members stays one property test.
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c` and
  `weirs-code-names-no-tool-of-the-family-and-no-source@3e9d1926a474`:
  each new doc comment names its claim, and `tests::names` still reads
  every file the change touches.

## Goals / Non-Goals

**Goals:**

- Every name of a ledger event in the crate's code and tests is the
  generated `NAME` of the event's struct, or a variant of the generated
  `Event`, so that a renamed event fails the build.
- The reader classes each event of the definition, and a test holds the
  classes, and the selection that `Teams::read` makes from them, to the
  definition's list of names.

**Non-Goals:**

- An event of a version that the definition lacks. What a reader does
  with it is `each-event-is-critical-unless-its-schema-marks-it-skippable@a3950ca45c87`'s,
  and no part of this change.
- The readers of other tools that the same review named, boom's judge,
  flume, rollway, millpond and the cloud: each is its own unit in its
  own repository.
- Any change to what `Teams::read` and `Teams::fold` give, refuse or
  name. The behaviour of the requirements already in `ledger-teams`
  stays as it is.

## Decisions

### 1. One table of the reader's classes, by generated name

`teams.rs` holds one table, in the order of `events::NAMES`, of each
event of the definition with its class:

```rust
/// How the read classes an event of the ledger's definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Class {
    /// A team event, which the read asks the copy's log for.
    Team,
    /// An event that carries nothing for the teams.
    Nothing,
}

/// Each event of the ledger's definition, by its generated name, with
/// its class (a-reader-names-each-event-by-its-stores-generated-definition).
pub(crate) const EVENTS: [(&str, Class); 21] = [
    (<v1::DriveStarted as Defined>::NAME, Class::Nothing),
    // … each event of versions 1 and 2, `Class::Nothing` …
    (<v3::TeamMade as Defined>::NAME, Class::Team),
    // … the four other events of version 3, `Class::Team` …
];
```

`Defined` is `livestore_schema::Event`, imported under that name as
`tests::read` already does, beside the generated `Event`. A
`pub(crate)` function, `team_events()`, gives the names of the class
`Team` in the table's order, and `Teams::read` passes them to
`OpenStore::events`. `TEAM_EVENTS` and every string of an event's name
leave `teams.rs`.

A renamed event's struct no longer has the name that the table writes,
so the build fails. A new event of the definition lengthens `NAMES`,
and the test of decision 3 fails until the table classes it.

Alternatives considered:

- Two arrays, one per class. The array of events that carry nothing
  would be read by the test alone: the library's own build would warn
  of it as dead code, which `ledger:lint` refuses, and marking it
  `#[cfg(test)]` makes it the test's statement of the class, not the
  reader's.
- The class of each event read off `change_of`, with no table. The test
  would need an instance of every event, and the ledger's schema holds
  examples that no check holds to pass, so the test would rest on data
  that nothing keeps valid.
- Only the read class, with every other name of `NAMES` taken as
  carrying nothing. The test would then hold nothing: a new team event
  would fall into "nothing" in silence, which is what the claim's
  "what breaks it" forbids.

### 2. `change_of` names every variant of the generated `Event`

`change_of` keeps its five team arms and replaces `_ => return None`
with one arm that names each of the sixteen other variants and gives
none. A new event of the definition, a later version's `V<N><Name>`
among them, fails the build until `change_of` classes it, and a renamed
event fails it at its arm. `Teams::fold` keeps reading each entry
through `Event::read` first, so an entry that fails its check refuses
the copy as before.

Alternative considered: keep the wildcard and rely on the test of
decision 3. A new team event would then build, and only the test would
show it; the compiler can say it first, at no cost.

### 3. The test of the reader's classes

`src/tests/teams.rs` holds `the_readers_classes_of_events`, the spec's
scenario "The reader's classes of events":

- the names of `EVENTS`, in order, equal `events::NAMES`, so each name
  of the definition is in the table once and in exactly one class, and
  the table holds no other;
- `team_events()` equals the names of version 3 of the pinned copy's
  `stores/ledger`, each `v<N>.<Name>` from `ledger_schema()`, as
  `tests::events::the_team_events` forms them.

The second part holds the selection that `Teams::read` makes, not only
the table, to the definition and to the schema. It reads the pinned
copy, so, like the tests of `tests::events`, it fails outside weir's
shell, naming `WEIR_PUBLISHED_SCHEMAS`.

### 4. Every other match on an event name in weir

A survey of every match on an event's name in the repository's code and
tests, outside the ledger's reader and its tests, finds none that this
change must alter:

- **Generated definitions.** `crates/weir-ledger/src/events/`,
  `crates/weir-attach/src/bodies/`,
  `crates/weir-resident/tests/fixtures/test-store/rust/`,
  `crates/weir-schema/tests/fixtures/*/rust/` and the TypeScript under
  `packages/schema-effect/test/notes/` are the definitions themselves,
  which the claim names as no breach.
- **The generator and the emitter.** `crates/weir-schema/src/rust.rs`
  writes the generated match of `Event::read` and `Event::name`. The
  tests of `crates/weir-schema` and `packages/schema-effect` assert the
  names that the generator writes from fixture schemas, as the spec
  `schema-generation` states them.
- **weir's one check.** `weir_instance::check` finds an event's file by
  the name that its caller gives. Its tests in
  `crates/weir-instance/src/tests/check.rs` give a fixture's names, as
  the spec `instance-check` states them.
- **The resident.** `OpenStore::events` selects the names that its
  caller gives, and the push's refusal words are read against the names
  of the events pushed; neither spells a name. The resident's tests run
  that machinery over the tests' own store, `NoteWritten` in
  `crates/weir-resident/src/tests/mod.rs`, and the test store's fixture,
  neither of them a store whose schema the cloud publishes. Each test
  that selects by a name asserts what the selection reads, so a renamed
  event fails it.
- **Other matches on a name.** The `match name` of
  `crates/weir-resident/src/run.rs`, `version.rs` and
  `children/record.rs` reads the fields of a state file, and
  `crates/weir/src/main.rs`'s reads a schema set's branch; none is an
  event's name.

### 5. The crate's tests name each event by its generated name

The helpers of `src/tests/teams.rs`, `make`, `add`, `take`, `rename`,
`remove` and the property test's `sequence`, give
`<v3::… as Defined>::NAME` with their arguments, and `by_the_rule`
compares each entry's name with those constants. The assertions of a
refusal's event name the constant. `src/tests/read.rs` commits, reads
back from the tool's own table and selects each event by its constant,
`v1::DriveStarted` among them, and `src/tests/opening.rs` reads its
`TeamMade` by its constant. Doc comments keep naming events in prose,
`` `v3.TeamMade` `` and the like, which the claim allows.
`tests::events::the_team_events` keeps the bare names that the spec's
scenario states.

Alternative considered: a test that reads each file of the crate, as
`tests::names` does, and refuses a string `"v<N>.<Name>"` of any name of
`NAMES`. The claim allows a test to assert a name that a spec states,
so such a test would hold the crate to a rule stricter than Boom's,
which this repository keeps none of; the generated names already make a
renamed event fail the build.

### 6. The spec

`ledger-teams` gains the requirement "weir names each ledger event by
the generated definition" and its scenario, through this change's
delta. No requirement already in the spec changes.

## Risks / Trade-offs

- [The table and `change_of` both state the team class] → The test of
  decision 3 holds the table's team class to version 3 of the schema,
  and the fold's tests and its property test fold each of the five
  team events under its table name, so moving an event between classes
  in one and not the other fails a test.
- [Version 3 gains an event that is no team event] → The test of
  decision 3 fails, as the spec's scenario "The team events" would; the
  change that takes the new schema reclasses it and changes both
  scenarios.
- [A table of 21 entries grows with each version of the ledger] → Each
  new version's change adds its events' lines; the build and the test
  name each one it lacks.
