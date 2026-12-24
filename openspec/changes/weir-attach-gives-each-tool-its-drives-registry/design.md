# Design

## Context

See proposal.md for why. The claims this design rests on, each at its
newest accepted version:

| Claim | Version |
|---|---|
| `a-timber-sync-tokens-answer-names-the-drives-registry` | `c9a9c123b0c8` |
| `timber-binds-the-registry-of-the-checkouts-drive` | `0530fb986adc` |
| `a-change-of-registry-takes-effect-at-the-next-publish` | `260ab6acdf42` |
| `a-machine-attaches-once-through-weir-attach-for-every-tool` | `2d3bc0d0975c` |
| `each-tool-offers-only-schema-versions-the-cloud-speaks` | `1d0eeebff959` |
| `a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach` | `47e68fef4e8d` |
| `a-sync-token-is-renewed-five-minutes-before-its-end` | `194b6af68fe9` |
| `a-stores-sync-keeps-the-clouds-refusal-of-its-token-for-an-hour` | `829ea74a901e` |
| `no-wait-on-another-tool-holds-a-resident-past-its-bounds` | `0e646af9467f` |
| `weirs-code-names-no-tool-of-the-family-and-no-source` | `3e9d1926a474` |
| `weirs-test-code-names-no-tool-either` | `eefaa714b65f` |

What stands today:

- weir's shell pins the published schemas at `f3135766`, whose
  `calls/host` marks versions 1 to 7 stable. weir-attach sends and reads
  version 7, and the generated `v7::SyncTokenAnswer` holds `registry`.
- `SyncToken::of_answer` in `crates/weir-attach/src/tokens.rs` reads the
  answer and drops `registry`.
- In `crates/weir-resident/src/sync.rs`, `TokenSource` holds the store's
  token, which each connection (`headers_from`) and each take of a ledger
  head ask. `AttachedTokens` gives it weir-attach's `SyncToken` whole.
- weir-resident opens no socket for a client. The socket stays each
  tool's, whose code calls the open store.

## Goals / Non-Goals

**Goals:**

- A tool on an attached host reads its drive's registry with one call on
  its open store, and makes no call to the cloud of its own.
- One rule for each ask of a store's token, whoever asks.

**Non-Goals:**

- No move of the pinned set, and no generated file changes. The bolt's
  last chore holds the set to the stable branch.
- No tool's socket message, command or binding of the registry.
- No credential of the registry, and no check of its name's form past the
  published schema.
- No registry in the health of a store, in `host.toml` or in any file.
- The kit's fake cloud names no registry. A tool's test gives a source of
  its own, whose token holds one.

## Decisions

### 1. `SyncToken` holds `Option<DriveRegistry>`

`tokens.rs` gains `pub struct DriveRegistry { pub name: String, pub path:
String, pub hosted: bool }`, a plain value with `Clone`, `Debug`,
`PartialEq` and `Eq`, exported by `lib.rs`. `SyncToken` gains the field,
`registry() -> Option<&DriveRegistry>`, and `with_registry(self,
DriveRegistry) -> SyncToken`, with which a caller that rebuilds a token, a
tool's own source or a test, gives one. `SyncToken::new` keeps its three
arguments and gives none, so no caller breaks. The debug form shows the
registry, which is no secret, and still no part of the token.

The field's docs say that the cloud names a registry for the store that
publishes the drive's versions, naming no tool, and cite the claim.

A null `registry` and an absent one both read as none. The published
answer is null where the drive has none and absent for every store that
never has one, and a tool knows which of the two its store is. The
generated type gives both as `None`.
- Not taken: an enum of three. It would read the answer past the
  generated type, for a difference that no caller acts on: with neither
  does a tool have a registry to publish to.
- Not taken: the generated `v7::SyncTokenAnswerRegistry` made public. It
  would tie each tool to a version of the calls.

### 2. The open store gives the registry through its own token source

`OpenStore::registry(&self, within: Duration) ->
Result<Option<DriveRegistry>, RegistryError>`, async, in `store.rs`, calls
the new module `crates/weir-resident/src/registry.rs`. It asks the store's
`TokenSource`, as a connection does. So a held token answers at once, and
a renewed one is held for the next connection. Both backends answer alike,
`host.toml`'s and a sync of the tool's own, since both hold a `SyncToken`.

A registry that the owner changed reaches a tool at the next token, at
most ten minutes after the one held was given. The claims bind a publish
to the registry of its sign-in, and an attached host's sign-in is its sync
token.
- Not taken: a new token at each ask. It signs and calls once for each
  publish, and a publish could then not name its registry while the cloud
  is briefly away, though the store holds a good token.
- Not taken: only the last token's registry, with no ask. A tool that asks
  before the first connection would read "none" where the cloud was never
  asked.
- Not taken: the registry in `SyncHealth`. Health is read with no call,
  and has no answer before the first token.

### 3. One function asks for a store's token

The body of `headers_from` past its halt check moves into one function of
`sync.rs`, over the store's id, its `TokenSource`, its `Memory` and its
`Halt`, which gives the `SyncToken` or the failure's words. It holds, in
this order: the refusal kept, answered with no ask; the ask; the refusal
kept anew where the cloud refused; and the last error. `headers_from` and
`registry.rs` both call it, so an ask for the registry never asks past a
refusal, and its failure shows in the store's health as each token ask's
does. The words stay those of today. The ledger head's take keeps its own
ask, which answers a typed `CallError`.

### 4. The ask is bounded as a take of the ledger's head is

`registry.rs` runs the ask through `weir_bounded::grouped`, to the shorter
of the tool's `within` and `TRY_FOR`, under the store's halt, as
`ledger_head::take_within` does. weir-attach's own policy can wait longer
than a client's bound for a line, so the tool names its bound. At the
bound, the ask is dropped with its call, and leaves no last error, since
nothing failed.

`RegistryError` is one enum with `Display` and `Error`:

| Variant | When |
|---|---|
| `NoBackend { store }` | the store has no backend; nothing was asked |
| `Token { store, why }` | the token's ask failed, or a refusal is kept; `why` holds decision 3's words |
| `AtLimit { store, limit }` | the bound passed first |
| `Shut { store }` | the store is shut, or shut during the ask |

`registry.rs` holds an inner function over decision 3's parts and the
bound, so its tests run on a paused clock with no store open.

### 5. Tests

Each scenario has a test of its name in snake case: weir-attach's in
`src/tests/tokens.rs`, through the tests' Worker, and weir-resident's in a
new `src/tests/registry.rs`, with token sources of its own beside a server
on 127.0.0.1. No test names a tool: the stores are `test_atlas` and
`notes_<drive>`, and the registry is `registry.example/acme`.

## Risks / Trade-offs

- [A publish within ten minutes of a change of registry goes to the old
  one] → The version stays readable where it was published, and its record
  names that registry.
- [A connection and an ask for the registry can each ask for a token at
  one moment] → Both tokens are good, and the later one is held. A take of
  the ledger's head already meets a connection so.
- [A refusal met by an ask for the registry stops the sync's asks for an
  hour] → It is the refusal that the next connection would meet: the same
  call, for the same store.
