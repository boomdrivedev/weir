# Spec Delta

## ADDED Requirements

### Requirement: A ledger copy's health names the head that its take refused

Where a take of a ledger copy's head refuses the new head, the copy's health SHALL name the refusal: the new head's size and root, the last head's where the host took one, which root the copy's events do not produce, and the time on the store's clock of the refusal. A later take that refuses SHALL replace it, and the first take that takes a head SHALL drop it. No other take, failure or sync SHALL drop it while the store is open.

#### Scenario: A refused head in the health
- **WHEN** a ledger copy took the head at size 2, and its take refuses a head at size 4 over a ledger whose event 2 the fake cloud changed
- **THEN** the copy's health names the head refused at size 4 with its root, the head at size 2 with its root, and the root at size 4 that the copy's events do not produce, at a time no earlier than the copy's opening

#### Scenario: A head taken after a refusal
- **WHEN** a ledger copy's take refuses a head, and its next take takes a head that extends the last
- **THEN** the copy's health names no refused head

#### Scenario: A take that fails after a refusal
- **WHEN** a ledger copy's take refuses a head, and its next take fails, the fake cloud answering the key's address 404
- **THEN** the copy's health still names the refused head
