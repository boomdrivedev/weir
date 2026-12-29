# ledger-store-heads Specification

## Purpose
Each store's signed heads, as the ledger orders them: an account's under the copy's last head, and a computer's own up to its last entry. From them the read answers the first head that holds an act, and whether the act's key counts for good, so that the ledger orders each act against each revocation.

## Requirements

### Requirement: The read gives each store's heads as the ledger holds them

weir SHALL read each `v1.HeadWritten` under the last head taken as a store's head, with its entry, store, drive, size, root and checkpoint, and with its writer, the cloud or a host, as `writtenBy` says, each as the ledger holds it. weir SHALL read no store's tree, and check no checkpoint's signature in an account's ledger. In a computer's own ledger, the heads that the read gives SHALL be those that `ledger-local` counts, and the other requirements here SHALL hold of those alone.

#### Scenario: A store's two heads
- **WHEN** the fake cloud writes a `v1.HeadWritten` of `notes` of the drive D by the host H1 at size 4 at entry 3 and one by the cloud at size 9 at entry 5, each with a checkpoint that no key signed, and the copy takes the head at size 5
- **THEN** the read gives both heads, each with its entry, writer, size, root and checkpoint as written, and refuses neither

### Requirement: The first head that holds an act

weir SHALL answer the head that holds an act, asked by its store, its drive and its number in that store, and by its host for the drive `local`. The answer SHALL be the first entry whose head of that store and drive, and of that host for `local`, has a size of at least the act's number and is of the store's own tree. An act's number is 1 or more, and no head SHALL hold the number 0. Where no head holds the act, the answer SHALL say so.

#### Scenario: A head that holds an act
- **WHEN** the copy is the one of "A store's two heads", and the act numbered 7 of `notes` of D is asked
- **THEN** the head that holds it is the one of entry 5, at size 9, with its root and its checkpoint

#### Scenario: An act that no head holds yet
- **WHEN** the copy is the one of "A store's two heads", and the act numbered 12 of `notes` of D is asked
- **THEN** the answer is that no head holds it, naming the last head taken

#### Scenario: An act with no place in its log
- **WHEN** the act numbered 0 of `notes` of D is asked, and the ledger holds a head of `notes` of D
- **THEN** the answer is that no head holds it

#### Scenario: A host's own store
- **WHEN** a `v1.HeadWritten` of `notes` of the drive `local` by the host H1 at size 4 is under the head, and the act numbered 2 of `notes` of `local` on the host H2 is asked
- **THEN** the answer is that no head holds it

### Requirement: The caller answers which heads are of the store's own tree

The ledger holds no store's tree, so the caller SHALL answer whether the act's store, as it lies now, has a head's root at the head's size. weir SHALL ask it of each head that reaches the act, in the ledger's order, until one is the store's own. Where the caller cannot tell, weir SHALL give the caller's error and no answer.

#### Scenario: A head of another tree than the store's
- **WHEN** the copy is the one of "A store's two heads", the act numbered 2 of `notes` of D is asked, and its store answers that the head of entry 3 is not of its own tree and that the head of entry 5 is
- **THEN** the head that holds it is the one of entry 5

#### Scenario: A store that cannot tell its tree
- **WHEN** a head reaches the act, and the act's store cannot be read
- **THEN** weir gives the caller's error, and no answer of the act

### Requirement: An act's key counts for good once its head is in the ledger

weir SHALL answer whether a key K stood for a principal P for an act. With E the entry of the first head that holds the act, the answer SHALL be never held, where no registration of K for P comes before E; else revoked, naming the revocation's entry, where one comes before E; else forbidden, naming the setting's entry, where K is a member's plain key and the setting at E forbids it; else for good at E.

#### Scenario: A key revoked before the head
- **WHEN** the act numbered 7 of `notes` of D is held by the head at entry 5, and K, registered for the member at entry 1, is revoked at entry 4
- **THEN** the answer is revoked at entry 4

#### Scenario: A key revoked after the head
- **WHEN** the act numbered 7 of `notes` of D is held by the head at entry 5, and K, registered for the member at entry 1, is revoked at entry 6
- **THEN** the answer is for good at entry 5

#### Scenario: A key revoked after a head of another tree
- **WHEN** the one head that reaches the act numbered 7 of `notes` of D is at entry 5 and is not of the store's own tree, and K, registered for the member at entry 1, is revoked at entry 6
- **THEN** the answer is revoked at entry 6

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
