# Design

## Context

See proposal.md for why. `boom query --path` gives no claim of its own
for the files this change touches: `crates/weir-capture` (`capture.rs`,
`lib.rs`, `rec.rs`, `tests/recutils/capture.rs`), `crates/weir-signals`
(`format.rs`, `inbox.rs`, `src/tests/read.rs`), the tests of
`crates/weir-branch`, `crates/weir-pack` and `crates/weir`, and the
cases of `pack/branch`, `pack/host` and `pack/inbox`. So the claims that
bind them are weir's own. The design rests on these:

- The formats: `every-record-names-its-format-and-major@cc7eaffb9dda`
  (a change of a released record's fields takes a new major, and a
  reader reads the majors that the newest-format rule gives) and
  `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@9e84887c6f29`
  (while no account outside our own holds data, each tool reads and
  writes only the newest version of each format and keeps no code for an
  older one; each store that holds data of an older one is moved to the
  new version or reset before a tool takes it; a signed history alone
  keeps reading each entry it holds).
- The records: `records-are-recutils-at-rest-and-json-in-flight@6cd01331cb88`
  and `a-capture-a-signal-and-a-move-never-change@ecf1c8d70bd4`.
- The soak's fields at rest, which this change moves to a new major and
  does not change:
  `a-soak-names-an-installation-and-a-duration-in-timber-and-weir@c2ed5f85839f`
  and `a-rules-soak-waits-as-a-row-in-millpond@e248caaace2b`.
- The code: `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`,
  `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`.
- The tests: `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`,
  `weirs-test-code-names-no-tool-either@eefaa714b65f`.

The design departs from no claim.

Where weir stands:

- `weir-capture`'s `FORMAT` is `weir-capture/1`, and its record holds
  `soak`, `wait_rule` and `wait_signal` beside the fields that released
  hosts write. `Capture::from_record` refuses any format but `FORMAT`.
- `weir-signals` holds one `MAJOR`, 1, for every format. `Format::read`
  takes every major up to it and refuses a later one, and the inbox
  layout's spec asks a reader to read every earlier major.
- The pack's cases and weir's tests spell their captures at
  `weir-capture/1`.

## Goals / Non-Goals

**Goals:**

- The capture's record at `weir-capture/2`, its fields those it holds
  today.
- A reader that reads the newest major of each format alone, and says,
  of a record of an earlier major, that it is earlier.

**Non-Goals:**

- A reader or a move of `weir-capture/1`. A host moves or resets its own
  records, before it takes this weir.
- A new major for any other record. None of their fields changes.
- A host's store. A host keeps a rule's wait as a row of its own store,
  and its events carry the capture's record in weir's text; their new
  version is the host's, in its own change.

## Decisions

1. **The capture's record is `weir-capture/2`, with the fields it holds
   today.** `FORMAT` is `weir-capture/2`. The record's fields and their
   order stay: `weir-capture/1`'s, then `wait_rule` and `wait_signal`,
   the `soak` fields and the `fact` fields.
   - Not taken: `weir-capture/1` kept for a capture with no soak and no
     wait, and `weir-capture/2` for the rest. A writer would write two
     majors, and a reader would read both.

2. **Each format has its own major, and a reader reads that major
   alone.** `Format::major` gives each format's: 2 for the capture, 1
   for every other. `Format::as_str` gives the capture's as
   `weir-capture`'s `FORMAT`, so the capture's format is spelled once.
   `Format::read` refuses a major below the format's, `Earlier`, and one
   above it, `Later`, each naming the text and the format, as
   `` is `weir-capture/1`, an earlier major than this reader reads, which
   is 2 ``.
   - Not taken: one `MAJOR` raised to 2 for every format. Every other
     record's fields stay, and a released major never changes.
   - Not taken: an earlier major read as it stands. That is the code for
     an older version that the newest-format rule leaves out.

3. **The pack and the tests move whole.** Each case under `pack/` and
   each test that spells a capture's record spells it at
   `weir-capture/2`, with no other change. The test of a later major
   reads `weir-capture/3`, and a new test reads `weir-capture/1` as an
   earlier major.

4. **No host's records are moved here.** weir holds no host's records. A
   host whose store holds a record of `weir-capture/1` moves or resets
   it before it takes this weir. A capture is no signed history, so it
   is not kept as written. Every host's store of the inbox holds no
   event today, so none has a record to move.

## Risks / Trade-offs

- [A host that takes this weir with records of `weir-capture/1` in its
  store has its inbox refused.] → The refusal names the path and says
  the major is earlier; the host moves or resets its records first.
- [The signatures of `Format` and `FormatError` change, and `MAJOR`
  goes.] → A host that names them takes the new forms in its own change.
- [The conformance pack's cases now hold `weir-capture/2`.] → A host
  held to this pack writes `weir-capture/2`, which it does by taking
  this weir's crates.

## Migration Plan

A host's records of `weir-capture/1` are moved or reset by the host
before it takes this weir. A record of `weir-capture/1` holds no `soak`,
`wait_rule` or `wait_signal`, since no released weir wrote them, so its
move to `weir-capture/2` changes its `format` field alone.
