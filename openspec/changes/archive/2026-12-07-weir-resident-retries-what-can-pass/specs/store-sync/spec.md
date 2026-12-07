## ADDED Requirements

### Requirement: The cloud's refusal of a store's token is kept for an hour

Where the Worker refuses the ask for a store's sync token with one of its typed refusals, at a status under 500, the store's sync SHALL fail each connection with that refusal, asking for no token, until an hour after it, and SHALL then ask again. The sync SHALL keep no other failure of the ask: each other failure SHALL fail its own connection alone, and the next connection SHALL ask again.

#### Scenario: A cloud that refuses the ask
- **WHEN** the token source refuses each ask for the token of `notes_<drive>` 401 with `key`, and the sync opens three connections, a fourth an hour less a second after the refusal, and a fifth an hour after it
- **THEN** the sync asks once for the first four connections, each failure names `notes_<drive>` and `key`, and the sync asks again for the fifth

#### Scenario: A failure that is not the cloud's refusal
- **WHEN** the token source fails each ask of three connections with a try that reached no Worker, a try stopped at its limit, a 503, a 500 with no refusal, a 500 with a refusal, a host that is not attached, or a key that is not kept
- **THEN** the sync asks for each of the three connections

### Requirement: A failed pull is tried again

Where a store's pull from its object fails, other than for a different log, the store's sync SHALL pull again after LiveStore's backoff, as it pushes again after a failed push, and SHALL not wait for a later event to pull. The store SHALL stay open.

#### Scenario: A pull the object fails
- **WHEN** the store's object fails the store's first pull with LiveStore's unknown error
- **THEN** the sync pulls again within ten seconds, half a second or more after the first pull, and the store stays open
