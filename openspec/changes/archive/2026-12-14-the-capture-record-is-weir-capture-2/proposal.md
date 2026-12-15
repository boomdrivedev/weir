# Proposal

## Why

`weir-capture/1` is released: released hosts write weir's capture
records through weir's crates. A change of a released record's fields
takes a new major, and while no account outside our own holds data, a
reader reads the newest major alone and keeps no code for an earlier
one (`every-record-names-its-format-and-major@cc7eaffb9dda`,
`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@9e84887c6f29`).
The capture's record gained its `soak` fields, `wait_rule` and
`wait_signal` under `weir-capture/1`. They belong to a new major.

## What Changes

- **BREAKING** The capture's record is `weir-capture/2`: the fields of
  `weir-capture/1` and its `soak` fields, `wait_rule` and `wait_signal`.
  weir writes `weir-capture/2` alone.
- **BREAKING** A reader of an inbox reads the newest major of each
  record's format alone. It refuses a record of an earlier major, as it
  refuses one of a later major, naming the path and the format, so a
  `capture.rec` naming `weir-capture/1` is refused. weir keeps no reader
  of `weir-capture/1`.
- `weir-signals` gives each format its own major, in place of one major
  for every format: the capture's is 2, and every other format's is 1.
  The capture's format is spelled once, in `weir-capture`.
- The conformance pack's cases and weir's tests hold their captures at
  `weir-capture/2`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `capture-take`: the capture's record names `weir-capture/2`, and a
  record of `weir-capture/1` is refused.
- `inbox-layout`: the capture's format is `weir-capture/2`; a reader
  reads the newest major of each format alone, and refuses an earlier
  major as it refuses a later one.

## Impact

- `crates/weir-capture`: `capture.rs` (`FORMAT`), `lib.rs`, `rec.rs`'s
  tests and `tests/recutils/capture.rs`.
- `crates/weir-signals`: `format.rs` (each format's major, the refusal of
  an earlier major), `inbox.rs`'s doc, and `src/tests/read.rs`.
- `crates/weir-branch`, `crates/weir-pack` and `crates/weir`: the tests
  whose captures name `weir-capture/1`.
- `pack/branch`, `pack/host` and `pack/inbox`: each case's captures.
- **BREAKING** for a caller of `weir-signals`: `MAJOR` goes, and
  `Format::major` gives each format's; `FormatError::Later` names the
  format it refuses, and `FormatError::Earlier` joins it.
- A host whose store holds a capture's record of `weir-capture/1` moves
  it to `weir-capture/2` or resets it before it takes this weir, as
  `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format`
  says. A capture is no signed history. No host holds one today: every
  host's store of the family's inbox holds no event.
