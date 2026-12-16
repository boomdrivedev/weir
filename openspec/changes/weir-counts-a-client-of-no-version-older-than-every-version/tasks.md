# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. weir-resident's unit tests of this change are
`crates/weir-resident/src/tests/version.rs` and
`crates/weir-resident/src/tests/run.rs`. Each test holds the scenario
whose name it takes in snake case, after the prefix that its task gives,
and runs in a scratch state folder from `tempfile`, with no process
started. The project's `test-files` task runs
`cargo test -p weir-resident --all-features` with what follows `--`, and
builds every test of the crate, so each task leaves the crate and all
its tests building. Each doc comment says its point or names the claims
it rests on, by the names that design.md gives. No code, doc or test
names a tool of the family: the bolt in every example is
`reads-its-store`.

## 1. The order of versions

- [x] 1.1 The workspace's `Cargo.toml` takes `semver` at `1` among its
  dependencies, with a comment that says it gives SemVer's grammar and
  precedence to weir-resident's versions, and
  `crates/weir-resident/Cargo.toml` takes it from the workspace.
  `Cargo.lock` takes it as `cargo` writes it. True when
  `devenv shell -- moon run root:lint-licenses root:lint-toml` passes.
- [x] 1.2 In `src/version.rs`, `Version` wraps a `semver::Version` with
  no build metadata, as design decision 1 gives it: `Version::parse`
  gives none for text that `semver` refuses and for a version with
  build metadata, `Display` writes the version back as it was read,
  `Version::new(major, minor, patch)` gives a release, and the order is
  SemVer precedence. `Version` is `Clone` and no longer `Copy`, and
  every use of it in `src/run.rs` and in the tests builds. `older` and
  `newer` compare `Option<Version>` in `Option`'s order, no version
  below every version (design decision 2). The doc of the module and of
  `Version` says this, naming
  `a-tool-reads-its-version-from-the-package-that-installed-it` and
  `a-bolts-version-is-the-coming-version-the-bolts-name-and-a-count`.
  `src/tests/version.rs` holds "Numbers compared in order", "A bolt's
  prerelease", the property test "Every pair of versions", which holds
  the order to a model of SemVer's precedence written in the test and
  the round trip of each version, the property test "No version against
  every version", and the table test "Texts that are no version", each
  case's answer compared as text, each test prefixed `order_`. The
  property tests draw versions from one strategy of three small numbers
  and a prerelease of zero to three identifiers, each a small number or
  a word of a small alphabet (design decision 6). True when
  `devenv shell -- moon run resident:test-files -- tests::version::order_`
  passes.

## 2. The record and a run's start

- [x] 2.1 `version::admit` refuses a run of no version wherever a
  record reads, and `version::Refused::Older` holds the run's
  `Option<Version>`, with design decision 3's words for a run of no
  version and its words as they are for a run of a version. A run of no
  version that starts writes no record. The docs of `admit`, `Refused`
  and `Run::start` say this. `src/tests/run.rs` holds "A newer run
  raises the record", "A prerelease and its release", "A run of no
  version", "An older run is refused", "A run of no version is
  refused", "A prerelease after its release is refused", "A person
  removes the record", and the property test "Any order of runs", which
  draws runs of versions, prereleases among them, and of no version from
  design decision 6's strategy, each test prefixed `start_`, and every
  other `start_` test of the file passes as it stands. True when
  `devenv shell -- moon run resident:test-files -- tests::run::start_`
  passes.

## 3. A client's reach

- [x] 3.1 `version::reach` decides as design decision 3's table gives,
  and its doc says so: a client of a version takes over from a resident
  of no version, a client of no version uses any resident, and starts
  one only where no record is there. `src/tests/version.rs` holds "A
  newer client", "Other clients that take over", "Clients that use the
  resident as it is", "No resident answers a client of the newest
  version", "No resident answers an older client" and "No resident
  answers a client of no version", each refusal's words compared as
  text, each test prefixed `reach_`. True when
  `devenv shell -- moon run resident:test-files -- tests::version::reach_`
  passes.

## 4. A resident's answer and its end

- [x] 4.1 `Run::answer` answers as design decision 4 gives it, against
  the newer of the run's version and the record that its start read: a
  take-over passes where the client gives a version newer than that,
  and an end is refused for a client of no version first, then passes
  where the client's version is not older than that. `run::Refused`
  gives a client of no version a case of its own for each ask, with
  decision 4's words. The docs of `Run::answer` and `run::Refused` say
  this. `src/tests/run.rs` holds "A newer client takes over", "A client
  of a version takes over from a resident of no version", "Asks to take
  over that are refused", "A client of no version asks to take over",
  "An older client asks a newer resident to end", "A client of no
  version asks to end" and "Clients whose ask to end passes", each
  refusal's words compared as text, each test prefixed `answer_`. True
  when
  `devenv shell -- moon run resident:test-files -- tests::run::answer_`
  passes.
- [x] 4.2 `Why::Asked` holds the client's `Version`, not an option, and
  its words are `asked to end by <version>, pid <pid>` alone; the doc of
  `Why` says so, naming `a-resident-writes-why-it-ends`.
  `src/tests/run.rs` holds the table test "Each reason to end" with the
  cases of the resident-ends scenario, a take-over by
  `0.31.0-bolt.reads-its-store.2` among them, and "One line for each
  run", each test prefixed `end_`. True when
  `devenv shell -- moon run resident:test-files -- tests::run::end_`
  passes.

## 5. The rule over every client

- [x] 5.1 `src/tests/run.rs` holds the property test "Every older
  client", which draws client, resident and record from design decision
  6's strategy, prereleases among them, and the property test "Every
  client of no version", which draws a resident of a version or of no
  version and any record or none. For each draw, `reach` gives `Use`,
  and `Run::answer` refuses the client's ask to take over and its ask to
  end. A resident of no version starts where no record is there, and
  the test writes the drawn record after its start. Each test is
  prefixed `older_`. True when
  `devenv shell -- moon run resident:test-files -- tests::run::older_`
  passes.
- [x] 5.2 `src/lib.rs`'s crate doc says, of the version, that versions
  order by SemVer precedence with no version below every version, naming
  `a-tool-reads-its-version-from-the-package-that-installed-it`, and
  `Cargo.toml`'s `description` says that the crate compares a tool's
  versions by SemVer precedence. True when
  `devenv shell -- moon run resident:lint resident:format` passes.
- [ ] 5.3 The change holds the base that the merge queue tested #88
  against, `88c28414`, merged in: `crates/weir-resident/Cargo.toml`'s
  `description`, which both sides changed, says both that the crate
  names a store's tables by its tool's build and that it compares a
  tool's versions by SemVer precedence, and the crate, its tests and
  the base's own among them, builds with both sides' code. True when
  `devenv shell -- moon run root:lint-toml resident:lint resident:format`
  passes, and
  `devenv shell -- moon run resident:test-files -- tests::version::`
  and `devenv shell -- moon run resident:test-files -- tests::run::`
  each pass.

## Workflow follow-up

- Archive the change with `openspec archive`, so that
  `openspec/specs/resident-versions` and `openspec/specs/resident-ends`
  hold its requirements.
