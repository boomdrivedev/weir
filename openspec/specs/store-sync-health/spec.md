# store-sync-health Specification

## Purpose
What an open store of a tool answers of its sync with the cloud when its tool asks: whether it is connected, how many of its events wait to go, its sync's last error and when it happened, and the refusal that stopped its token asks.

## Requirements

### Requirement: An open store answers its sync health

An open store with the cloud as its backend SHALL answer its sync health whenever its tool asks, at once and with no call to the network: whether it is connected, the count of its events that wait to go, its sync's last error with when it happened, and the refusal that stopped its token asks. Each part SHALL be the one at the moment of the ask.

#### Scenario: A store whose backend takes each event
- **WHEN** a store syncs with a backend that is connected and takes each push, and its tool commits a note and asks for the health once the backend holds the note
- **THEN** the health says connected, no event waits, no last error and no token refusal

### Requirement: A store's health says whether it is connected

A store's health SHALL say that it is connected while its sync's socket to the cloud is open, and not connected at all other times, as LiveStore's client reports its connection.

#### Scenario: A backend that falls and comes back
- **WHEN** the backend of a connected store goes down, and later comes up again
- **THEN** the health says not connected while the backend is down, and connected once it is up

### Requirement: A store's health counts the events that wait to go

A store's health SHALL count the events that its leader holds on the host and that the cloud has not yet confirmed.

#### Scenario: Two notes the backend does not take
- **WHEN** a store's backend fails each push, and its tool commits two notes
- **THEN** the health counts 2 events that wait, and once the backend takes pushes again and holds both notes, it counts 0

### Requirement: A store's health keeps its sync's last error

A store's health SHALL keep the last failure of its sync, of a token ask, a connection, a push or a pull, with its words and the time it happened. A later failure SHALL replace it, and nothing else SHALL clear it while the store is open. A server's answer that it is ahead SHALL NOT be a failure.

#### Scenario: A push that fails
- **WHEN** a store's backend fails each push with an error, and its tool commits a note
- **THEN** the health's last error holds the push's error, at a time no earlier than the store's opening

#### Scenario: A pull that fails
- **WHEN** a store's backend fails its next pull with an error
- **THEN** the health's last error holds the pull's error

#### Scenario: A server that is ahead
- **WHEN** a store's backend answers the store's first push that the server is ahead, then holds an event of another client, and then takes the pushes that follow
- **THEN** the health has no last error, and no event waits once the backend holds the store's note

#### Scenario: A failure that the sync gets past
- **WHEN** a store's push fails once and the backend then takes each push
- **THEN** the health is connected with no event waiting, and its last error still holds the push's error

### Requirement: A store's health names its token refusal

Where the cloud refused the ask for a store's sync token, and the store's sync keeps that refusal and asks for no token, the store's health SHALL name that refusal. The sync's first ask an hour or more after the refusal SHALL drop it from the health, and a refusal of that ask SHALL take its place. A token ask that fails in any other way SHALL be the last error alone, with no refusal.

#### Scenario: A cloud that refuses the host's key
- **WHEN** the token source refuses the ask for a store's token, naming the refusal `key`
- **THEN** the health's token refusal names the store and `key`, its last error names `key`, and it says not connected

#### Scenario: A token ask that reaches no cloud
- **WHEN** the token source fails each ask for a store's token as one that reached no cloud
- **THEN** the health has no token refusal, and its last error names that failure

#### Scenario: A refusal an hour old
- **WHEN** the token source refuses the first ask for the token of `notes_<drive>` 401 with `key` and gives a token for each later ask, and the sync opens a connection at the refusal, a second an hour less a second after it, and a third an hour after it
- **THEN** the health names the refusal after the first two connections; after the third it has no token refusal, and its last error still names `key`

### Requirement: No part of a token is in a store's health

No part of a sync token, a statement or a key SHALL be in a store's health: not in its last error, its token refusal, nor its debug form.

#### Scenario: A token given, and its upgrade refused
- **WHEN** the token source gives the token `secret-token-1`, and the server refuses each upgrade with 401
- **THEN** the health's last error names the refused upgrade, and neither the health's parts nor its debug form hold `secret-token-1`

### Requirement: A store with no backend answers that it has none

A store with no backend SHALL answer that it has no backend, with no connection, no count, no last error and no token refusal.

#### Scenario: A store of the drive local
- **WHEN** a tool opens `notes_local`, commits a note and asks for the store's health
- **THEN** the store answers that it has no backend

### Requirement: A shut store answers that it is not connected

After a store's shut, its health SHALL say that it is not connected. Its count of events that wait, its last error and its token refusal SHALL stay as they were at its shut.

#### Scenario: A store shut with an event that waits
- **WHEN** a store's backend fails each push, its tool commits a note, and then the tool shuts the store and asks for its health
- **THEN** the health says not connected, counts 1 event that waits, and holds the push's error as its last error
