# Design

## Context

See proposal.md for why. weir's shell pins `boomdrivedev/schemas` at
`2b5a07ba`, and `WEIR_PUBLISHED_SCHEMAS` names that copy's folder in the
Nix store. Two crates read it: weir-attach builds its calls' bodies from
`calls/host`, and weir-ledger builds the ledger's events from
`stores/ledger`. No other crate reads the copy.

`ac3cdcf1` against `2b5a07ba`, as the two commits stand:

| Folder | `2b5a07ba` | `ac3cdcf1` |
|---|---|---|
| `calls/host` | versions 1 to 3, all stable | versions 1 to 4, all stable. Version 4 holds version 3's fifteen bodies, unchanged file for file but `Refusal` and `shared`, and six new bodies |
| `calls/host/v4/Refusal` | | `refused` takes `drive` and `issuer` beside version 3's nineteen words |
| `calls/sync` | none | version 1, stable: `SnapshotAnswer` and `LedgerSnapshot` |
| `stores/ledger` | versions 1 and 2 stable, 3 beta: five team events | versions 1 to 3, all stable. Version 3 adds `DriveAccessGranted`, `DriveAccessRemoved`, `HostKeyRegistered` and `LocalDomainJoined`, and its shared definitions grow |

weir's generator writes the Rust of both folders at `ac3cdcf1` with no
change of its own: tried in a scratch folder while this change was
written, it wrote `calls/host` versions 1 to 4, version 3 the same as the
committed `v3.rs`, and `stores/ledger` versions 1 to 3, version 3's
`HostKeyRegistered` as the variant `V3HostKeyRegistered`.

The cloud names each ledger event's maker in its definition of the
ledger, `authors` in `workers/control-plane/src/ledger/definition.ts`,
and takes such an event only from that maker's principal
(`an-event-that-names-its-maker-is-pushed-by-its-maker@2ad4f8c4d86b`).
It lists every ledger event but `v1.HeadWritten` among its method's
writes, which it refuses whole from any client.

## Goals / Non-Goals

**Goals:**

- weir's shell pins the set that production speaks and flume pins, so
  the family's tools build from one set.
- Each crate that reads the copy speaks the newest version that the set
  holds, and its checks hold it to the set.
- A host's commit of a team event to its ledger copy stays refused
  before it waits on the copy, once version 3 is spoken.

**Non-Goals:**

- No crate reads `calls/sync` in this change.
- weir-attach makes none of version 4's three new calls.
- weir's commit check takes no list of the ledger's method writes.
- No schema is added or changed, in weir or in the published set.

## Decisions

### 1. The pin moves to `ac3cdcf1`, the set that flume pins

`devenv.yaml`'s URL names
`ac3cdcf11df06eff7eb14e14e7c8a3bf4425d736`, and `devenv update schemas`
writes the lock, as a move of the pin is made
(`weir-pins-the-published-schemas-as-an-input-of-its-shell@8c006c5f9bcb`).
Its commit says production speaks it, and a tool's main pins only such a
set (`each-tool-offers-only-schema-versions-the-cloud-speaks@b31e31f4711e`).
flume pins the same commit, so weir and flume build from one set
(`a-tool-builds-each-schema-only-from-its-pinned-set@1efdfff8b3be`).

Not taken: `c2cb046`, staging's set of the same build, which no main
pins; keeping `2b5a07ba`, a staging set whose ledger version 3 is beta
and which holds no `calls/sync`.

The test tasks that read the copy take `$WEIR_PUBLISHED_SCHEMAS` among
their inputs, and its store path changes with the pin, so each runs
again (`a-test-tasks-key-changes-only-with-what-its-tests-read@97cf1ca4d38d`).

### 2. weir-attach speaks host calls version 4

The generator writes `src/bodies/` again, which gains `v4.rs`. The crate
takes `written::v4` in place of `written::v3`, `VERSION` is 4, and each
call posts to `/host/v4/<call>`. The crate sends and reads version 4's
bodies alone, as it read version 3's alone, and the generated modules of
older versions stay as the generator writes them
(`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@4c1fc17f2245`,
`weir-instance-holds-the-one-check-of-a-value-against-its-version@a811e75b8816`).
The statement keeps the form `<word>.v1 <name>`, and the socket's
upgrade keeps `/host/v1/connect`: the cloud routes each call at
`/host/v<N>/<call>` for each version, and the socket at version 1 alone.

The six calls' bodies are the same at version 4 as at version 3, so no
field, limit or answer of a call changes. The crate's `Body` list keeps
its thirteen bodies. Version 4's agent identity, local ledger and join
calls are not made.

Not taken: keeping the calls at `/host/v3/` under the new pin, which
reads an older version while a newer one stands.

### 3. A refusal of `drive` or `issuer` is read as a refusal

weir reads a body of a status other than 200 as the Worker's refusal
only where version 4's `Refusal` takes it, and gives its `refused` and
`words` as the Worker spelled them. At version 3 a refusal of `drive`
failed that check, and the call failed as one answered with no refusal.
At version 4 it is a refusal: the call fails naming the call, the
status, `drive` and the words, and is not tried again. The cloud answers
`issuer` with 503, which weir reads as busy whatever its body and tries
again under its policy
(`an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff@947e1b7e17c7`);
its schema takes it. The cloud gives both on the agent identity call,
which weir-attach does not make, and weir reads each call's refusal
through the one `Refusal` reader, so the scenarios use the sync token's
ask.

### 4. weir-ledger speaks ledger versions 1, 2 and 3

`SPOKEN` is `[1, 2, 3]`, each version that the pinned copy's marks call
stable, which the existing test holds. The ledger is a signed history,
so every event that its entries hold is read, `v1.HostKeyRegistered`
beside `v3.HostKeyRegistered`
(`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@4c1fc17f2245`,
`each-schema-version-holds-only-what-it-adds-replaces-or-drops@e6fc32f2c279`,
`timbers-ledger-is-one-object-for-each-account@244e23dbf25e`). The
generator names the later variant `V3HostKeyRegistered`
(`a-stores-generated-event-is-checked-and-names-a-later-version-in-its-variant@53fa238b6479`).
The opening's schema takes the four new events, each with a materializer
that writes nothing, as it takes the others, so it still holds each
event of the generated list and no table of the ledger's.

### 5. The spoken ledger names each maker as the cloud does

`spoken().makers` lists each event of the pinned set whose maker the
cloud's definition names, with the field that names it:

| Field | Events |
|---|---|
| `host` | `v1.HeadWritten` |
| `member` | `v1.DriveStarted`, `v1.FirstKeyRegistered`, `v1.FirstRoleRegistered`, `v1.MemberKeyRegistered`, `v3.LocalDomainJoined` |
| `by` | `v1.MemberKeyRevoked`, `v1.RoleGranted`, `v1.RoleRemoved`, `v2.MachineKeyRegistered`, `v2.MachineKeyRevoked`, `v3.DriveAccessGranted`, `v3.DriveAccessRemoved`, `v3.TeamMade`, `v3.TeamMemberAdded`, `v3.TeamMemberRemoved`, `v3.TeamRemoved`, `v3.TeamRenamed` |

The cloud's definition names no maker of `v1.HostKeyRegistered`,
`v1.HostKeyRevoked`, `v1.HourlyHeadWritten`, the three local domain
events of version 2 and `v3.HostKeyRegistered`. Its
`v3.DriveRetirementAsked` and `v3.DriveRetired` are in no published set,
so the list leaves them out. Each event is named by its generated type,
`<v1::HeadWritten as Event>::NAME`, as flume's own makers are, and a
test holds the list whole and holds each field to one that its event's
schema in the pinned copy requires
(`a-reader-names-each-event-by-its-stores-generated-definition@0f28ed886071`).

weir-resident's commit checks a maker against the store's principal, the
host that `host.toml` attaches
(`weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store@af7d6c0dd600`,
`a-refused-push-waits-on-its-copy-and-is-shown@5c931fec158d`). So a
host's `v3.TeamMade`, whose `by` names a member, is refused for its
maker at the commit, where it was refused as of a version that the
cloud did not speak, and the scenario "A host writes no team event"
holds. A host's own `v1.HeadWritten` is taken. A copy with no backend
checks no maker, so a tool may commit a team event to a copy opened with
no `host.toml`; that copy lives in the data folder and nothing it holds
is pushed (`a-history-that-only-its-host-holds-lives-in-the-data-folder@f145316728bf`).
The read tests keep their own spoken ledger with no maker, since they
open the copy with no backend.

The test of the refusal opens the copy through weir's opening with a
`host.toml` in a scratch folder that attaches a host to `acct-1`, and a
source of sync tokens that refuses each ask, so the copy has the cloud
as its backend, syncs as the host and reaches no network, as
weir-resident's own tests of a maker do.

Not taken: keeping `makers` empty, under which a host's team event
passes the commit and waits on the copy as a refused push; and a list of
the makers spelled by name, which a renamed event would not fail.

### 6. The team reader classes the four events as carrying nothing

The class table of `teams.rs` gains the four events as events that carry
nothing for the teams, and the fold passes over them. The team events
stay version 3's five team events, and the test of the classes holds
them to those five and the four others to the class that carries
nothing, where it held the team events to the whole of version 3
(`a-reader-names-each-event-by-its-stores-generated-definition@0f28ed886071`,
`weir-reads-the-hosts-copy-of-the-ledger-for-every-tool@5adddd8af51f`).

### 7. No schema changes, and no table is built again

weir's tree holds no schema, and the change writes none: the copy's
versions only grow (`a-released-schema-version-only-grows@7420e75352dd`).
A reader that takes a new set builds its tables again from its log
(`a-reader-ignores-properties-its-pinned-set-lacks@642fda32dab3`):
weir-ledger reads the teams from the copy's log, and its copy holds only
`build`; weir-attach keeps no table. So nothing is built again.
`calls/sync/v1` lands in the copy, and the change
`a-host-takes-only-a-ledger-head-that-extends-its-last` generates and
reads it.

## Risks / Trade-offs

- [weir's commit check holds no list of the ledger's method writes, so
  a host's commit of a ledger event that names no maker passes it, and
  the cloud refuses the push whole.] → No tool commits such an event,
  as weir-ledger only reads. The gap stood before this change, which
  narrows it.
- [The cloud's ledger version 3 holds two events that no published set
  holds yet.] → A later pin brings them, and the class test and the
  makers test fail until each is classed and listed.
- [The cloud's main speaks host calls past version 4.] → weir speaks
  what the stable set holds, and a later pin moves it.
