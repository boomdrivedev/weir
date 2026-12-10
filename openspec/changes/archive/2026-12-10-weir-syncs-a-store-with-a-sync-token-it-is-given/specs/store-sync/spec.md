## MODIFIED Requirements

### Requirement: A store's backend follows host.toml

Where a tool gives the path of a `host.toml`, weir SHALL give a store the cloud's object as its backend only where that file names the store's drive. The drive `local`, a drive that `host.toml` does not name, a path where no `host.toml` is, and an opening that gives neither a path nor a sync of the tool's own SHALL each give the store no backend. The opening SHALL answer which backend it took, and for the cloud's object, the host that `host.toml` attaches, as which the store syncs.

#### Scenario: A drive that host.toml names
- **WHEN** a tool opens `notes_<drive>` with the path of a `host.toml` that names `<drive>`, with the cloud origin `https://cloud.example` and the host `hst-21fe31dfa154a261626bf854046fd227`
- **THEN** the store's backend is the cloud's object at `https://cloud.example`, as the host `hst-21fe31dfa154a261626bf854046fd227`

#### Scenario: The drive local on an attached host
- **WHEN** a tool opens `notes_local` with the path of a `host.toml` that names a drive
- **THEN** the store has no backend

#### Scenario: A drive that host.toml does not name
- **WHEN** a tool opens `notes_<drive>` with the path of a `host.toml` that names only another drive
- **THEN** the store has no backend

#### Scenario: A host that is not attached
- **WHEN** a tool opens `notes_<drive>` with a path where no `host.toml` is
- **THEN** the store has no backend, and weir reads no key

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

## ADDED Requirements

### Requirement: A store syncs as its tool gives

Where a tool opens a store with a sync of its own, a cloud origin, a principal and a source of sync tokens, weir SHALL give a store of a drive other than `local` the cloud's object at that origin as its backend, synced as that principal, and SHALL read no `host.toml` and no key for it. The opening SHALL answer that backend. A store of the drive `local` SHALL have no backend, and weir SHALL ask the tool's source for no token.

#### Scenario: A drive given a sync
- **WHEN** a tool opens `notes_<drive>` with a sync of its own, with the cloud origin `https://cloud.example` and the principal `principal-1`
- **THEN** the store's backend is the cloud's object at `https://cloud.example` that the tool gives, as the principal `principal-1`

#### Scenario: The drive local given a sync
- **WHEN** a tool opens `notes_local` with a sync of its own, commits an event and shuts the store
- **THEN** the store has no backend, no connection was opened, and the tool's source was asked for no token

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
