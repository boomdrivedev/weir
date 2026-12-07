# Proposal

## Why

A store's object in the cloud refuses a pushed batch whole when one of
its events fails a check, and the copy that made it keeps the batch and
everything behind it waiting until the cause is fixed
(`a-refused-push-waits-on-its-copy-and-is-shown@9d364b2a05c5`). Today a
tool finds that out only after the event is committed, when its push is
refused over and over. The decision binds every tool: before it commits
an event, it checks what the object checks, so that a refusal points at
a fault on the host and not at a copy that silently stops syncing.
weir-resident's commit is the one point that every tool's event passes
(`a-tool-opens-its-store-for-a-drive-through-weir-resident@fc50793fcba9`),
so the check lives there, once, for every tool.

## What Changes

- weir-resident's commit checks each event before LiveStore takes any
  of them, in the object's own order, and refuses the commit whole at
  the first event that fails:
  - its size: the one sync-cf message that would carry it alone, in the
    longer of the cloud's two encodings, is within livestore-sync-cf's
    `MAX_TRANSPORT_PAYLOAD_BYTES`, 900,000 bytes;
  - its version: its name is `v<N>.<Name>` of a version that the cloud
    speaks, and its arguments pass that version's check
    (`every-pushed-event-is-checked-against-its-schema-version@744239aea589`);
  - its maker: where the event names its maker, the field that names
    it names the store's own principal, the host that `host.toml`
    attaches
    (`an-event-that-names-its-maker-is-pushed-by-its-maker@2ad4f8c4d86b`).
- A refused commit names the store, the event's place in the commit,
  its name, and the reason, and never an argument's value.
- A new public type, `Spoken`, holds the store as the cloud speaks it:
  the versions it speaks, the store's generated `check`, and the field
  that names the maker of each event that names one. The check is also
  a public function, for a tool that wants to check an event before it
  commits it.
- **BREAKING**: `Opening::new` and the kit's `store` take the store's
  `Spoken` beside its schema, so no tool opens a store whose events go
  unchecked.
- **BREAKING**: a store's backend in the cloud, `Backend::Cloud`, names
  the host that `host.toml` attaches, beside the cloud's origin: the
  principal that the store's sync acts as.
- weir-resident takes `weir-instance` and `serde_json` as dependencies
  of its own, no longer only of its tests.

## Capabilities

### New Capabilities

- `commit-checks`: the check of each event of a commit against what
  the store's object checks before it takes a push: what `Spoken`
  holds, the order and the measure of each check, the principal an
  event's maker is held to, and the form of a refused commit.

### Modified Capabilities

- `tool-stores`: a tool opens its store with the store's `Spoken`, and
  a commit holds no event of a batch that the checks refuse.
- `store-sync`: a store's backend in the cloud names the host that
  `host.toml` attaches, the principal the store's sync acts as.
- `resident-test-kit`: a kit opens its test's store with the `Spoken`
  that the test gives.

## Impact

- `crates/weir-resident`: a new `src/check.rs` and its tests;
  `src/store.rs`'s `Opening`, `OpenStore::commit` and `CommitError`;
  `src/sync.rs`'s `Backend` and `backend_of`; `src/kit/mod.rs`'s
  `Kit::store`; the tests that open a store, `tests/cloud.rs` among
  them; `Cargo.toml` and `moon.yml`.
- README's row of `weir-resident`.
- Each tool that opens a store gives its `Spoken` when it takes weir's
  revision: its spoken versions, which its gate holds to the cloud's pin
  (`each-tool-offers-only-schema-versions-the-cloud-speaks@91d76824b72e`),
  its generated `check`, and its makers' fields. That is each tool's
  change, in its own repository.
- No change to the cloud, to LiveStore, or to weir's schemas and
  generator.
