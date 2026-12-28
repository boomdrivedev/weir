# ledger-local Specification

## Purpose
The read of a computer's own ledger, a local trust domain's, which has no cloud. Its owner's signatures prove its entries in place of a cloud's signed head. The one read that gives an account's keys gives this ledger's owner, their keys and each machine's keys in the same forms, and says which of the two it read.

## Requirements

### Requirement: A computer's own ledger is read with no cloud

weir SHALL read a ledger copy that has no backend where its store is `ledger_local` and its first entry makes a local domain, a `LocalDomainMade` of version 2 or 4. It SHALL read it from its first entry to its last, and SHALL ask for no head of a cloud. The head that its answers name SHALL be the size and the root of the entries that it holds. An event whose name weir's definition lacks SHALL stop the read just before it, as in an account's ledger.

#### Scenario: A computer's own ledger
- **WHEN** the plain key A makes a local domain at entry 1, registers the owner's plain key B at entry 2, B registers the key D of the machine `deploy` at entry 3, and B revokes A at entry 4
- **THEN** the read gives the owner, by entry 1's digest, and names the head at size 4
- **AND** at entry 4 the owner's standing keys are A and B, at the head they are B, and D stands for `deploy`

### Requirement: The owner's signature proves each entry

weir SHALL hold the first entry to a signature by the key that it names, and each later entry to a signature by a key that stands for the owner before it in the log's order, and never by a time. A plain key of the owner's SHALL prove an entry as a security key does. An entry that is not so proved, or is neither an owner's key event nor a machine's, SHALL refuse the whole read, naming the entry's number.

#### Scenario: An entry signed by a key that was revoked before it
- **WHEN** the owner's key A is revoked at entry 3, and A signs a machine's key at entry 4
- **THEN** the read is refused whole, naming entry 4 and its signature

#### Scenario: An owner who revokes their last key
- **WHEN** the owner's one key A signs its own revocation at entry 2
- **THEN** the read gives no standing key of the owner at the head, and a further key that A signs at entry 3 refuses the read, naming entry 3

#### Scenario: A first entry that another key signed
- **WHEN** a `v4.LocalDomainMade` of the key A is signed by the key B
- **THEN** the read is refused whole, naming entry 1 and its signature

#### Scenario: A machine's key that a member signs for
- **WHEN** a `v2.MachineKeyRegistered` in a computer's own ledger names a member in `by`
- **THEN** the read is refused whole, naming the entry

#### Scenario: The schema's examples of a local domain
- **WHEN** weir builds the messages of the examples of a local domain's three events, of version 2 and of version 4, in the local domain that the version's shared definitions name
- **THEN** each signature and each possession verifies over its message under the key that it carries

### Requirement: Each entry follows the ones before it

Each entry SHALL come straight after the one before it. Each owner's key event but the first SHALL name the digest of the owner's last one, and each later entry the number and digest of an entry before it. A further key of the owner's SHALL carry its own `possession`. An entry that fails a check SHALL refuse the whole read, naming its number.

#### Scenario: A second first entry
- **WHEN** a second `v4.LocalDomainMade` follows the first
- **THEN** the read is refused whole, naming entry 2

#### Scenario: An owner's further key that fails a check
- **WHEN** a `v4.LocalOwnerKeyRegistered` names a head that is no entry's digest, names a wrong `previous`, is signed by a key that does not stand for the owner, or carries a `possession` that another key made
- **THEN** each read is refused whole, naming the entry and the check

### Requirement: An account's ledger never counts by itself

weir SHALL answer that a copy with no backend has none where its store is an account's, whatever entries it holds, and where its first entry makes no local domain. An account's entry behind a local domain's first entry SHALL refuse the read, naming its number.

#### Scenario: An account's copy with no cloud
- **WHEN** the copy of `acct-1` has no backend, and holds an account's entry alone, with a local domain's first entry in front of it or behind it, or a local domain's first entry alone
- **THEN** each read answers that `ledger_acct-1` has no backend, and gives no team, no key and no head

#### Scenario: A local domain's first entry in front of an account's entries
- **WHEN** `ledger_local` holds a local domain's first entry at entry 1 and an account's entry at entry 2
- **THEN** the read is refused whole, naming entry 2 and that no signature of the owner proves it

### Requirement: Each answer says which ledger it read

The read, and each answer of it, SHALL say whether it is of an account's ledger or of a computer's own. The read of a computer's own SHALL give its owner, a person whose id is the domain's digest, and SHALL say that persons' plain keys are allowed by entry 1. The read of an account's SHALL give no owner, and a local domain's entry under its head SHALL carry nothing.

#### Scenario: A local domain's entry in an account's ledger
- **WHEN** the fake cloud writes a member's first key and then a `v4.LocalDomainMade` of the key A, and the copy takes the head over both
- **THEN** the read says that it is an account's, gives no owner, and A has no holder
