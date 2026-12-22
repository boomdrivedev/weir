# Proposal

## Why

timber gives an adapter's apply the digest of the version's index, and
reads what an installation runs from a JSON document: the index digest
at one pointer and the time it converged at another. The accepted
decisions `weir-checks-and-publishes-each-schema-set@56adb9f3c08e` and
`each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published@26d07c049b26`
make the cloud's `schemas-beta` and `schemas-stable` installations run
`weir schema publish` with that index digest, and make their read
`weir schema published --json`. weir's publish names the digest as the
archive's, and its read gives the version alone, so timber cannot read
a publishing installation from weir's answer.

## What Changes

- **BREAKING** A publish's commit names the version's index digest, as
  its caller gives it: its message's first line is
  `publish the schema set of <version> from the index <digest>`. A read
  of a branch's head takes that line alone. No branch of either schema
  repository holds a publish's commit yet.
- **BREAKING** `weir schema publish` takes the index digest as
  `--index <digest>`, in place of `--digest <digest>`.
- weir-branch gives the time of the commit that a tip stands at, read
  from the copy with no call to the remote.
- A read of a branch's head gives the version, the index digest, the
  commit and the commit's time.
- `weir schema published --json` writes one JSON document on standard
  output: the version, the index digest, the commit and its time in
  RFC 3339, each null where the remote holds no such branch. Without
  `--json` it writes the version, as it does now.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `schema-sets`: a publish's commit names the version's index digest;
  a read of a branch's head gives the index digest and the time of the
  head's commit.
- `shared-branch-write`: a tip gives the time of its commit.
- `weir-command`: `weir schema publish` takes `--index`, and
  `weir schema published --json` answers with the version, the index
  digest, the commit and its time.

## Impact

- `crates/weir-branch`: `keeper.rs` (a tip's time), `lib.rs`, the
  crate's description, and `tests/git/read.rs`.
- `crates/weir-schema`: `set.rs` (the message's line, `PublishAsk`,
  `Publication` and `published`), `lib.rs`'s docs, and
  `tests/sets.rs`.
- `crates/weir`: `main.rs` (the `--index` option, `--json` and the
  usage), the crate's description, and `src/tests/schema.rs`.
- No new dependency: `weir` already takes `serde_json` and `time`.
- boomdrive-cloud's `schemas` adapter calls `weir schema publish
  --index` with the index digest that timber gives it, and reads with
  `weir schema published --json`, its `index` pointer `/index` and its
  `at` pointer `/at`, in its own change.
