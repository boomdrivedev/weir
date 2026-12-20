# Proposal

## Why

weir's shell pins `boomdrivedev/schemas` at `2b5a07ba`, a set of the
staging installation, whose ledger version 3 is beta and which holds no
`calls/sync`. A host takes its account ledger's signed head from the
snapshot ask of `calls/sync/v1`
(`a-hosts-snapshot-ask-cuts-its-account-ledger@8a56cea46103`), and a
tool's main pins only a set that production speaks
(`each-tool-offers-only-schema-versions-the-cloud-speaks@b31e31f4711e`).
`ac3cdcf1` is that set: production speaks it, and flume already pins it.
The change `a-host-takes-only-a-ledger-head-that-extends-its-last`
builds on it.

## What Changes

- weir's shell pins `boomdrivedev/schemas` at `ac3cdcf1`, so
  `WEIR_PUBLISHED_SCHEMAS` names a copy that holds `calls/host` versions
  1 to 4, `calls/sync` version 1 with its snapshot ask, and
  `stores/ledger` versions 1 to 3, each marked stable
  (`weir-pins-the-published-schemas-as-an-input-of-its-shell@8c006c5f9bcb`).
- Each weir crate speaks only the newest version that the set holds
  (`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@4c1fc17f2245`).
- weir-attach speaks host calls version 4: its generated bodies hold
  version 4, it sends and reads version 4's bodies, and it posts each
  call to `/host/v4/<call>`. It reads the two new refusals, `drive` and
  `issuer`, as refusals.
- weir-ledger's generated events hold version 3's four new events,
  `DriveAccessGranted`, `DriveAccessRemoved`, `HostKeyRegistered` and
  `LocalDomainJoined`. Its opening speaks ledger versions 1, 2 and 3 and
  takes the four events, and its team reader classes them as events that
  carry nothing for the teams.
- weir-ledger's spoken ledger names each event's maker as the cloud's
  ledger definition does: `by` for version 3's team and drive access
  events, `host` for `v1.HeadWritten`, and each other maker the cloud
  names. So the commit check still refuses a host's team event, which
  the cloud refuses whole.
- The change adds no schema and changes none
  (`a-released-schema-version-only-grows@7420e75352dd`).
- Not in this change: version 4's three new calls, an agent's identity,
  a local ledger's page and a local domain's join, which weir-attach
  does not make; and the read of `calls/sync/v1`, which the change
  `a-host-takes-only-a-ledger-head-that-extends-its-last` builds.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `host-calls`: each call posts to `/host/v4/<call>`, and a call refused
  with `drive` names the refusal.
- `host-calls-schema`: the pinned copy holds host calls versions 1 to 4,
  weir-attach writes version 4, and a refusal may name `drive` or
  `issuer`.
- `follow-releases`: the read posts to `/host/v4/follow-releases`, and
  its request and its answer are held to version 4's schema.
- `ledger-teams`: the ledger's version 3 holds nine events, the opening
  speaks versions 1, 2 and 3 with each event's maker as the cloud names
  it, a host's team event is refused for its maker, and the team reader
  classes version 3's four new events as carrying nothing for the teams.

## Impact

- `devenv.yaml` and `devenv.lock`: the pin of the published schemas.
- `crates/weir-attach`: the generated `src/bodies/` (a new `v4.rs`),
  `bodies.rs`, `calls.rs`, `error.rs` and every call's module and test
  that names version 3 or its path.
- `crates/weir-ledger`: the generated `src/events/`, `opening.rs`,
  `teams.rs` and their tests.
- Every test task that takes `$WEIR_PUBLISHED_SCHEMAS` among its inputs
  runs again, as the store path of the pinned copy changes.
- No other crate reads the pinned copy, and no crate keeps a table that
  the new set would build again
  (`a-reader-ignores-properties-its-pinned-set-lacks@642fda32dab3`).
