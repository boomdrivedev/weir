# store-sync Specification

## Purpose
A tool's store and its backend: the store's object in the cloud while the host's `host.toml` names the store's drive, and no backend otherwise; the sync token that each connection carries; and the proof against the cloud's Worker run locally. A host here is a machine that `host.toml` attaches to the cloud.

## Requirements

### Requirement: A store's backend follows host.toml

Where a tool gives the path of a `host.toml`, weir SHALL give a store of a drive the cloud's object as its backend only where that file names the drive and lists the store among the drive's stores, and no backend otherwise. An opening that gives neither a path nor a sync of the tool's own SHALL give no backend. The opening SHALL answer which backend it took, and for the cloud's object, the host as which it syncs.

#### Scenario: A drive that host.toml names
- **WHEN** a tool opens `notes_<drive>` with the path of a `host.toml` that names `<drive>` with `stores = ["notes"]`, with the cloud origin `https://cloud.example` and the host `hst-21fe31dfa154a261626bf854046fd227`
- **THEN** the store's backend is the cloud's object at `https://cloud.example`, as the host `hst-21fe31dfa154a261626bf854046fd227`

#### Scenario: The drive local on an attached host
- **WHEN** a tool opens `notes_local` with the path of a `host.toml` that names the drive `local` with `stores = ["notes"]`
- **THEN** the store's backend is the cloud's object at the file's cloud origin, as the host that the file attaches

#### Scenario: A drive that holds the store
- **WHEN** a tool opens `notes_<drive>` with the path of a `host.toml` that names `<drive>` with `stores = ["files", "notes"]`
- **THEN** the store's backend is the cloud's object at the file's cloud origin

#### Scenario: A drive that does not hold the store
- **WHEN** a tool opens `notes_<drive>` with the path of a `host.toml` that names `<drive>` with `stores = ["files"]`
- **THEN** the store has no backend, and weir asks for no token

#### Scenario: A drive that lists no stores
- **WHEN** a tool opens `notes_<drive>` with the path of a `host.toml` that names `<drive>` and gives it no `stores`
- **THEN** the store has no backend, and weir asks for no token

#### Scenario: A drive that host.toml does not name
- **WHEN** a tool opens `notes_<drive>` with the path of a `host.toml` that names only another drive
- **THEN** the store has no backend

#### Scenario: A host that is not attached
- **WHEN** a tool opens `notes_<drive>` with a path where no `host.toml` is
- **THEN** the store has no backend, and weir reads no key

### Requirement: A host.toml that does not read refuses the opening

Where a `host.toml` is at the path the tool gives and weir cannot read it as an attachment, weir SHALL refuse to open the store, whatever its drive, naming the file and each refusal, and SHALL make no folder and take no lock.

#### Scenario: A host.toml of a later format
- **WHEN** a tool opens `notes_<drive>` with the path of a `host.toml` that names the format `weir-attachment/2`
- **THEN** weir refuses the opening, naming the file and its `format`

#### Scenario: The drive local beside a host.toml that does not read
- **WHEN** a tool opens `notes_local` with the path of a `host.toml` that names the format `weir-attachment/2`
- **THEN** weir refuses the opening, naming the file and its `format`, and the store's folder is not made

### Requirement: A store with no backend opens no connection

A store with no backend SHALL keep its events on the host, and SHALL open no connection and ask for no token for as long as it is open.

#### Scenario: A store of local, open and committed
- **WHEN** a tool opens `notes_local`, commits an event and shuts the store
- **THEN** no connection was opened and no sync token was asked for

### Requirement: A store syncs at the Worker's sync route

A store with the cloud as its backend SHALL open its sync as a WebSocket upgrade at `/sync` of `host.toml`'s `cloud_origin`, over `wss` for an `https` origin and `ws` for an `http` one, with the store's id and the transport `ws` in its query and no payload.

#### Scenario: The address of a store's sync
- **WHEN** a store `notes_<drive>` syncs with the cloud origin `https://cloud.example`
- **THEN** its upgrade asks `wss://cloud.example/sync?storeId=notes_<drive>&transport=ws`

#### Scenario: A cloud served on this machine
- **WHEN** a store `notes_<drive>` syncs with the cloud origin `http://localhost:8787`
- **THEN** its upgrade asks `ws://localhost:8787/sync?storeId=notes_<drive>&transport=ws`

#### Scenario: A sync over TLS
- **WHEN** a store's client opens a `wss` upgrade to a server that does not speak TLS
- **THEN** the upgrade fails in the TLS handshake, and not for want of TLS in the client

### Requirement: Each upgrade carries the store's sync token

Before each connection of a store's sync, the first and each reconnection, weir SHALL ask for a sync token of the store, giving the token it holds, and SHALL send it as `Authorization: Bearer <token>` on the upgrade. weir SHALL hold the token in memory alone, and no file, line, log or error SHALL hold it.

#### Scenario: The first connection
- **WHEN** a store `notes_<drive>` with the cloud as its backend opens its first connection
- **THEN** weir asks for a token of `notes_<drive>` holding none, and the upgrade carries `Authorization: Bearer` and the token given

#### Scenario: A reconnection after the cloud ends the socket
- **WHEN** the server closes a store's socket with 4401, and the token source then gives a new token
- **THEN** weir asks again, giving the token it held, and the next upgrade carries the new token

### Requirement: Each upgrade carries what the host says of itself

A tool MAY give its host's facts when it opens a store that syncs through `host.toml`, and MAY change them at any time while the store is open. Each upgrade of that store, a reconnect's too, SHALL carry the facts as they stand when it is written.

#### Scenario: A change between two connections
- **WHEN** a store opened with facts loses its connection, its tool changes the facts, and the store connects again
- **THEN** the first upgrade carried the first facts and the second the changed ones, and no call was made

### Requirement: A store without its host's facts says nothing of the host

A store that is opened with no facts, that syncs as its tool gives, or that has no backend, SHALL send no header of a host's facts and make no call about hosts by itself. It SHALL answer its tool that it takes no facts.

#### Scenario: A store opened with no facts
- **WHEN** a tool opens a store with no facts and gives some later
- **THEN** the store answers that it takes none, its upgrade carries no such header, and neither call is made

### Requirement: A change of a host's facts goes by the call

While a store is connected and the cloud does not hold its host's facts as they stand, weir SHALL give them by the call: one call at a time, always the newest. Facts equal to those that the cloud holds SHALL make no call. A call that fails SHALL be tried again on a backoff, until one goes through or a new connect has carried the facts. A change made while a connect is on its way SHALL go by the call once the connection stands.

#### Scenario: Equal facts
- **WHEN** a tool gives a connected store the facts that it gave before
- **THEN** no call reaches the cloud

#### Scenario: A change during a connect
- **WHEN** a tool changes the facts after an upgrade was written and before the cloud answers it
- **THEN** the changed facts reach the cloud by one call once the connection stands

#### Scenario: A call that fails
- **WHEN** the cloud answers a change 503, and the tool changes the facts again before the next try
- **THEN** the next try carries the newest facts, and no third call is made

#### Scenario: A new connect during the tries
- **WHEN** the cloud fails each change, and the store loses its connection and connects again
- **THEN** the new upgrade carries the changed facts, and no further call is made

### Requirement: A connect refused for its facts waits longer each time

Where the cloud answers an upgrade that carried facts 400, weir SHALL give the same facts by the call to have the cloud's words, since the socket's client keeps no body of the answer. Where the call is refused, the same facts SHALL go again only after a wait that grows from a second to ten minutes, and facts that change SHALL connect at once. The refusal SHALL stop no ask for a sync token.

#### Scenario: Facts that the cloud refuses until they change
- **WHEN** the cloud refuses a store's facts at each connect, and later the tool changes them to ones that the cloud takes
- **THEN** each wait between two connects is longer than the one before, and the store connects at the change, before that wait has ended

### Requirement: An open store says who is connected

An open store SHALL give its tool, when it asks, the hosts connected to the store as the cloud lists them, with the moment at which weir asked, on a clock that never jumps. weir SHALL make no such ask by itself. The ask SHALL end at the tool's bound and at the store's shut. Where LiveStore shut the store by itself (resident-ends), the ask SHALL fail with the words of the closed store.

#### Scenario: Who is connected
- **WHEN** a tool asks who is connected to its store, and the cloud lists `deneb`
- **THEN** the answer holds `deneb` with its facts, at a moment between the tool's ask and the answer, and one ask reached the cloud

#### Scenario: A store that closes by itself during the ask
- **WHEN** a tool asks who is connected, the cloud does not answer, and a materializer of the store fails
- **THEN** that ask and each later one fail with the store, the cause and that it stays closed until the resident starts again

### Requirement: An open store says which connection stands

An open store SHALL give, with no call to the cloud, the connection that stands, its number and since when, or none, and a watch of its change. No two connections of one opening SHALL have the same number.

#### Scenario: A connection that breaks and comes back
- **WHEN** a store's connection closes and another stands
- **THEN** the watch gives none and then a connection with a higher number, and after the store's shut it gives none

### Requirement: A store whose token cannot be had stays on the host

Where a sync token cannot be had, the connection SHALL fail as one that cannot open, the store SHALL stay open on the host, and its commits SHALL still be held on disk. The failure SHALL name the call that failed and hold no part of a token, a statement or a key.

#### Scenario: A Worker that refuses the ask
- **WHEN** the token source refuses each ask for a store's token
- **THEN** no upgrade reaches the server, a commit to the store returns once its leader holds it on disk, and the store stays open

### Requirement: An opening waits on no network

weir SHALL open a store with the cloud as its backend without waiting on its first connection or its first pull, and SHALL pull from the store's object live once it connects.

#### Scenario: An object that cannot be reached
- **WHEN** a tool opens `notes_<drive>` whose `host.toml` names `<drive>` with `stores = ["notes"]` and whose cloud origin no server answers
- **THEN** the opening returns with the cloud as the store's backend, and a commit returns once its leader holds it on disk

### Requirement: A note reaches a second host through the store's object

Against the cloud's Worker, run locally in its local stage from a checkout of boomdrive-cloud, two hosts attached to the Account of one drive SHALL each open the test store of that drive through weir, each with the test store listed among the drive's stores of its `host.toml`, and an event that the first commits SHALL reach the second's store through the store's object.

#### Scenario: Two hosts of one drive
- **WHEN** the stage's member makes a drive and two attach codes, two hosts attach by them, each writes its `host.toml` with `test` added to the drive's stores, each opens `test_<drive>` in its own state folder, and the first commits `v1.NoteWritten`
- **THEN** the second's store holds that note within 30 seconds, and no file of either store's folder holds a sync token that either host was given

### Requirement: A connection's open stops at the family's limit

Each connection of a store's sync, the first and each reconnection, SHALL open its TCP connection, its TLS and its upgrade within `weir-bounded`'s `TRY_FOR`. A connection that is not open at the limit SHALL fail as one that cannot open, the store SHALL stay open on the host, and its sync SHALL try again.

#### Scenario: A server that never answers the upgrade
- **WHEN** a store's sync reaches a server that takes the TCP connection and never answers the upgrade
- **THEN** the sync ends that connection `TRY_FOR` after its token's ask, asks for a token again no sooner, and the store stays open

### Requirement: A store's ask for its token ends at the store's shut

Each ask for a store's sync token SHALL run on the store's runtime as a future, not as a blocking task, and SHALL be given the store's halt, so that the store's shut ends an ask in flight at once.

#### Scenario: A store shut during its token's ask
- **WHEN** a store's token source holds each ask until the halt it is given is set, and the store shuts during its first ask
- **THEN** the ask ends within a second of the shut, and no upgrade reaches the server

### Requirement: The cloud's refusal of a store's token is kept for an hour

Where the Worker refuses the ask for a store's sync token with one of its typed refusals, at a status under 500, whether weir-attach asks it or the source of a sync that the tool gives, the store's sync SHALL fail each connection with that refusal, asking for no token, until an hour after it, and SHALL then ask again. The sync SHALL keep no other failure of the ask: each other failure SHALL fail its own connection alone, and the next connection SHALL ask again.

#### Scenario: A cloud that refuses the ask
- **WHEN** the token source refuses each ask for the token of `notes_<drive>` 401 with `key`, and the sync opens three connections, a fourth an hour less a second after the refusal, and a fifth an hour after it
- **THEN** the sync asks once for the first four connections, each failure names `notes_<drive>` and `key`, and the sync asks again for the fifth

#### Scenario: A failure that is not the cloud's refusal
- **WHEN** the token source fails each ask of three connections with a try that reached no Worker, a try stopped at its limit, a 503, a 500 with no refusal, a 500 with a refusal, a host that is not attached, or a key that is not kept
- **THEN** the sync asks for each of the three connections

#### Scenario: A tool's source whose ask the cloud refuses
- **WHEN** a store of `<drive>` syncs as its tool gives, the tool's source refuses each ask 401 with `unregistered`, and the sync opens three connections
- **THEN** the source is asked once, and each failure names `notes_<drive>` and `unregistered`

### Requirement: A failed pull is tried again

Where a store's pull from its object fails, other than for a different log, the store's sync SHALL pull again after LiveStore's backoff, as it pushes again after a failed push, and SHALL not wait for a later event to pull. The store SHALL stay open.

#### Scenario: A pull the object fails
- **WHEN** the store's object fails the store's first pull with LiveStore's unknown error
- **THEN** the sync pulls again within ten seconds, half a second or more after the first pull, and the store stays open

### Requirement: A refused push waits on the store

Where the cloud's object refuses a push of a store, the store SHALL stay open, SHALL keep each event of the push and each event after it, and SHALL take each later commit. Its sync SHALL send the events again on LiveStore's backoff until the object takes them, with no act of the tool or the person. weir SHALL take back no event and drop none.

#### Scenario: Two notes refused until the cause is fixed
- **WHEN** a store's backend refuses each push as the cloud's object does, its tool commits a note and then a second note, and later the backend takes each push
- **THEN** the store's tables hold both notes while the backend refuses them, and once it takes pushes the backend holds both notes in the order of their commits

### Requirement: A store syncs as its tool gives

Where a tool opens a store with a sync of its own, a cloud origin, a principal and a source of sync tokens, weir SHALL give the store, whatever its drive, the cloud's object at that origin as its backend, synced as that principal, and SHALL read no `host.toml` and no key for it. The opening SHALL answer that backend.

#### Scenario: A drive given a sync
- **WHEN** a tool opens `notes_<drive>` with a sync of its own, with the cloud origin `https://cloud.example` and the principal `principal-1`
- **THEN** the store's backend is the cloud's object at `https://cloud.example` that the tool gives, as the principal `principal-1`

#### Scenario: The drive local given a sync
- **WHEN** a tool opens `notes_local` with a sync of its own, with the cloud origin `https://cloud.example` and the principal `principal-1`
- **THEN** the store's backend is the cloud's object at `https://cloud.example` that the tool gives, as the principal `principal-1`

### Requirement: An opening gives host.toml or a sync, never both

weir SHALL refuse an opening that gives both the path of a `host.toml` and a sync of the tool's own, naming both, and SHALL make no folder and take no lock.

#### Scenario: An opening that gives both
- **WHEN** a tool opens `notes_<drive>` with the path of a `host.toml` that names `<drive>` and with a sync of its own
- **THEN** weir refuses the opening, naming `host.toml` and the tool's sync, and the store's folder is not made

### Requirement: weir asks the tool for a token only when the one it holds is due

Before each connection of a store that syncs as its tool gives, weir SHALL send the token it holds, and SHALL ask the tool's source for none, where that token is for the store and is not due by the host's clock. Otherwise weir SHALL ask the source, giving the token it holds, and SHALL hold the token that the source gives.

#### Scenario: A given token not due
- **WHEN** the tool's source gives a token of `notes_<drive>` that ends fifteen minutes on, and the server closes each socket of the store's sync
- **THEN** the source is asked once, and the first two upgrades carry that token

#### Scenario: A given token due
- **WHEN** the tool's source gives a token of `notes_<drive>` that ends four minutes on and then a second token, and the server closes each socket of the store's sync
- **THEN** the source is asked twice, given the first token at its second ask, and the second upgrade carries the second token

### Requirement: A token of another store fails its connection

Where the tool's source gives a token for another store, weir SHALL fail that connection with words that name both stores and no part of the token, SHALL not hold that token, and SHALL ask the source again at the next connection. The store SHALL stay open.

#### Scenario: A given token of another store
- **WHEN** the tool's source gives a token of `notes_other` at each ask for a token of `notes_<drive>`
- **THEN** no upgrade reaches the server, the source is asked again at the next connection, the sync's last error names `notes_other` and `notes_<drive>` and holds no part of the token, and the store stays open

### Requirement: The ledger's copy follows the account that host.toml names

Where a tool gives the path of a `host.toml`, weir SHALL give the ledger's copy of an account, the store `ledger` opened with the account's id in place of a drive's, the cloud's object as its backend where that file's account is that account, whatever drives the file names, and no backend otherwise. The stores that a drive lists SHALL never give the ledger's copy a backend.

#### Scenario: The ledger's copy of the file's account
- **WHEN** a tool opens `ledger_acct-1` with the path of a `host.toml` whose account is `acct-1`, which names no drive, with the cloud origin `https://cloud.example` and the host `hst-21fe31dfa154a261626bf854046fd227`
- **THEN** the store's backend is the cloud's object at `https://cloud.example`, as the host `hst-21fe31dfa154a261626bf854046fd227`

#### Scenario: The ledger's copy of another account
- **WHEN** a tool opens `ledger_acct-2` with the path of a `host.toml` whose account is `acct-1`
- **THEN** the store has no backend, and weir asks for no token

#### Scenario: A drive that lists the ledger
- **WHEN** a tool opens `ledger_<drive>` with the path of a `host.toml` whose account is `acct-1` and which names `<drive>` with `stores = ["ledger"]`
- **THEN** the store has no backend, and weir asks for no token

#### Scenario: The ledger's copy's first connection
- **WHEN** the ledger's copy `ledger_acct-1` has the cloud as its backend and opens its first connection
- **THEN** weir asks for a token of `ledger_acct-1` holding none, and the upgrade asks `/sync` with the store's id `ledger_acct-1` and carries `Authorization: Bearer` and the token given

### Requirement: An open store gives its drive's registry

Where a tool asks an open store with the cloud as its backend for its drive's registry, weir SHALL give the registry of the sync token that the store's sync holds, with no ask, while that token is for the store and not due. Otherwise weir SHALL ask for the store's next token, giving the token it holds, SHALL hold the token given for the store's next connection, and SHALL give that token's registry. A token that holds no registry SHALL give none.

#### Scenario: The registry of the token held
- **WHEN** a store's sync connected with a token, not due, that holds the registry `registry.example/acme` with the path `shop`, and its tool asks for the drive's registry twice
- **THEN** each ask gives that registry, and the token source gave one token in all

#### Scenario: The registry of the next token
- **WHEN** a store's sync holds a token with four minutes left and the registry `registry.example/acme`, the token source's next token holds `registry.example/other`, and the tool asks for the drive's registry
- **THEN** the token source is asked, given the token held, and the tool gets `registry.example/other`

#### Scenario: A cloud that names no registry
- **WHEN** a store's sync holds a token with no registry, not due, and its tool asks for the drive's registry
- **THEN** the store answers that the cloud names none, which is no failure

### Requirement: A store with no backend gives no registry

Where a tool asks a store with no backend for its drive's registry, weir SHALL refuse, saying that the store has no backend, and SHALL ask for no token. That refusal SHALL differ from the answer that the cloud names no registry.

#### Scenario: The registry of a store with no backend
- **WHEN** a tool opens `notes_local` with no `host.toml` and asks for the drive's registry
- **THEN** weir refuses, naming `notes_local` and that it has no backend

### Requirement: A registry whose token cannot be had fails in words

Where the ask for the token fails, the ask for the registry SHALL fail with the failure's words, which name the store and hold no part of a token, a statement or a key, and the store SHALL stay open. Where the cloud refused the ask, by a connection or by an ask for the registry, neither SHALL ask for a token until an hour after the refusal.

#### Scenario: A registry's ask that the cloud refuses
- **WHEN** the token source refuses each ask for the token of `notes_<drive>` 401 with `key`, and the tool asks for the registry twice and the sync then opens a connection
- **THEN** the token source is asked once, and each of the three failures names `notes_<drive>` and `key`

#### Scenario: A registry's ask after a connection's refusal
- **WHEN** the token source refuses the token's ask of a store's first connection 401 with `key`, and the tool then asks for the registry
- **THEN** the ask fails naming `key`, and the token source was asked once

#### Scenario: A registry's ask that reaches no cloud
- **WHEN** the token source fails each ask as one that reached no cloud, and the tool asks for the registry twice
- **THEN** each ask fails in that failure's words, and the token source is asked for each

### Requirement: An ask for the registry ends at its bound and at the shut

An ask for a store's registry SHALL end at the bound that the tool names, or at `weir-bounded`'s `TRY_FOR` where that is shorter, and at once at the store's shut, and SHALL say which ended it. An ask of a shut store SHALL fail as shut, with no ask for a token.

#### Scenario: A token source that never answers
- **WHEN** the token source never answers, and one tool asks for the registry with a bound of two seconds and another with a bound of an hour
- **THEN** the first ask fails two seconds on and the second `TRY_FOR` on, each naming the store and how long it waited

#### Scenario: A store shut during the registry's ask
- **WHEN** the token source holds each ask until its halt is set, a tool asks for the registry, and the store shuts
- **THEN** the ask fails within a second of the shut, saying that the store is shut

#### Scenario: The registry of a shut store
- **WHEN** a tool shuts a store and then asks for the drive's registry
- **THEN** the ask fails, saying that the store is shut, and the token source is asked no more
