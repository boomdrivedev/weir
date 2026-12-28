# Spec Delta

## ADDED Requirements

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
