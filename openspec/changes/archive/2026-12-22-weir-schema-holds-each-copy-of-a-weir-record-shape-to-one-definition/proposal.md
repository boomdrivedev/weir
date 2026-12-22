# Proposal

## Why

weir keeps one definition of each record shape that a store's schema
holds, and weir-schema's check refuses a copy that differs
(`each-stores-copy-of-a-weir-record-shape-is-held-to-weirs-one-definition`).
Today weir keeps none: flume's and sluice's stores each hold
`v4.Delivery` of `weir-delivery/3`, and only flume's limits `message`
to 12000 characters.

Both copies are in a released version, which only grows. A store fixes
a copy by a new version that replaces the event. So the check holds
each event's newest copy, the one a host writes (design D4).

## What Changes

- `weir-delivery` gives the one definition of each of its four records,
  `weir-delivery/3`, `weir-handover/1`, `weir-confirmation/3` and
  `weir-known/1`: closed JSON Schema of draft 2020-12, one file for
  each, with each field as `weir-delivery` reads it. Its tests hold its
  JSON reads and the definitions to each other
  (`weir-delivery-alone-spells-a-deliverys-records@714e5d3e55eb`).
- `weir-schema` reads those definitions, and its check of a store's
  schema holds each event's newest copy that names a weir format to
  weir's definition of the format. It refuses a copy that differs,
  naming its file, its place, the format and the keyword, and a copy
  that names a weir format that weir does not define.
- The check compares the shape: each reference read in place, and each
  note and the event's permission left out. A store's copy keeps its
  own notes and names its own permission.
- An older copy, which a later version of its store replaces, is not
  held. A schema of calls is not held.
- **BREAKING** `weir schema gen`, `weir schema check` and each caller of
  `check_schema` refuse a store's schema whose newest copy of a weir
  record differs from weir's definition. flume's store schema of today
  is refused until a new version replaces its four delivery events.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `store-schema`: a store's newest copy of each weir record shape is held
  to weir's one definition, and a copy that differs, or that names a
  weir format that weir does not define, is refused.
- `delivery-records`: `weir-delivery` gives the one definition of each of
  its four records as JSON Schema, and its reads agree with each.

## Impact

- `crates/weir-delivery`: a folder of the four definitions, their
  export, their tests through `weir-instance`, the crate's doc and its
  `Cargo.toml` description, and `weir-instance` among its
  dev-dependencies and its moon project's inputs.
- `crates/weir-schema`: a new module that holds a store's copies to
  weir's definitions, run by `check_schema`, with its unit tests; the
  crate's doc and its `Cargo.toml` description; `weir-delivery` among
  its dependencies, and its moon project's `dependsOn` and inputs.
- `crates/weir-attach`, `crates/weir-ledger` and `crates/weir-resident`:
  the inputs of each one's moon project, since each builds `weir-schema`.
- No new crate of the registry, and no change to `deny.toml`.
- boomdrive-cloud defines the stores' schemas. Its change that takes
  this weir adds a version of flume's store that replaces `Delivery`,
  `Handover`, `Confirmation` and `Known` with copies of weir's
  definitions. sluice's copies already match them. A tool takes this
  weir with a pinned set whose newest copies match. That work is the
  cloud's and each tool's, in their own repositories, and is outside
  this change.
