# Proposal

## Why

A gate counts an approval only from a member who is on one of its teams
when they sign
(`a-gate-counts-an-approval-only-from-its-teams@57c8d11f9248`). Two
tools count approvals, and weir holds the one reader of the host's copy
of the account's ledger, through which both count, so that neither
parses the ledger's form
(`weir-reads-the-hosts-copy-of-the-ledger-for-every-tool@5adddd8af51f`).
The copy syncs while `host.toml` names its account, and a tool opens it
as the store `ledger` of its account
(`a-store-syncs-with-its-object-while-host-toml-names-its-drive@7903314dfdbc`,
`the-ledgers-copy-opens-as-the-store-ledger-of-its-account@5571e78d3612`).
The cloud's ledger schema holds the team events at its version 3,
published at `boomdrivedev/schemas` `2b5a07ba` and marked beta. weir
reads none of them yet, so no tool can say who is on a team.

## What Changes

- A new crate, `weir-ledger`, the moon project `ledger`: the reader of
  the host's copy of an account's ledger.
- `weir-ledger` holds the ledger's events as Rust that `weir schema gen`
  writes from `stores/ledger` of the pinned copy, versions 1, 2 and 3,
  and a test holds the committed Rust to the generator's output.
- `weir-ledger` gives the opening of an account's copy: its LiveStore
  schema, with each event of the ledger and no table, and the ledger as
  the cloud speaks it, with each version that the pinned copy marks
  stable, the generated check and no event that names its maker.
- `weir-ledger` reads the copy's team events from its log, whatever
  schema the tool opened it with, and folds them in the log's order:
  a team made, renamed and removed, and a member added and removed.
- It answers the teams that stand at a moment: each team's id, name,
  description and members, as member ids. It finds a team by its name,
  and tells a team that holds no member apart from a name that no team
  holds.
- It refuses the copy whole, naming the entry, where a team event fails
  its version's check or comes out of its team's order.
- `weir-resident` gives `OpenStore::events`: each event of a store's
  log whose name is one of those asked, in the log's order, with its
  number, its name and its arguments. It refuses a store that is shut.
- weir's shell pins `boomdrivedev/schemas` at `2b5a07ba`, the first
  commit whose ledger schema holds version 3. That commit changes
  nothing of `calls/host`.
- Whether a member can see a drive waits on the ledger's grants, which
  the ledger's form does not yet hold. A member's keys, and the check of
  each team event's signature and of its `previous`, come with the
  reading of keys. Neither is in this change.

## Capabilities

### New Capabilities

- `ledger-teams`: weir reads each team of an account's ledger, and its
  members at a moment, from the host's copy, for every tool that counts
  approvals.

### Modified Capabilities

- `tool-stores`: a tool reads the events of its store's log by name, in
  the log's order.

## Impact

- `crates/weir-ledger`: new, with `Cargo.toml`, `moon.yml`, the
  generated `src/events/`, the opening, the reader and their tests.
- `crates/weir-resident`: `store.rs` (`OpenStore::events` and its
  refusal), `Cargo.toml` (`livestore-sqlite`) and a test module.
- `Cargo.toml`: `weir-ledger` among `members`, and `livestore-sqlite`
  at the source and revision of weir's other LiveStore crates.
- `.moon/workspace.yml`: the project `ledger`. `treefmt.nix`: the
  generated folder left out, as `weir-attach`'s bodies are.
- `devenv.yaml` and `devenv.lock`: the pin of the published schemas.
- The bolt lands on main only once a stable set holds ledger version 3,
  and the pin names that set
  (`each-tool-offers-only-schema-versions-the-cloud-speaks@b23fcb837246`).
- Each tool that counts approvals takes `weir-ledger` in a change of its
  own.
