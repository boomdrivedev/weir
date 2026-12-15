# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. The crates are `crates/weir-capture` (the moon
project `capture`), `crates/weir-signals` (`signals`),
`crates/weir-branch` (`branch`), `crates/weir-pack` (`pack`) and
`crates/weir` (`weir`). A project's `test-files` task runs
`cargo test -p <crate>` with what follows `--`. Each test is named for
its scenario in snake case. Each doc comment says its point or names the
claims it rests on, by the names design.md gives
(`a-code-comment-says-its-point-or-names-a-claim`). Where a task's words
differ from design.md, design.md holds.

## 1. The capture's record

- [x] 1.1 `weir-capture`'s `FORMAT` is `weir-capture/2`, and its docs
  name `weir-capture/2` (design decision 1). `capture.rs`'s tests,
  `rec.rs`'s tests and `tests/recutils/capture.rs` spell their records
  at `weir-capture/2`; `capture.rs`'s table of refused fields holds
  `weir-capture/1`, refused naming `format`, the scenario "A record of
  weir-capture/1". True when
  `devenv shell -- moon run capture:test` passes.

## 2. Each format's major

- [x] 2.1 `weir-signals`' `Format::major` gives each format's major: 2
  for the capture, 1 for every other; `MAJOR` goes. `Format::as_str`
  gives the capture's as `weir-capture`'s `FORMAT`. `Format::read`
  refuses a major below the format's as `FormatError::Earlier` and one
  above it as `FormatError::Later`, each naming the text and the format,
  their words `` is `<text>`, an earlier major than this reader reads,
  which is <major> `` and `` is `<text>`, a later major than this reader
  reads, which is <major> `` (design decision 2). `format.rs`'s tests
  read every format back at its major, `weir-move/2` as later and
  `weir-capture/1` as earlier; `src/tests/read.rs` holds `a_later_major`,
  its capture at `weir-capture/3`, and `an_earlier_major`, the scenarios
  of inbox-layout's "A reader reads the newest major alone and writes
  none it did not read". True when
  `devenv shell -- moon run signals:test` passes.

## 3. The pack and the tests

- [x] 3.1 Each case under `pack/branch`, `pack/host` and `pack/inbox`,
  and each test of `weir-branch`, `weir-pack` and `weir` that spells a
  capture's record, spells it at `weir-capture/2`, with no other change
  (design decision 3). True when
  `devenv shell -- moon run branch:test pack:test weir:test` passes.

## 4. The specs and the checks

- [x] 4.1 The change's delta specs archive cleanly, each requirement 500
  characters or less. True when `devenv shell -- moon run root:changes`
  passes.
- [x] 4.2 The checks of the projects this change touches pass. True when
  `devenv shell -- moon run capture:format capture:lint capture:typecheck
  signals:format signals:lint signals:typecheck branch:format
  branch:lint branch:typecheck pack:format pack:lint pack:typecheck
  weir:format weir:lint weir:typecheck root:format root:specs` passes.
