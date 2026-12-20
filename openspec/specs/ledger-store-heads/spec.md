# ledger-store-heads Specification

## Purpose
Each store's signed heads, as the account's ledger orders them under the copy's last head. From them the read answers the first head that holds an act, and whether the act's key counts for good, so that the ledger orders each act against each revocation.

## Requirements

### Requirement: The read gives each store's heads as the ledger holds them

weir SHALL read each `v1.HeadWritten` and `v1.HourlyHeadWritten` under the last head taken as a store's head, with its entry, store, drive, size, root and checkpoint, and with its host where the event names one, each as the ledger holds it. weir SHALL check no checkpoint's signature and no store's tree.

#### Scenario: A store's two heads
- **WHEN** the fake cloud writes a `v1.HeadWritten` of `notes` of the drive D at size 4 at entry 3 and a `v1.HourlyHeadWritten` of it at size 9 at entry 5, each with a checkpoint that no key signed, and the copy takes the head at size 5
- **THEN** the read gives both heads, each with its entry, size, root and checkpoint as written, and refuses neither

### Requirement: The first head that holds an act

weir SHALL answer the head that holds an act, asked by its store, its drive and its number in that store, and by its host for the drive `local`. The answer SHALL be the first entry whose head of that store and drive, and of that host for `local`, has a size of at least the act's number. Where no head under the last head taken holds it, the answer SHALL say so.

#### Scenario: A head that holds an act
- **WHEN** the copy is the one of "A store's two heads", and the act numbered 7 of `notes` of D is asked
- **THEN** the head that holds it is the one of entry 5, at size 9, with its root and its checkpoint

#### Scenario: An act that no head holds yet
- **WHEN** the copy is the one of "A store's two heads", and the act numbered 12 of `notes` of D is asked
- **THEN** the answer is that no head holds it, naming the last head taken

#### Scenario: A host's own store
- **WHEN** a `v1.HeadWritten` of `notes` of the drive `local` by the host H1 at size 4 is under the head, and the act numbered 2 of `notes` of `local` on the host H2 is asked
- **THEN** the answer is that no head holds it

### Requirement: An act's key counts for good once its head is in the ledger

weir SHALL answer whether a key K stood for a principal P for an act. With E the entry of the first head that holds the act, the answer SHALL be: for good at E, where K was registered for P before E and no revocation of K comes before E; revoked, naming the revocation's entry, where one comes before E; and never held, where no registration of K for P comes before E.

#### Scenario: A key revoked before the head
- **WHEN** the act numbered 7 of `notes` of D is held by the head at entry 5, and K, registered for the member at entry 1, is revoked at entry 4
- **THEN** the answer is revoked at entry 4

#### Scenario: A key revoked after the head
- **WHEN** the act numbered 7 of `notes` of D is held by the head at entry 5, and K, registered for the member at entry 1, is revoked at entry 6
- **THEN** the answer is for good at entry 5

#### Scenario: A key that the member never held
- **WHEN** the act numbered 7 of `notes` of D is held by the head at entry 5, and K is registered for another member
- **THEN** the answer is never held

### Requirement: An act with no head in the ledger counts on its host alone

Where no head under the last head taken holds the act, weir SHALL answer on the host only where K stands for P at the head, revoked where a revocation of K for P comes under the head, and never held where the ledger never registered K for P under the head. No such answer SHALL count the act for good.

#### Scenario: No head yet and a standing key
- **WHEN** no head holds the act numbered 12 of `notes` of D, and K stands for the member at the head
- **THEN** the answer is on the host only

#### Scenario: No head yet and a revoked key
- **WHEN** no head holds the act numbered 12 of `notes` of D, and K was registered for the member and then revoked under the head
- **THEN** the answer is revoked, naming the revocation's entry
