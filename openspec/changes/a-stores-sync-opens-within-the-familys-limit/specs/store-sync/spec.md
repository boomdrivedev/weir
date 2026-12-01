## ADDED Requirements

### Requirement: A connection's open stops at the family's limit

Each connection of a store's sync, the first and each reconnection, SHALL open its TCP connection, its TLS and its upgrade within `weir-bounded`'s `TRY_FOR`. A connection that is not open at the limit SHALL fail as one that cannot open, the store SHALL stay open on the host, and its sync SHALL try again.

#### Scenario: A server that never answers the upgrade
- **WHEN** a store's sync reaches a server that takes the TCP connection and never answers the upgrade
- **THEN** the sync ends that connection `TRY_FOR` after its token's ask, asks for a token again no sooner, and the store stays open
