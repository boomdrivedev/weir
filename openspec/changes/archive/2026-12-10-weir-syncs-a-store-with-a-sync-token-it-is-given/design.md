# Design

## Context

See proposal.md for why.

A tool opens its store for a drive through `weir_resident::store::open`
with an `Opening`. Its field `attached: Option<Attached>` gives the path
of a `host.toml` and a source of sync tokens, the `Tokens` seam.
`sync::backend_of` reads the file: where it names the store's drive, the
store's backend is `Backend::Cloud { origin, host }`, and the store
syncs as that host. Otherwise the store has no backend.
`AttachedTokens`, the source that a tool on an attached host gives,
asks `weir_attach::sync_token`, which gives back the held token where it
is for the store and not due, and otherwise asks the Worker under the
host's key.

Before each connection, the header provider of `sync::headers` asks the
source, giving the token it holds, and sends the token it gets as
`Authorization: Bearer <token>`. Where the source fails with the cloud's
typed refusal, at a status under 500, the provider keeps the refusal in
the store's health and asks nothing for an hour. Each other failure
fails its own connection alone. The watch on LiveStore's backend keeps
each failure of the sync as the health's last error. The commit's check
compares each event that names its maker with the store's principal,
which is the host of `Backend::Cloud`.

A CI job has neither a `host.toml` nor a host key. Its tool gets a sync
token by a trade of its own with the cloud, and gives it to weir.

The claims this design rests on:

- `a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@2972bac5a375`:
  the cause. A CI job's store syncs with the sync token that its tool
  trades for, in place of `host.toml`, and the tool trades again when
  the token is due.
- `a-store-syncs-with-its-object-while-host-toml-names-its-drive@2edddd294d83`:
  this design departs from its words "and has no backend otherwise". A
  store that its tool gives a sync has a backend with no `host.toml`.
  The cause above decides it, and decision 1 is proposed to Boom as a
  decision that changes this claim.
- `a-sync-token-is-renewed-five-minutes-before-its-end@194b6af68fe9`:
  weir-resident is the caller that gives the time. It reads the system
  clock for the given sync, as `AttachedTokens` does, and asks the
  tool's source only from five minutes before the held token's end.
- `a-stores-sync-keeps-the-clouds-refusal-of-its-token-for-an-hour@829ea74a901e`:
  one rule for both sources of tokens.
- `a-tool-opens-its-store-for-a-drive-through-weir-resident@fc50793fcba9`
  and `the-residents-skeleton-is-the-one-weir-crate-that-keeps-state@378624c881e2`:
  the held token lives in weir-resident's memory of the store's sync.
- `a-host-that-is-not-attached-serves-one-drive-named-local@6abac519532f`
  and `an-unattached-host-keeps-one-drive-of-its-own-named-local@e58deacd7e60`:
  the drive `local` never syncs, whatever the tool gives.
- `weir-attach-forms-the-address-of-each-socket-at-the-clouds-origin@c289cfc1c20a`:
  the given origin is a `weir_attach::Origin`, and the sync's address is
  `sync::url_of` of it, as for `host.toml`'s origin.
- `an-event-that-names-its-maker-is-pushed-by-its-maker@2ad4f8c4d86b`
  and `weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store@178337a30175`:
  the maker check reads the store's principal, and a given sync names
  it.
- `an-agent-acts-as-a-principal-of-its-own@7b868f3c87f2`: the cloud
  takes a CI job's token as a principal of the cloud's own, which the
  tool names.
- `a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend@7d15cead2bbe`:
  a store given a sync answers the same health as a store that
  `host.toml` attaches.
- `a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins@ba7d2c17c5b7`:
  a host's calls. The trade is no host's call, since the job holds no
  host key, so it stays out of weir-attach in this change.
- `a-hosts-residents-restart-once-it-attaches-to-another-cloud@af32dae90af0`:
  a store's backend stays as it opened, and a given origin does too.
- `no-record-of-weirs-holds-a-secret@7e353b9f1b8d` and
  `no-credential-in-the-repository@a349a974ad13`: no debug form, error,
  log or file holds a given token, and no test holds a real one.
- `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`
  and `weirs-test-code-names-no-tool-either@eefaa714b65f`: the code and
  its tests name no tool, no forge and no CI service.
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c` and
  `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`:
  each test is a unit test against the fake sync server that the tests
  serve on 127.0.0.1.

## Goals / Non-Goals

**Goals:**

- A tool with no `host.toml` and no host key syncs its store with sync
  tokens that it gets itself.
- weir decides when a held token is due, for both sources, so no tool
  writes the rule again.
- A store given a sync keeps every other behavior of a synced store:
  its address, its health, its refusal rule, its maker check, its halt
  and its limit.

**Non-Goals:**

- The cloud's trade of a forge identity token for a sync token, and the
  call that asks for it. The tool makes that call, and weir-attach gains
  no call in this change.
- A tool's choice between `host.toml` and a sync of its own.
- A move of a given sync to another origin or principal while the store
  is open.

## Decisions

Decisions 1 to 4 are proposed to Boom as one decision,
`a-store-syncs-with-the-sync-its-tool-gives`, which changes
`a-store-syncs-with-its-object-while-host-toml-names-its-drive` and
names `a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity`
as its cause.

### 1. A tool gives a sync beside host.toml, and never both

`sync.rs` gains the public struct `Given`, beside `Attached`:

- `origin: weir_attach::Origin`, the cloud's origin;
- `principal: String`, the principal as which the cloud takes the
  tool's tokens;
- `tokens: Arc<dyn Tokens>`, the tool's source of sync tokens.

Its debug form shows the origin and the principal and nothing of the
source. `Opening` gains the field `given: Option<Given>`, which
`Opening::new` sets to `None`. An opening that gives both `attached`
and `given` is refused with the new `OpenError::AttachedAndGiven`,
whose words name `host.toml` by its path and the given sync by its
origin, before any folder is made or any lock is taken.
`backend_of` takes both and reads no `host.toml` for a given sync.

- Not taken: one field of an enum in place of `attached`. It makes two
  sources a type error, and it breaks each tool's opening at once,
  where an added field breaks only a struct literal.
- Not taken: a given sync that wins over `host.toml` silently. It
  hides a tool's mistake, and a store syncs through one source.

### 2. A given sync is a backend of its own

`Backend` gains the variant `Given { origin: Origin, principal: String }`:
the store's object in the cloud at `origin`, synced with the tool's
tokens as `principal`. The opening answers it, and `OpenStore::backend`
gives it. `leader_sync` makes the same sync for it as for
`Backend::Cloud`: the same address, the same retries, the same watch,
the same memory of the health, `TRY_FOR` for each connection's open,
and the store's halt for each ask. The store's principal for the
commit's check is the variant's `principal`.

- Not taken: `Backend::Cloud` with the principal in its field `host`.
  A tool that shows the host as which a store syncs would show a
  principal that is no host.

### 3. The tool names the principal

The tool gives the principal with the sync. weir checks each event that
names its maker against it, as it checks against the host of
`host.toml`. A store given a sync always has a principal.

- Not taken: a given sync with no principal, which checks no maker. A
  maker's event that does not name the job's principal would pass the
  host's check, and the cloud's object would refuse it. It would then
  wait on the copy for good
  (`a-refused-push-waits-on-its-copy-and-is-shown@9d364b2a05c5`).

### 4. weir asks the tool's source only when the held token is due

For a given sync, `leader_sync` gives the header provider a
crate-private source of its own, `GivenTokens`, which wraps the tool's
source. At each ask:

1. Where the held token is for the store and not due by
   `SyncToken::due` at `OffsetDateTime::now_utc()`, it gives the held
   token back and asks the tool's source nothing.
2. Otherwise it asks the tool's source, giving the held token and the
   store's halt.
3. Where the source gives a token for another store, it fails the ask
   with `CallError::Given`, whose words name both stores and no part of
   the token. The header provider does not hold that token, keeps the
   failure as the health's last error, and keeps no refusal, so the
   next connection asks again.

A failure of the tool's source is a `weir_attach::CallError`, as the
`Tokens` seam gives it, and the header provider keeps it as it keeps a
failure of weir-attach's ask: a `Failure::Refused` under 500 stops the
asks for an hour, and every other failure fails its own connection
alone. A tool that trades through the cloud gives the cloud's typed
refusal as such a failure.

The socket carries one token from its upgrade to its end. The store's
object ends the socket at the token's end, and the next connection
finds the held token due and asks the tool for a new one. So a store
that stays connected asks its tool once each token's life, with no
timer, as a store that `host.toml` attaches asks weir-attach.

- Not taken: an ask of the tool's source at each connection, with the
  tool to check the due time. Each tool would write the rule of
  `a-sync-token-is-renewed-five-minutes-before-its-end` again.
- Not taken: a timer that asks the tool at the due time while the
  socket is open. The socket keeps its token until the object ends it,
  so a new token reaches the cloud only at the next upgrade anyway.
- Not taken: an error type of the seam's own for the tool's source. Two
  error types would give one ask two refusal rules.

## Risks / Trade-offs

- [A host's clock that runs behind the cloud's] → weir asks the tool
  late, and the object ends the socket at the token's end. The next
  connection asks, as a store that `host.toml` attaches does.
- [A tool that gives a token whose end is past] → weir sends it once,
  and the cloud refuses the upgrade. The next connection finds it due
  and asks the tool again.
- [A tool whose source gives a token of another store at each ask] →
  each connection fails on LiveStore's bounded backoff, and the health's
  last error names both stores.
- [**BREAKING** for a tool that builds an `Opening` as a struct literal,
  or matches every variant of `Backend` or `OpenError`] → each tool
  takes weir at a pinned revision, and adds the field or the arm when
  it moves its pin.
