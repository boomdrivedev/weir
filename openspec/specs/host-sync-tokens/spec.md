# host-sync-tokens Specification

## Purpose
A sync token for one store of an attached host's drive: what weir gives its caller, when the token is due for renewal, how weir renews it while the caller holds it, and the test that takes one from the cloud's Worker run locally.

## Requirements

### Requirement: A sync token is the Worker's token, its store and its end

weir SHALL give a sync token as the token the Worker gave, the store id it names, and its end, read from the answer's `expires_at` in RFC 3339. weir SHALL refuse an answer whose store is not the one asked for, or whose end does not read. The token's debug form SHALL show its store and its end and no part of the token.

#### Scenario: A token given
- **WHEN** the Worker answers a sync token's ask for `test_atlas` with 200, the token `bds1.abc`, the store `test_atlas` and `expires_at` `2026-12-01T10:15:00Z`
- **THEN** weir gives the token `bds1.abc` for `test_atlas`, ending at 2026-12-01 10:15:00 UTC, and its debug form holds no part of `abc`

#### Scenario: A token of another store
- **WHEN** the Worker answers a sync token's ask for `test_atlas` with a token for `test_boreas`
- **THEN** weir refuses the answer, naming both stores

### Requirement: A sync token is due for renewal five minutes before its end

A sync token SHALL be due for renewal from five minutes before its end, by the time its caller gives. weir SHALL read no clock of its own for it.

#### Scenario: Six minutes left
- **WHEN** the caller asks whether a token that ends at 10:15:00 is due, at 10:09:00
- **THEN** it is not due

#### Scenario: Five minutes left
- **WHEN** the caller asks whether a token that ends at 10:15:00 is due, at 10:10:00
- **THEN** it is due

### Requirement: weir renews a held token before it ends, and keeps none

Given the token its caller holds for a store, weir SHALL give that token back, with no call, where it is for the store asked and not due. Otherwise it SHALL ask the Worker for a new token and give that. `weir-attach` SHALL keep no token past the call. An open store's sync is such a caller: it holds its store's token in memory between its connections, and gives it back at each ask.

#### Scenario: A held token not due
- **WHEN** the caller asks for a sync token of `test_atlas`, holding one for `test_atlas` with ten minutes left
- **THEN** weir gives the held token, and no connection reaches the Worker

#### Scenario: A held token due
- **WHEN** the caller asks for a sync token of `test_atlas`, holding one for `test_atlas` with four minutes left
- **THEN** weir asks the Worker once, and gives the new token

#### Scenario: A held token of another store
- **WHEN** the caller asks for a sync token of `test_atlas`, holding one for `test_boreas`
- **THEN** weir asks the Worker for a token of `test_atlas`

### Requirement: A sync token is asked for under the attachment of host.toml

weir SHALL ask for a sync token at the `cloud_origin` of the `host.toml` its caller names, signed by the key kept for that `host.toml`. Where no `host.toml` is at the path, weir SHALL refuse, saying that the host is not attached, and send nothing.

#### Scenario: A host that is not attached
- **WHEN** a caller asks for a sync token with a path where no `host.toml` is
- **THEN** weir refuses, saying that the host is not attached, and sends nothing

### Requirement: A tool on an attached host gets a sync token from the cloud's Worker

Against the cloud's Worker, run locally in its local stage from a checkout of boomdrive-cloud, weir SHALL attach a host by a code that the stage's member took, take a sync token for the test store of the member's drive, and renew it, each by the calls of version 1.

#### Scenario: Attached, given and renewed
- **WHEN** the stage's member makes a drive and takes an attach code, and weir attaches with the code, writes `host.toml`, asks for a sync token of `test_<drive>`, asks again holding that token, then asks again holding that token with its end moved to four minutes from now
- **THEN** the attach names the key's host id and the member's drive, the first token names `test_<drive>` and ends about fifteen minutes on, the second ask gives the held token back, and the third gives another token for the same store

#### Scenario: An attach resent
- **WHEN** weir attaches again with the same code and key
- **THEN** the Worker names the same host

#### Scenario: A store of no drive of the account
- **WHEN** weir asks for a sync token of `test_` and a drive id that the account does not hold
- **THEN** the call fails with the refusal `store`

#### Scenario: A forge token's statement taken
- **WHEN** weir asks for a forge token of a repository that no drive of the account registers
- **THEN** the call fails with the refusal `unregistered`, so the Worker took its statement

### Requirement: A sync token keeps the registry that its answer names

Where the Worker's answer to a sync token's ask names the drive's registry, the sync token that weir gives SHALL keep it: the registry's `name`, the drive's `path` in it and whether it is `hosted`, each as the answer gives it. Where the answer's `registry` is null, or the answer holds none, the token SHALL hold no registry.

#### Scenario: A token whose answer names a registry
- **WHEN** the Worker answers a sync token's ask for `test_atlas` with a `registry` of the name `registry.example/acme`, the path `shop` and `hosted` true
- **THEN** the token that weir gives holds that name, that path and `hosted` true

#### Scenario: A registry that is not the hosted one
- **WHEN** the Worker answers a sync token's ask for `test_atlas` with a `registry` of the name `registry.example/acme`, the path `shop` and `hosted` false
- **THEN** the token that weir gives holds that name, that path and `hosted` false

#### Scenario: A token whose answer names no registry
- **WHEN** the Worker answers one sync token's ask with `registry` null, and another with no `registry`
- **THEN** weir gives each token, and neither holds a registry

#### Scenario: A registry of another form
- **WHEN** the Worker answers a sync token's ask with 200 and a `registry` that lacks `path`
- **THEN** the call fails, naming the sync token call, and gives no token

### Requirement: A held token gives its registry back

Where weir gives a held sync token back with no call, the token SHALL hold the registry that it held. A renewed token SHALL hold the registry of its own answer alone.

#### Scenario: A held token with a registry, not due
- **WHEN** the caller asks for a sync token of `test_atlas`, holding one for `test_atlas` with ten minutes left and the registry `registry.example/acme`
- **THEN** weir gives the held token with that registry, and no connection reaches the Worker

#### Scenario: A registry changed at the renewal
- **WHEN** the caller asks for a sync token of `test_atlas`, holding one with four minutes left and the registry `registry.example/acme`, and the Worker's answer names `registry.example/other`
- **THEN** the new token holds `registry.example/other`
