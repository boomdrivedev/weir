## MODIFIED Requirements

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
