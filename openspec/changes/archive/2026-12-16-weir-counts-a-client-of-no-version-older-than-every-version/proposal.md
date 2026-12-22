# Proposal

## Why

The person accepted
`a-tool-reads-its-version-from-the-package-that-installed-it@cb2ecdf533c4`:
a tool reads its version from the package that installed it. Versions
compare by SemVer precedence, a prerelease below its release, and a
binary with no version counts older than every version. A bolt's
version is a prerelease
(`a-bolts-version-is-the-coming-version-the-bolts-name-and-a-count@45bf66424979`),
so a host can install `0.31.0-bolt.reads-its-store.2`. weir-resident
still reads only three release numbers, so it counts that prerelease as
no version. It also counts no version as neither older nor newer than
any version, so a build in a place's worktree can end a published
resident, and can start a resident over the record of a newer one.
`an-older-client-never-ends-a-newer-resident@354bd512a4c9` forbids
both.

## What Changes

- **BREAKING** A version is a SemVer version: three release numbers
  and, where a `-` follows them, a prerelease. weir-resident compares
  versions by SemVer precedence, so a prerelease is older than its
  release. `0.31.0-bolt.reads-its-store.2` is newer than `0.30.2` and
  older than `0.31.0`. The record of the newest version can name a
  prerelease.
- **BREAKING** No version is older than every version. A text that is
  no SemVer version, or a version that is not given, is no version.
- A client of no version uses any resident as it is. A resident refuses
  its ask to take over and its ask to end, and the refusal says that the
  client gives no version.
- A client of no version starts a resident only where
  `resident/newest` is not there. A run of no version starts only
  there, and writes no record.
- A client of a version takes over from a resident of no version, and
  can end it.
- A resident's end line no longer names an ask to end by a client of
  no version, since a resident refuses that ask.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `resident-versions`: a version is a SemVer version compared by
  precedence, and no version is older than every version. The record,
  the start of a run, a client's reach and a resident's answer to a
  client's asks all follow from that order.
- `resident-ends`: the line of why a run ends names no ask to end by a
  client of no version.

## Impact

- `crates/weir-resident`: `src/version.rs` and `src/run.rs`, their
  unit tests `src/tests/version.rs` and `src/tests/run.rs`, the
  crate's doc in `src/lib.rs`, and `Cargo.toml`, which takes `semver`.
- The workspace's `Cargo.toml` takes `semver` among its dependencies.
  `Cargo.lock` already holds it, and its licence, MIT OR Apache-2.0, is
  on `deny.toml`'s list.
- A tool that takes weir-resident: `Version` is no longer `Copy`, and
  `Why::Asked` and the refusals give a client of no version on their
  own terms. A tool takes these in the change that takes weir's next
  revision.
- No tool's code changes here. Reading `<tool>.version` stays each
  tool's.
