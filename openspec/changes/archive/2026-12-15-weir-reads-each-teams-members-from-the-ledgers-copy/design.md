# Design

## Context

The bolt `weir-reads-the-ledgers-copy-for-every-tool` is cut from main
at `467eb1db`, which holds #66
(`the-ledgers-copy-syncs-and-a-drive-lists-its-stores`). Since #66, a
tool opens an account's ledger copy through `weir-resident` with
`Opening::ledger(folders, account, schema, spoken)`, as the store
`ledger` with the account's id in place of a drive's, and the copy syncs
while the `host.toml` the tool gives names that account. Each tool gives
the copy's schema and the copy as the cloud speaks it, and weir gives
neither. weir reads nothing of the copy.

The cloud defines the ledger's form in `stores/ledger` of
`boomdrivedev/schemas`. weir's shell pins that repository at `24b8acb5`,
whose ledger holds versions 1 and 2, both marked stable: drives, member,
host and machine keys, roles and store heads. The team events are
version 3, first published at `2b5a07ba` (2026-12-15) and marked beta:
`TeamMade` (team id, name, description), `TeamRenamed` (new name and
description), `TeamMemberAdded` and `TeamMemberRemoved` (a member id),
and `TeamRemoved`. Each names its signer `by`, its `timber-grant`
signature and its `at`, and each but the make names the digest of the
team's event before it, `previous`. The ledger's object writes each
event once it has checked it, and no client pushes one. From
`24b8acb5` to `2b5a07ba` the commits add `stores/ledger/v3` and
`stores/boom/v7`, both beta, and change no other file. `weir schema gen`
takes `stores/ledger` at `2b5a07ba` and writes its Rust, versions 1 to
3, as it writes `weir-attach`'s bodies.

A LiveStore store keeps its events in its event log and its tables in
its state database. `weir-resident`'s `OpenStore` gives LiveStore's
`Leader`, whose `query` reads the state database, and whose database
handle reads the event log through `livestore-sqlite`'s `EventQuery`, a
page of at most 100 events at a time unless the query names its size. A
copy that a tool opened with a schema of its own holds that tool's
tables, and the event log is the same whatever the schema.

The design rests on these claims:

- `weir-reads-the-hosts-copy-of-the-ledger-for-every-tool@5adddd8af51f`:
  weir holds the one reader; neither counting tool parses the ledger's
  form; weir's code names no tool, and the reader names the ledger, its
  teams, members, drives and keys.
- `a-gate-counts-an-approval-only-from-its-teams@57c8d11f9248`: a member
  counts if they are on one of the gate's teams when they sign; a gate
  whose teams hold no member passes nothing and names the team; an
  approval does not stop counting when its signer leaves the team later.
- `team@b3a499ac2c4d`, `a-team-is-kept-in-the-accounts-ledger@a383fb8bbb2f`
  and `a-member-is-named-by-id-in-records-and-by-alias-to-people@3543880c5603`:
  a team is kept in the account's ledger, a file names it by the word
  after `@`, and a record names a member by their id.
- `the-ledgers-copy-opens-as-the-store-ledger-of-its-account@5571e78d3612`
  (proposed with #66) and
  `a-tool-opens-its-store-for-a-drive-through-weir-resident@fc50793fcba9`:
  the copy's opening.
- `each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@26d07c049b26`,
  `weir-pins-the-published-schemas-as-an-input-of-its-shell@8c006c5f9bcb`,
  `each-stores-events-have-one-schema-and-one-generator@fdb635162496`
  and
  `a-stores-generated-event-is-checked-and-names-a-later-version-in-its-variant@87cc6f347063`:
  the ledger's events come from the pinned copy, through weir's one
  generator, and an event is read only once it passes its check.
- `each-tool-offers-only-schema-versions-the-cloud-speaks@b23fcb837246`
  and
  `weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store@178337a30175`:
  a bolt may pin a beta set, and a main pins only a stable one; a commit
  is checked against the versions the cloud speaks.
- `the-residents-skeleton-is-the-one-weir-crate-that-keeps-state@378624c881e2`
  and `no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1`: the
  new crate reads a store that `weir-resident` opened, and keeps none.
- `each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision@ac0289e9480d`:
  `livestore-sqlite` comes from the source and revision of weir's other
  LiveStore crates.
- `each-part-is-a-moon-project@561ca40fb85c`,
  `one-task-per-check@1c550fb50c1d` and
  `a-test-tasks-key-changes-only-with-what-its-tests-read@97cf1ca4d38d`:
  the crate is the moon project `ledger`, and its test task takes the
  pinned copy among its inputs.
- `logic-is-tested-as-units-and-few-tests-run-the-binary@85a7e3da7f26`
  and `a-rule-over-every-input-is-one-property-test@e907c4f925b9`: the
  fold is tested as a unit, its rule of membership by one property test.
- `weirs-code-names-no-tool-of-the-family-and-no-source@3e9d1926a474`
  (proposed), `weirs-test-code-names-no-tool-either@eefaa714b65f` and
  `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`. The
  generated Rust holds the schema's own words: `boomdrive` in each
  event's permission and in the heads' origins, and `flume` in an
  example of `HourlyHeadWritten`. The accepted version,
  `@d9d350fb40da`, leaves no room for them; the proposed version, which
  `weir-attach`'s bodies already rest on, does, by its statement.
- `a-tools-dependencies-leave-its-license-free@76620f367e51`:
  `livestore-sqlite` is already in the lock, through LiveStore's other
  crates, under the licence they hold.
- `weir-ledger-reads-each-teams-members-from-the-copys-log@911eb37106dd`
  (decisions 1, 3, 5 and 6) and
  `a-ledger-copy-whose-team-events-do-not-fold-answers-no-team@490a07aa7195`
  (decision 7), proposed with this change.

## Goals / Non-Goals

**Goals:**

- One reading of an account's teams, from the host's copy, that a
  counting tool calls with the copy it opened, whatever schema it opened
  it with.
- A team's members as they stood at the moment an approval was signed.
- No answer from a copy whose team events do not fold.

**Non-Goals:**

- Whether a member can see a drive. The ledger's form holds no grant of
  a drive yet; it comes with the ledger's grants.
- A member's keys, and the check of each team event's `timber-grant`
  signature against its signer's keys and of its `previous` against the
  leaf of the team's event before it. They come with the reading of
  keys, which needs the leaf of
  `a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments@de1d4c36d8d4`.
  Until then, the reader trusts the ledger's object's check of each
  team event.
- How fresh a copy must be for a gate to count. A tool reads its copy's
  `OpenStore::health` as it does for any store, and decides.
- A member's alias, and the account's one set of @ names. The ledger's
  form holds no alias.
- Each counting tool's own change to take `weir-ledger`.

## Decisions

### 1. A crate of its own, `weir-ledger`

The reader is the crate `crates/weir-ledger`, the moon project `ledger`,
with `format`, `lint` and `typecheck` tagged `check-fast` and
`check-static`, `test` tagged `check-fast`, and `test-files`. It takes
`weir-resident` for `Opening`, `OpenStore` and `Spoken`, and
`weir-instance` for the generated check. Its fold of team events takes
no store, so its unit tests run without one.

- Not taken: a module of `weir-resident`. That crate opens stores and
  runs their tasks; the reader opens nothing, and a counting tool takes
  the ledger's form from one crate that holds nothing else.
- Not taken: the reader in a counting tool, which the claim's option 2
  turned down.

### 2. The ledger's events from the pinned copy, at `2b5a07ba`

`devenv.yaml` pins `boomdrivedev/schemas` at
`2b5a07ba57a084d33f51fb000525e4c15625ab04`, and `devenv.lock` holds it.
`crates/weir-ledger/src/events/` holds what `weir schema gen` writes
from `$WEIR_PUBLISHED_SCHEMAS/stores/ledger`, versions 1 to 3, and the crate takes it as `events` with
`#[rustfmt::skip]`, as `weir-attach` takes its bodies. A test holds the
folder to the generator's output byte for byte, and `treefmt.nix` leaves
the folder out. The crate's names test reads every file but that folder.

- Not taken: the team events copied into weir's tree. The cloud defines
  them, and the pin is the one way weir takes a published schema.
- Not taken: a pin of a later commit. `2b5a07ba` is the first to hold
  ledger version 3, and it changes nothing of `calls/host`.

### 3. The copy's opening, with no table

`weir_ledger::opening(folders, account)` gives
`Opening::ledger(folders, account, schema(), spoken())`, which the tool
gives `attached` and opens through `weir_resident::store::open`.
`schema()` is the copy's LiveStore schema: each event of the generated
set, each with a materializer that writes nothing, and no table.
`spoken()` gives `SPOKEN`, each version that the pinned copy's
`stores/ledger/marks.json` marks stable, 1 and 2 at `2b5a07ba`, the
generated check and no maker; a test holds `SPOKEN` to the marks. A host
writes nothing into the copy, so `SPOKEN` refuses each commit of version
3, and the reader reads version 3 from the log all the same.

- Not taken: a table of teams that the materializers fill. A tool that
  opens the copy with a schema of its own holds no such table, and the
  reader would answer for weir's opening alone.
- Not taken: `SPOKEN` with version 3. The copy would take a commit that
  production refuses.

### 4. `weir-resident` reads a store's log by name

`OpenStore::events(names)` gives each event of the store's log whose
name is in `names`, as `Logged { number, name, args }`, in the log's
order. It reads the event log through the leader's database with
`livestore_sqlite::EventQuery`, filtered by the names and leaving out
events LiveStore keeps on the client alone, page after page from the
last event read until a page comes back short. A store that is shut
refuses with `ReadError::Shut` naming the store, and a log that SQLite
cannot read with `ReadError::Log`. The workspace takes
`livestore-sqlite` at the revision of its other LiveStore crates.

- Not taken: `Leader::stream_events`. It waits for the sync's head to
  move, and never ends while the copy syncs.
- Not taken: a query of the state database. The tables are each tool's
  own, and the log is the same in every copy.

### 5. The reader reads the copy's log, whatever its opening

`Teams::read(&OpenStore)` asks `OpenStore::events` for the five team
events of version 3, reads each through the generated `Event::read`,
and folds them in the log's order. `Teams::fold(entries)` is the same
fold over `(number, name, args)` given in order, for the unit tests.
The fold checks every event once, at the read, so every later answer is
a fold of events already found in order.

### 6. The teams at a moment

`Teams::at(moment)` gives the `Standing` teams at a
`time::OffsetDateTime`: the fold of the team events up to the first
whose `at` is after the moment, an `at` equal to the moment counting.
`Teams::now()` gives the fold of every team event. `Standing` gives
each standing team, as `Team { id, name, description, members }`, its
members a set of member ids; `Standing::named(name)` finds the team
whose name is the word after `@`; and `Standing::members(name)` answers
`Members(set)`, `NoMember { team }` or `NoTeam { name }`. A renamed
team keeps its id and members under its new name; a removed team stands
no more, and its name is free for another.

The moment is a time because an approval keeps its time and no head of
the ledger (`a-stores-gate-records-use-the-gates-words@20787b37e249`).
The fold stops at the first event after the moment, rather than leaving
out each event after it, so that an `at` out of the log's order moves
the boundary and never makes a fold that the read did not check.

- Not taken: a moment as an entry's number. No approval names one.
- Not taken: only the teams that stand now. An approval would stop
  counting when its signer leaves the team, which the gate's rule
  forbids.

### 7. A copy whose team events do not fold answers no team

`Teams::read` and `Teams::fold` refuse with `Unread`, naming the entry's
number, its event's name and why: an event that its check refuses
(`Refused`), whose check holds `at` to RFC 3339
(`a-stores-schema-gives-only-limits-both-ends-check@13533e9c8771`), a
make of a team already made, an event of a team never made or already removed, a make or a
rename to a name that another standing team holds, an addition of a
member on the team, and a removal of a member not on it. `Teams::read`
refuses too where the store refuses its read. The ledger's object writes
an event only once it has checked it, so a refusal means the copy holds
what the ledger does not.

- Not taken: pass over the bad event. One removal passed over leaves a
  member on a team that approves.

## Risks / Trade-offs

- [The bolt reaches main while ledger version 3 is beta] → main would
  pin a beta set, which
  `each-tool-offers-only-schema-versions-the-cloud-speaks@b23fcb837246`
  forbids. The bolt lands only once a set marks ledger version 3 stable
  and the pin names that set; `SPOKEN`'s test then fails until it lists
  3.
- [The reader trusts the ledger's object's check of each team event]
  → A cloud that writes an event no owner signed would put a member on
  a team. The check of each signature against its signer's keys comes
  with the reading of keys, before a gate counts through the reader on
  main.
- [A copy that is behind answers an older team] → A member removed on
  another host still counts here until the copy syncs. The tool reads
  the copy's health beside the teams.
- [A member's removal from the account] → The reader counts a member on
  a team until a `TeamMemberRemoved` takes them off; the ledger's object
  writes it with the removal from the account
  (`a-team-is-kept-in-the-accounts-ledger@a383fb8bbb2f`).
- [A long ledger is read whole at each read] → The reader reads only
  the team events, by name, a page of 100 at a time; a ledger holds few.
