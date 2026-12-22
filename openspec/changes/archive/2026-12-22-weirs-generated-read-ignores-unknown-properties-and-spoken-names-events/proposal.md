# Proposal

## Why

A stable version of a store's schema grows by an event and by a property
that no event requires (`a-released-schema-version-only-grows`). Two
parts of weir do not follow. The Rust that weir generates refuses an
event for a property that its pinned set lacks, so a host on an older
set fails its read, and its tables, at that event. And a tool tells
weir-resident which version numbers the cloud speaks, while a number no
longer names a fixed set of events.

## What Changes

- A store's generated read leaves out each property that the event's
  version lacks, at any depth, and holds the rest to the version's file.
  Each generated type of a store ignores such a property too, since
  LiveStore reads a pulled event into the type to fill the tables
  (`a-reader-ignores-properties-its-pinned-set-lacks@642fda32dab3`).
- `weir-instance` gives that read beside its check. The check stays
  closed, and so do the generated Rust and the check of a schema of
  calls.
- weir-resident holds a restored history's loss entry to the store's
  check, as weir spells it, before the tool makes the event's input from
  it. The tool makes the input through the generated read, which would
  otherwise leave out a field that the tool's event lacks.
- **BREAKING** `Spoken` holds the names of the events that the cloud
  speaks, `v<N>.<Name>`, in place of version numbers: a tool gives the
  `NAMES` of its generated Rust. The commit refuses an event whose name
  is not one of them, and `Unfit::Unspoken` holds no version
  (`weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store@af7d6c0dd600`).
- **BREAKING** `weir-ledger` gives no `SPOKEN`: its opening speaks each
  event name of its generated Rust.
- A test proves that a tool that takes a new set builds its tables again
  from its log, and so reads each property that its older set lacked.
  weir-resident builds them again for each new build of the tool today,
  so no code changes for it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `instance-check`: a read that leaves out each property that the file
  lacks and holds the rest to the file, beside the check, which refuses
  such a property.
- `schema-generation`: a store's generated types and its `Event` ignore
  each property that the event's version lacks.
- `commit-checks`: an event's name is held to the event names that the
  cloud speaks.
- `tool-stores`: a tool opens its store with the event names that the
  cloud speaks, and a store's tables hold what a new set of its tool
  reads from the log.
- `ledger-teams`: the ledger's opening speaks event names, and the
  ledger's reader reads an event that holds a property its definition
  lacks.
- `restored-histories`: a loss entry is checked as weir spells it.

## Impact

- `crates/weir-instance`: the read, its unit tests and a property test,
  with `proptest` among its dev-dependencies.
- `crates/weir-schema`: `rust.rs`, the test schema's generated Rust, a
  fixture of instances with properties to ignore, and the tests of the
  generated Rust.
- `crates/weir-resident`: `Spoken`, `Unfit`, the commit check, the loss
  entry's commit, the test store's generated Rust and the tests.
- `crates/weir-ledger`: its generated Rust, its opening and its tests.
- `README.md` and the docs of the four crates.
- No package joins the registry's list, and `deny.toml` stays as it is.
- Each tool that opens a store through weir-resident changes its
  `Spoken` and generates its Rust again when it takes this weir. That
  work is each tool's, in its own repository.
- The change
  `weir-schema-holds-each-copy-of-a-weir-record-shape-to-one-definition`
  is built on the same bolt. design.md names what the two share.
