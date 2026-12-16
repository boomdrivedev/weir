# Design

## Context

See proposal.md for why. weir-resident's `src/version.rs` reads a
version as three `u64`s, ordered number by number, and any other text,
a prerelease among them, as no version. `older` and `newer` give false
wherever either side is no version, so:

- a run of no version starts over any record, and writes none;
- a client of no version uses any resident, starts one over any record,
  and has its ask to end answered (`src/run.rs`, `Run::answer`);
- a client of a version uses a resident of no version, and never takes
  over from it.

`Why::Asked` holds an `Option<Version>`, and its line names "a client
of no version" where the version is none.

The claims that this design rests on:

- `a-tool-reads-its-version-from-the-package-that-installed-it@cb2ecdf533c4`:
  versions compare by SemVer precedence, a prerelease below its
  release, and a binary with no version counts older than every
  version. It uses a resident as it is, never ends one, and starts one
  only where no versioned resident has run. Each tool reads its
  version from `<tool>.version`, and weir-resident takes it as text.
- `an-older-client-never-ends-a-newer-resident@354bd512a4c9`: the rule
  that the record, the start, the reach and the answer keep.
- `a-bolts-version-is-the-coming-version-the-bolts-name-and-a-count@45bf66424979`:
  a bolt's version is a prerelease, `v<X.Y.Z>-bolt.<bolt>.<N>`, which
  the order places between main's last release and the coming one.
- `a-resident-writes-why-it-ends@7a87b4533fd9`: the end line names a
  client's ask with its version and process id, which an ask that
  passes now always has.
- `a-build-names-its-revision-and-takes-nothing-from-outside-its-tree@07614aabced1`
  and `no-file-of-a-tree-carries-a-version@7566375ce1d5`: weir-resident
  reads no version of its own, and a build in a place gives none.
- `every-record-names-its-format-and-major@cc7eaffb9dda` and
  `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@4c1fc17f2245`:
  the records keep their majors (decision 5).
- `one-weir-crate-holds-the-residents-skeleton-and-its-child-ownership@2fc68fc854a9`
  and `residents-speak-json-lines-over-a-unix-socket@e206fd1f4f9f`:
  weir-resident holds the rule, and each tool's socket code still
  reads the `hello` and calls these parts.
- `a-pattern-lives-in-code-that-agents-call@6a95e9f9f58a`: SemVer's
  grammar and precedence come from an established library (decision 1).
- `a-tools-dependencies-leave-its-license-free@2803a3e46579`: `semver`
  is MIT OR Apache-2.0, on `deny.toml`'s list.
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`
- `logic-is-tested-as-units-and-few-tests-run-the-binary@85a7e3da7f26`,
  `a-rule-over-every-input-is-one-property-test@e907c4f925b9` and
  `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`: how
  the tests hold the order and the rule (decision 6).
- `weirs-code-names-no-tool-of-the-family-and-no-source@3e9d1926a474`
  and `weirs-test-code-names-no-tool-either@eefaa714b65f`: the bolt in
  every example is `reads-its-store`, which names no tool.
- `boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work@4dcc6e3ee1d4`:
  these decisions are what this change builds, and stay in it.

## Goals / Non-Goals

**Goals:**

- One order of versions, SemVer precedence with no version below every
  version, from which the record, the start, the reach and the answer
  each follow.
- A client of no version never ends a resident and never takes one
  over.

**Non-Goals:**

- Reading `<tool>.version`. Each tool reads its own and gives the text;
  weir-resident names no tool and no file of one.
- The socket, the `hello` and a restart in place, which stay each
  tool's.
- Any tool's move onto this revision of weir-resident.

## Decisions

### 1. `Version` wraps `semver::Version`, with no build metadata

`Version` holds a `semver::Version`. `Version::parse` gives the version
that `semver::Version::parse` reads from the text, and none where it
refuses the text or where the version holds build metadata. With no
build metadata, `semver::Version`'s `Ord` is SemVer precedence, so
`Version` derives its order and its equality from it. `Display` writes
the version as SemVer writes it, so a version written out and read
again is the same version. `Version::new(major, minor, patch)` stays,
for a release. `Version` is `Clone`, `Eq`, `Ord` and `Hash`, and no
longer `Copy`, since a prerelease's identifiers are not.

```text
0.30.2 < 0.31.0-bolt.reads-its-store.1 < 0.31.0-bolt.reads-its-store.2
       < 0.31.0-pre.1 < 0.31.0
```

The workspace's `Cargo.toml` takes `semver` at `1` with its default
features, and weir-resident takes it from the workspace. `Cargo.lock`
already holds `semver` 1.0.28.

- Not taken: write SemVer's grammar and precedence by hand. A
  prerelease's identifiers order a number below a word, numbers by
  value and words byte by byte, then a shorter list first, and the
  grammar refuses leading zeros and empty identifiers. One established
  library keeps that right.
- Not taken: read build metadata and ignore it in the order. timber
  names no version with build metadata, and two texts of one precedence
  would be one version written back two ways. A text with build
  metadata is no version, which counts oldest: the safe side.
- Not taken: read a leading `v`. Each installer writes the version with
  no `v`
  (`a-tool-reads-its-version-from-the-package-that-installed-it`).

### 2. No version is below every version, as `Option`'s order puts `None`

Every part compares `Option<Version>`, where `None` is no version.
`Option`'s order puts `None` below every `Some`, which is the claim's
order: no version is older than every version, and neither older nor
newer than no version. `older` and `newer` become that order, with no
case of their own for no version.

One rule is not an order: a client of no version never ends a resident,
even one of no version. The answer to an ask to end tests it first
(decision 4).

### 3. A run of no version starts only where no record is there

`version::admit` refuses a run whose version is older than the record's,
so a run of no version is refused wherever a record reads, and a record
that does not read refuses every run, as before. A run of no version
that starts writes no record, and its mark names no version.
`version::Refused::Older` holds the run's `Option<Version>`. Its words
for a run of a version stay as they are, and for a run of no version
are:

```text
this tool gives no version, so it is older than 0.39.0, which has run
as this resident (/opt/tool/0.39.0/bin/tool): run 0.39.0 or newer, or
remove <state>/resident/newest to run it on purpose
```

`reach` decides by this table, in the order of decision 2:

| A resident answers | client | Reach |
|---|---|---|
| yes | gives a version newer than the resident's, a resident of no version among them, and not older than the record | `TakeOver` |
| yes | any other, a client of no version among them | `Use` |
| no | not older than the record, or no record is there | `Start` |
| no | older than the record, of no version while a record is there, or the record does not read | `StartNone(words)` |

### 4. A resident answers against the newer of its version and the record

`Run` keeps, from its start, the newer of its version and the record's,
as now. Its answer:

- to an ask to take over: passes where the client gives a version newer
  than that bar. A run of no version started where no record was there,
  so its bar is no version, and any client of a version takes over. A
  client of no version is refused with
  `a take-over by a client of no version is refused: a client that
  gives no version takes over from no resident`; a client of a version
  that is not newer keeps its words,
  `a take-over by 0.38.0 is refused: it is not newer than 0.39.0`.
- to an ask to end: refuses a client of no version first, with
  `an end asked by a client of no version, pid 4242, is refused: a
  client that gives no version ends no resident`. It then passes where
  the client's version is not older than the bar, and refuses an older
  client with its words as they are,
  `an end asked by 0.37.0, pid 4242, is refused: it is older than
  0.39.0`.

`Why::Asked` holds the client's `Version`, no longer an option, and
the line `ends: asked to end by a client of no version, pid <pid>` goes,
since no ask that passes is of no version. `run::Refused` gives a
client of no version a case of its own for each ask.

- Not taken: let a client of no version end a resident of no version.
  The claim says that it never ends one, and a client of a version can
  end that resident.
- Not taken: refuse a client of a version that asks to end a resident
  of no version. Such a resident is older than the client.

### 5. The records keep their majors

`resident/newest` and `resident/run` keep `weir-newest/1` and
`weir-run/1` and their fields. Their `version` can now hold a
prerelease. `every-record-names-its-format-and-major` takes a new major
for a change of a record's fields, and the fields do not change. A
reader built before this change reads a prerelease as no version, so
it refuses to start over such a record, naming the file: it never
starts over a record that it cannot read.

- Not taken: `weir-newest/2`. Each reader reads the newest major alone
  (`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format`),
  so every host's record of a release would refuse every start until a
  person removed it.

### 6. The tests

`src/tests/version.rs` and `src/tests/run.rs` keep their form. The
property tests draw versions of three small numbers with a prerelease
of zero to three identifiers, each a small number or a word of a small
alphabet, so that draws meet, and draw no version beside them:

- "Every pair of versions" holds `Version`'s order to a model of
  SemVer's precedence written in the test, not to `semver`'s own, and
  the round trip of each version.
- "No version against every version" holds no version below each drawn
  version.
- "Any order of runs" holds each refusal and the record.
- "Every older client" and "Every client of no version" hold `reach`
  and `Run::answer` for each draw of client, resident and record.

"Texts that are no version" stays one table of cases, one case for each
kind of text that SemVer or decision 1 refuses, with a prerelease and a
release beside them. Every refusal's words are compared as text.

## Risks / Trade-offs

- [A build in a place gives no version] → It uses a published resident
  as it is, never ends it, and starts none where a versioned one has
  run. An agent who tests a new resident ends the old one by hand, or
  removes the record, as the claim's consequences say.
- [A tool's own tests started their resident with no version and asked
  it to end] → They now see the end refused. The tool gives its tests a
  version in the change that takes this revision.
- [A version text that SemVer refuses, such as a bolt named with `_`]
  → It is no version and counts oldest: it ends nothing and takes over
  nothing.
- [A tool built before this change meets a record of a prerelease] →
  It refuses to start and names the file (decision 5).
- [`Version` is no longer `Copy`, and `Why::Asked` and the refusals
  change] → A tool takes them in the change that takes weir's next
  revision.

## Migration Plan

None in weir. A host's record of a release reads as before. A resident
of no version that runs when a tool takes this revision is taken over
by the tool's first client of a version.
