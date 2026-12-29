# Spec Delta

## MODIFIED Requirements

### Requirement: An act's key counts for good once its head is in the ledger

weir SHALL answer whether a key K stood for a principal P for an act. With E the entry of the first head that holds the act, the answer SHALL be never held, where no registration of K for P comes before E; else revoked, naming the revocation's entry, where one comes before E; else forbidden, naming the setting's entry, where K is a member's plain key and the setting at E forbids it; else for good at E.

#### Scenario: A key revoked before the head
- **WHEN** the act numbered 7 of `notes` of D is held by the head at entry 5, and K, registered for the member at entry 1, is revoked at entry 4
- **THEN** the answer is revoked at entry 4

#### Scenario: A key revoked after the head
- **WHEN** the act numbered 7 of `notes` of D is held by the head at entry 5, and K, registered for the member at entry 1, is revoked at entry 6
- **THEN** the answer is for good at entry 5

#### Scenario: A key that the member never held
- **WHEN** the act numbered 7 of `notes` of D is held by the head at entry 5, and K is registered for another member
- **THEN** the answer is never held

#### Scenario: Plain keys forbidden before the head
- **WHEN** a member's plain key P is registered at entry 3 while allowed, plain keys are forbidden at entry 4, and the head that holds the act numbered 7 of `notes` of D is at entry 5
- **THEN** the answer for P is forbidden, naming entry 4, and the answer for the member's security key is for good at entry 5

#### Scenario: Plain keys forbidden after the head
- **WHEN** a member's plain key P is registered at entry 3 while allowed, the head that holds the act numbered 7 of `notes` of D is at entry 5, and plain keys are forbidden at entry 6
- **THEN** the answer for P is for good at entry 5

#### Scenario: A machine's plain key and a ledger with no setting
- **WHEN** a machine's plain key is registered in a ledger with no setting, and a later head holds the act
- **THEN** the answer for the machine's key is for good at that head's entry

### Requirement: An act with no head in the ledger counts on its host alone

Where no head under the last head taken holds the act, weir SHALL answer never held where the ledger never registered K for P under the head, revoked where a revocation of K for P comes under it, forbidden, naming the setting's entry, where K is a member's plain key and the setting at the head forbids it, and on the host only where K stands for P otherwise. No such answer SHALL count the act for good.

#### Scenario: No head yet and a standing key
- **WHEN** no head holds the act numbered 12 of `notes` of D, and K stands for the member at the head
- **THEN** the answer is on the host only

#### Scenario: No head yet and a revoked key
- **WHEN** no head holds the act numbered 12 of `notes` of D, and K was registered for the member and then revoked under the head
- **THEN** the answer is revoked, naming the revocation's entry

#### Scenario: No head yet and a plain key
- **WHEN** no head holds the act numbered 12 of `notes` of D, a member's plain key P stands under the head, and the act is asked at a head before the entry that forbids plain keys and at a head after it
- **THEN** the first answer is on the host only, and the second is forbidden, naming that entry
