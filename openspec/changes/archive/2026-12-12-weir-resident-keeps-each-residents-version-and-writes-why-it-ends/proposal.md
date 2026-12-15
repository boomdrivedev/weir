# Proposal

## Why

On 2026-12-12, the hooks of a resident's client of one version asked
the resident of a newer version to end, and the resident ended in the
middle of a person's signed act. The resident wrote no line of why it
ended, so no one could tell which client ended it. Each resident of the
family wrote its own version check, and one of them asked any resident
of another version to end. The person accepted
`an-older-client-never-ends-a-newer-resident@354bd512a4c9` and
`a-resident-writes-why-it-ends@7a87b4533fd9` for every resident, and
`one-weir-crate-holds-the-residents-skeleton-and-its-child-ownership@2fc68fc854a9`
puts that rule in weir-resident, so that each resident keeps it alike.

## What Changes

- weir-resident compares versions: a version is three release numbers,
  compared in order. Any other text is no version, which is not older
  and not newer than any version.
- weir-resident keeps the newest version of a tool that has run as its
  resident, in a record in the tool's state folder. The record is
  written whole, names its format, and is never lowered.
- A resident's run starts through weir-resident. A tool older than the
  record starts no resident: the start is refused, the refusal names
  the newer version, and the refusal goes to the resident's log. A
  record that does not read refuses the start too, and names its file.
- weir-resident tells a client what to do with the resident that
  answers it. A client newer than the resident asks to take over from
  it, one time: the resident starts again in place as the client's
  version, or ends. Any other client uses the resident as it is. Where
  no resident answers, a client older than the record starts none, and
  says why.
- weir-resident answers a client's ask to take over or to end. A
  resident lets a client take over only where the client is newer than
  the resident and not older than the record. A resident refuses an end
  that a client older than the resident or the record asks for.
- A resident ends through weir-resident, which writes one line to the
  resident's log first. The line names why the resident ends: idle,
  with its limit; a take-over, with the version that takes over; a
  client's ask, with the client's version and process id; a signal; or
  an error, with its words. A run that left no line is found at the
  next start, and that start writes that the last run ended with no
  line.

weir-resident gives no socket in this change. The socket, the `hello`,
the start lock and a restart in place stay each tool's until a change
of their own designs them. Each tool's socket code calls these parts.

## Capabilities

### New Capabilities

- `resident-versions`: how weir-resident compares a tool's versions,
  keeps the newest that has run as the resident, refuses an older
  tool's start, tells a client to take over or to use the resident as
  it is, and answers a client's ask to take over or to end.
- `resident-ends`: the one line that a resident writes to its log
  before it ends, its form, and the line that a start writes for a
  last run that left none.

### Modified Capabilities

None.

## Impact

- `crates/weir-resident`: the new modules `src/version.rs` and
  `src/run.rs`, their exports in `src/lib.rs` and the crate's doc. The
  unit tests `src/tests/version.rs` and `src/tests/run.rs` are new.
  `Cargo.toml` takes `proptest` from the workspace among its
  dev-dependencies.
- No dependency of the workspace changes: `proptest` is already one of
  the workspace's dependencies.
- No tool's code changes here. A tool that takes weir-resident gets
  these parts by taking weir's next revision, and calls them from its
  own socket code in a change of its own.
