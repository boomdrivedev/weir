# ledger-keys Specification

## Purpose
The keys of each member, machine and host of an account, read from the key events under the ledger copy's last head and checked again as every copy checks them. The read answers the domain's digest, each principal's id, the keys that stand at an entry and a key's holder.

## Requirements

### Requirement: The read gives the domain's digest and each principal's id

weir SHALL give the copy's domain's digest: `sha256:` and the lowercase hex of the leaf of its first entry, as the tree's crate makes the leaf. It SHALL give each principal's id, the digest of the principal's first key event. A principal SHALL be a member by their id, a machine by its name or a host by its id.

#### Scenario: The digests of a copy
- **WHEN** the fake cloud writes a member's first key at entry 1 and a machine's first key at entry 2, and the copy takes the head at size 2
- **THEN** the domain's digest is the digest of entry 1's leaf, the member's id is that digest too, and the machine's id is the digest of entry 2's leaf

### Requirement: Each principal's key events form its chain

weir SHALL hold each key event's `previous` to the digest of its principal's last key event, whichever version wrote it. A principal's first key event SHALL name no previous: a `v1.FirstKeyRegistered`, or a machine's or a host's registration with no `previous`. A first event of a principal that has key events, or a later one of a principal that has none, SHALL refuse the read.

#### Scenario: A wrong previous
- **WHEN** a `v1.MemberKeyRegistered` at entry 3 names as its `previous` a digest other than that of the member's first key at entry 1
- **THEN** the read is refused whole, teams too, naming entry 3, `v1.MemberKeyRegistered` and the digest that it names

#### Scenario: A second first key
- **WHEN** the copy's log holds two `v1.FirstKeyRegistered` of one member
- **THEN** the read is refused whole, naming the second and that its member has key events already

### Requirement: No key is registered twice

weir SHALL refuse the read at a registration of a key that the ledger has held for any principal, standing or revoked, compared by its key and not its comment. A `v3.HostKeyRegistered` of the key that stands for its host from a `v1.HostKeyRegistered` SHALL be that key's signed registration, and the key SHALL keep its first registration's entry.

#### Scenario: A key registered for a second member
- **WHEN** a `v1.MemberKeyRegistered` at entry 4 registers for `m2` a key that the ledger registered for `m1` at entry 2
- **THEN** the read is refused whole, naming entry 4, the key and `m1`

#### Scenario: A host's signed registration of its key
- **WHEN** a `v1.HostKeyRegistered` registers the key K for a host at entry 2, and a `v3.HostKeyRegistered` of that host and K, naming entry 2's digest as its `previous` and signed by K, follows at entry 3
- **THEN** K stands for the host at the head, registered at entry 2

### Requirement: A revocation names a key that stands for its principal

weir SHALL refuse the read at a revocation of a member's, a machine's or a host's key that does not stand for that principal before the revocation's entry, naming the entry and the key.

#### Scenario: A revocation of a key never held
- **WHEN** a `v1.MemberKeyRevoked` revokes a key that the ledger never registered for its member
- **THEN** the read is refused whole, naming the entry and the key

### Requirement: A machine's event names the head that its signer read

In a `v2.MachineKeyRegistered` or a `v2.MachineKeyRevoked`, weir SHALL hold `size` to come before the event's own entry, and `head` to be the digest of entry `size`. It SHALL refuse the read otherwise, naming the entry.

#### Scenario: A machine's keys
- **WHEN** a member registers the key D of the machine `deploy` at entry 3, naming entry 2 and its digest, and revokes D at entry 5, naming entry 4 and its digest, and the copy takes the head at size 5
- **THEN** at entry 4 the standing keys of `deploy` are D, registered at entry 3, and at the head it has none

#### Scenario: A head that is not its entry's digest
- **WHEN** a `v2.MachineKeyRegistered` names `size` 2 and a `head` that is not the digest of entry 2
- **THEN** the read is refused whole, naming the entry, the size and the head

#### Scenario: A size that does not come before its event
- **WHEN** a `v2.MachineKeyRegistered` at entry 3 names `size` 3
- **THEN** the read is refused whole, naming the entry and the size

### Requirement: Each signature verifies under a key that stands for its signer

weir SHALL check each `timber-key` signature of a key event with weir's check of a person's signature, over the message that the event's schema lists: its lines built from its fields and the domain's digest, each line ending in a newline. It SHALL check it under a key that stands for its signer before the event's entry. A signature that fails, or that no standing key of its signer verifies, SHALL refuse the read.

#### Scenario: A signature that fails
- **WHEN** a `v1.MemberKeyRevoked` carries a signature over another message
- **THEN** the read is refused whole, naming the entry, `v1.MemberKeyRevoked` and why the signature fails

#### Scenario: A signature by another member's key
- **WHEN** a `v1.MemberKeyRegistered` of `m2` is signed by a key that stands for `m1` and for no key of `m2`
- **THEN** the read is refused whole, naming the entry and that no key that stands for `m2` signed it

### Requirement: Each key event is signed by its own signer

The signer of a `v1.MemberKeyRegistered`'s `signature` SHALL be its member, and its `possession` SHALL verify under its new key. The signer of a `v1.MemberKeyRevoked`, a `v2.MachineKeyRegistered` or a `v2.MachineKeyRevoked` SHALL be its `by`. A `v1.HostKeyRevoked` by a member SHALL carry that member's signature, and one by a reset of test drives carries none. weir SHALL judge no signer's role.

#### Scenario: A host removed by a member with no signature
- **WHEN** a `v1.HostKeyRevoked` by a member carries no signature
- **THEN** the read is refused whole, naming the entry and that the member's removal is unsigned

#### Scenario: A possession that fails
- **WHEN** a `v1.MemberKeyRegistered`'s `possession` is signed by a key other than its new key
- **THEN** the read is refused whole, naming the entry and its `possession`

### Requirement: weir builds each key event's message as the cloud does

weir SHALL build the message of each key event from the event's fields and its domain's digest, so that each signature in the pinned schema's examples verifies under the key that it carries, with the examples' domain that the schema's shared definitions name.

#### Scenario: The schema's examples
- **WHEN** weir builds the messages of the examples of `v1.MemberKeyRegistered`, `v1.MemberKeyRevoked`, `v1.HostKeyRevoked`, `v2.MachineKeyRegistered` and `v2.MachineKeyRevoked` in the pinned copy, each with its domain as its version's shared definitions name it
- **THEN** each signature and each possession verifies over its message under the key that it carries

### Requirement: A host's signed registration is checked over its call

weir SHALL check a `v3.HostKeyRegistered`'s `signed` with weir's check of a host's statement, under the event's own key and the calls' first word that the tool gives, and SHALL refuse the read where the statement fails.

#### Scenario: A statement signed by another key
- **WHEN** a `v3.HostKeyRegistered`'s statement of an attach is signed by a key other than the event's key
- **THEN** the read is refused whole, naming the entry, `v3.HostKeyRegistered` and its statement

### Requirement: The keys that stand for a principal at an entry

weir SHALL answer a principal's standing keys at an entry E: each key registered for it before E and not revoked before E, with its registration's entry and a passkey's credential. Asked at the head, it SHALL answer the keys that stand after every entry that the read counts.

#### Scenario: Keys at entries
- **WHEN** the fake cloud writes a member's first key A at entry 1, a later key B at entry 3 and A's revocation at entry 6, with events of no key between them, and the copy takes the head at size 7
- **THEN** at entry 2 the member's standing keys are A, at entry 4 they are A and B, and at entry 7 they are B, each with its registration's entry

### Requirement: A key's holder at an entry

weir SHALL answer a key's holder at an entry E: the one principal that the ledger registered the key for before E, with its registration's entry, and its revocation's entry where one comes before E. Where no principal holds the key, it SHALL answer that none does. It SHALL find the holder by the key asked, and never by a key that a signature carries.

#### Scenario: Holders of the keys at entries
- **WHEN** the copy is the one of "Keys at entries"
- **THEN** at entry 4 B's holder is the member, registered at entry 3, with no revocation; at entry 7 A's holder is the member, registered at entry 1 and revoked at entry 6; and a key that the ledger never registered has no holder

### Requirement: A key stands exactly while no revocation of it comes before

For every sequence of registrations and revocations that the read takes, weir SHALL answer that a key stands for its principal at an entry exactly where its registration comes before the entry and no revocation of it does.

#### Scenario: Any sequence of key events
- **WHEN** weir folds any generated sequence of key registrations and revocations that it does not refuse, and is asked at any entry
- **THEN** each key stands for its principal exactly where its registration comes before the entry and no revocation of it does
