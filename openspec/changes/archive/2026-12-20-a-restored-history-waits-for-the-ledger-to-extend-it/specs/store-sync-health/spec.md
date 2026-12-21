# Spec Delta

## ADDED Requirements

### Requirement: A store's health names the proof that its restored history waits on

While a synced store's proof waits, its health SHALL name the proof, with the restored head and the ledger's head, and the store SHALL not be caught up. Its words of a copy that is behind SHALL say that the copy waits for the proof that the ledger's head extends its head, naming both heads. Once the proof holds, the health SHALL name no proof.

#### Scenario: A proof that waits in the health
- **WHEN** a copy of `notes_<drive>` restored at size 3 is opened with the object's head at size 5 as the ledger's head, and the fake cloud holds its answer to the proof's pull
- **THEN** the store's health names the proof that waits, with the restored head at size 3 and the ledger's head at size 5; it is not caught up, and its words of a copy that is behind name both heads

#### Scenario: A proof that holds leaves the health
- **WHEN** that proof then holds, and the copy takes the object's five events
- **THEN** the store's health names no proof, and the store is caught up

### Requirement: A store's health names the restore that its proof refused

Where a synced store's proof fails, its health SHALL keep the refusal for as long as the store is open: the restored head, the ledger's head, the root that the events give or the object's head, and the time on the store's clock of the refusal. The store SHALL not be caught up, and its words of a copy that is behind SHALL name the refusal. The heads are public, so the refusal SHALL hold no secret.

#### Scenario: A refused restore in the health
- **WHEN** the restore of a copy of `notes_<drive>` is refused as in "A restored copy that the object's events do not extend"
- **THEN** the store's health names the refusal, with the restored head at size 3, the ledger's head at size 5, the root that the events give at size 5, and a time no earlier than the store's opening; it is not caught up, and its words of a copy that is behind name the refusal
