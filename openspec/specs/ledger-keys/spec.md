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

weir SHALL hold each key event's `previous` to the digest of its principal's last key event. A principal's first key event SHALL name no previous: a `v1.FirstKeyRegistered`, or a machine's or a host's registration with no `previous`. A first event of a principal that has key events, or a later one of a principal that has none, SHALL refuse the read.

#### Scenario: A wrong previous
- **WHEN** a `v1.MemberKeyRegistered` at entry 3 names as its `previous` a digest other than that of the member's first key at entry 1
- **THEN** the read is refused whole, teams too, naming entry 3, `v1.MemberKeyRegistered` and the digest that it names

#### Scenario: A second first key
- **WHEN** the copy's log holds two `v1.FirstKeyRegistered` of one member, the second vouched for by a sign-in or signed by its own key
- **THEN** the read is refused whole, naming the second and that its member has key events already

### Requirement: No key is registered twice

weir SHALL refuse the read at a registration of a key that the ledger has held for any principal, standing or revoked, compared by its key and not its comment.

#### Scenario: A key registered for a second member
- **WHEN** a `v1.MemberKeyRegistered` at entry 4 registers for `m2` a key that the ledger registered for `m1` at entry 2
- **THEN** the read is refused whole, naming entry 4, the key and `m1`

#### Scenario: A host's key registered again
- **WHEN** a `v1.HostKeyRegistered` registers the key K for a host at entry 2, and a second one of that host and K, naming entry 2's digest as its `previous` and signed by K, follows at entry 3
- **THEN** the read is refused whole, naming entry 3, K and the host

### Requirement: A revocation names a key that stands for its principal

weir SHALL refuse the read at a revocation of a member's, a machine's or a host's key that does not stand for that principal before the revocation's entry, naming the entry and the key.

#### Scenario: A revocation of a key never held
- **WHEN** a `v1.MemberKeyRevoked` revokes a key that the ledger never registered for its member
- **THEN** the read is refused whole, naming the entry and the key

### Requirement: A machine's event names the head that its signer read

In a `v1.MachineKeyRegistered` or a `v1.MachineKeyRevoked`, weir SHALL hold `size` to come before the event's own entry, and `head` to be the digest of entry `size`. It SHALL refuse the read otherwise, naming the entry.

#### Scenario: A machine's keys
- **WHEN** a member registers the key D of the machine `deploy` at entry 3, naming entry 2 and its digest, and revokes D at entry 5, naming entry 4 and its digest, and the copy takes the head at size 5
- **THEN** at entry 4 the standing keys of `deploy` are D, registered at entry 3, and at the head it has none

#### Scenario: A head that is not its entry's digest
- **WHEN** a `v1.MachineKeyRegistered` names `size` 2 and a `head` that is not the digest of entry 2
- **THEN** the read is refused whole, naming the entry, the size and the head

#### Scenario: A size that does not come before its event
- **WHEN** a `v1.MachineKeyRegistered` at entry 3 names `size` 3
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

The signer of a `v1.MemberKeyRegistered`'s `signature` SHALL be its member, and its `possession` SHALL verify under its new key. The signer of a `v1.MemberKeyRevoked`, a `v1.MachineKeyRegistered` or a `v1.MachineKeyRevoked` SHALL be its `by`. The signer of a `v1.HostKeyRevoked` SHALL be the member that its `removedBy` names. weir SHALL judge no signer's role.

#### Scenario: A host removed by a member
- **WHEN** a `v1.HostKeyRevoked` of a host's key at entry 3 carries in `removedBy` the member `m1` and the signature of a key that stands for `m1`
- **THEN** the key's holder at the head is the host, with its revocation at entry 3

#### Scenario: A host's removal that another key signed
- **WHEN** a `v1.HostKeyRevoked`'s `removedBy` names `m1` and carries the signature of a key that stands for nobody
- **THEN** the read is refused whole, naming the entry, `v1.HostKeyRevoked` and its signature

#### Scenario: A possession that fails
- **WHEN** a `v1.MemberKeyRegistered`'s `possession` is signed by a key other than its new key
- **THEN** the read is refused whole, naming the entry and its `possession`

#### Scenario: A plain key's possession that fails
- **WHEN** plain keys are allowed, and a `v1.MemberKeyRegistered` of a plain key carries a `possession` that the member's security key signed
- **THEN** the read is refused whole, naming the entry and its `possession`

### Requirement: weir builds each key event's message as the cloud does

weir SHALL build the message of each key event from the event's fields and its domain's digest, so that each signature in the schema's examples verifies under the key that it carries, with the examples' domain that the schema's shared definitions name.

#### Scenario: The schema's examples
- **WHEN** weir builds the messages of the examples of `v1.FirstKeyRegistered`, `v1.MemberKeyRegistered`, `v1.MemberKeyRevoked`, `v1.HostKeyRevoked`, `v1.MachineKeyRegistered` and `v1.MachineKeyRevoked` that carry a signature, each with its domain as the shared definitions name it
- **THEN** each signature and each possession verifies over its message under the key that it carries, and each first key's own signature under the key that the event names

### Requirement: A host's registration of its key is checked over its call

weir SHALL check a `v1.HostKeyRegistered`'s `signed` with weir's check of a host's statement, under the event's own key and the calls' first word that the tool gives, and SHALL refuse the read where the statement fails.

#### Scenario: A host's registration of its key
- **WHEN** a `v1.HostKeyRegistered` of a host's first key K at entry 2 carries the statement of an attach that K signed
- **THEN** K stands for the host at the head, registered at entry 2

#### Scenario: A statement signed by another key
- **WHEN** a `v1.HostKeyRegistered`'s statement of an attach is signed by a key other than the event's key
- **THEN** the read is refused whole, naming the entry, `v1.HostKeyRegistered` and its statement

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

### Requirement: A first key says what vouches for it

weir SHALL judge a `v1.FirstKeyRegistered` by the kind of its `vouchedBy`, and an event that fails its kind's check SHALL refuse the read, naming the entry. Under `sign_in`, the entry's `at` SHALL come at most ten minutes after `signedIn`, by the entry's own two times and no clock.

#### Scenario: A first key ten minutes after its sign-in
- **WHEN** a first key that a sign-in vouches for is written ten minutes after that sign-in
- **THEN** the key stands for its member at the head

#### Scenario: A first key more than ten minutes after its sign-in
- **WHEN** a first key that a sign-in vouches for is written ten minutes and one second after that sign-in
- **THEN** the read is refused whole, naming the entry, `v1.FirstKeyRegistered` and both times

### Requirement: A first key's own signature proves its own ledger

Where a first key's `vouchedBy` is `passkey`, weir SHALL check its `signature` under the event's own key, over the lines `timber-key/1`, `first-key`, the domain's digest and the member, whatever the age of the sign-in. weir SHALL not judge whether the key stands for the member in another ledger.

#### Scenario: A first key signed at a visit
- **WHEN** `m1`'s first key opens the ledger at entry 1, a first key K of `m2`, signed by K over this ledger's domain and `m2` an hour after `m2`'s sign-in, follows at entry 2, and a later key of `m2` that K signs follows at entry 3
- **THEN** at the head `m2`'s standing keys are K, registered at entry 2 with its credential, and the later key, and `m2`'s id is entry 2's digest

#### Scenario: A first key signed for another ledger
- **WHEN** a first key's own signature is over another ledger's domain's digest
- **THEN** the read is refused whole, naming the entry, `v1.FirstKeyRegistered` and why the signature fails

#### Scenario: A first key that another key signed
- **WHEN** a `v1.FirstKeyRegistered` of `m2`'s passkey K is signed over its message by a key that stands for `m1`
- **THEN** the read is refused whole, naming the entry and its signature

### Requirement: An account's ledger holds one setting of persons' plain keys

weir SHALL answer an account's setting of persons' plain SSH keys at an entry E: that of the last `v1.PlainKeyPolicyChanged` before E, forbidden or allowed, with its entry, and forbidden with no entry where none comes before E. Asked at the head, it SHALL answer by the last one that the read counts. It SHALL never read the setting by a time.

#### Scenario: A ledger with no setting
- **WHEN** the copy took a head over key events alone, and the setting is asked at the head
- **THEN** it is forbidden, with no entry

#### Scenario: The setting at entries
- **WHEN** a member allows plain keys at entry 3 and forbids them at entry 6, and the copy takes the head at size 7
- **THEN** at entry 3 the setting is forbidden with no entry, at entry 4 it is allowed by entry 3, at entry 6 it is allowed by entry 3, and at the head it is forbidden by entry 6

### Requirement: Each setting of plain keys follows the one before it

weir SHALL hold the `previous` of a `v1.PlainKeyPolicyChanged` to the digest of the ledger's last such entry, and SHALL hold the first to name none. It SHALL check its `signature` over the lines `timber-key/1`, `plain-keys`, the domain's digest, the setting, `previous` or an empty line, and `by`, under a key that stands for `by` before the entry. A setting that fails either SHALL refuse the read.

#### Scenario: A setting that names a wrong previous
- **WHEN** a second `v1.PlainKeyPolicyChanged` names no `previous`, or names a digest other than the first's
- **THEN** the read is refused whole, naming its entry, the digest that it names, if any, and the last setting's digest

#### Scenario: A setting signed over another setting
- **WHEN** a `v1.PlainKeyPolicyChanged` of `allowed` carries its signer's signature over the message of `forbidden`
- **THEN** the read is refused whole, naming the entry, `v1.PlainKeyPolicyChanged` and why the signature fails

#### Scenario: The setting's message
- **WHEN** weir builds the message of a setting `allowed` by `m1` in the domain D, once with no `previous` and once with the digest P
- **THEN** the first is the lines `timber-key/1`, `plain-keys`, D, `allowed`, an empty line and `m1`, and the second holds P in place of the empty line, each line ending in a newline

### Requirement: A member's plain key is registered only while the setting allows it

weir SHALL refuse the read at a registration of a member's plain SSH key where the setting before its entry forbids plain keys, naming the entry, the key, the member and the setting's entry where there is one. A revocation of a member's plain key SHALL be taken whatever the setting. A machine's or a host's plain key SHALL be taken whatever the setting.

#### Scenario: A plain key registered while allowed
- **WHEN** a member allows plain keys at entry 2, registers the plain key P at entry 3 by a `v1.MemberKeyRegistered` that their security key signs and P holds, forbids plain keys at entry 4, and revokes P at entry 5 by a `v1.MemberKeyRevoked`
- **THEN** at entry 4 P stands for the member, registered at entry 3, and at the head it does not

#### Scenario: A plain key registered with no setting
- **WHEN** a `v1.MemberKeyRegistered` registers a member's plain key in a ledger that holds no setting
- **THEN** the read is refused whole, naming the entry, the key, the member and that no entry allows plain keys

#### Scenario: A plain key registered after an entry that forbids it
- **WHEN** a member allows plain keys at entry 2 and forbids them at entry 3, and a `v1.MemberKeyRegistered` registers a member's plain key at entry 4
- **THEN** the read is refused whole, naming entry 4, the key and entry 3

#### Scenario: A machine's plain key where plain keys are forbidden
- **WHEN** a ledger with no setting registers a machine's and a host's plain keys
- **THEN** each stands for its principal, and the setting forbids neither

### Requirement: A touch signs each key event and each setting

weir SHALL take a member's signature of a key event or of a `v1.PlainKeyPolicyChanged` only from a security key or a passkey, whatever the setting, and SHALL refuse the read where a plain key that stands for the signer made it, naming the entry and that no touch signed it. The `possession` of a new plain key SHALL be that key's own signature.

#### Scenario: A plain key signs a later key
- **WHEN** plain keys are allowed, the plain key P stands for a member, and a registration of a later key of that member carries P's signature
- **THEN** the read is refused whole, naming the entry and that no touch signed it

#### Scenario: A plain key signs the setting
- **WHEN** plain keys are allowed, the plain key P stands for a member, and a `v1.PlainKeyPolicyChanged` by that member carries P's signature
- **THEN** the read is refused whole, naming the entry and that no touch signed it

### Requirement: An answer of a key says whether the setting forbids it

Each standing key and each holder that weir answers at an entry or at the head SHALL say whether the account's setting there forbids the key: true of a member's plain key where the setting is forbidden, and false of every other key. A key that the setting forbids SHALL still be answered as standing for its member until it is revoked.

#### Scenario: A plain key under each setting
- **WHEN** a member with the security key A allows plain keys at entry 2, registers the plain key P at entry 3 and forbids plain keys at entry 4, and the copy takes the head at size 4
- **THEN** at entry 4 A and P stand and neither is forbidden, and at the head A and P stand and P alone is forbidden, as P's holder says too

#### Scenario: Any sequence of keys and settings
- **WHEN** weir folds any generated sequence of key registrations, revocations and settings, and is asked at any entry
- **THEN** it refuses a registration of a member's plain key exactly where the last setting before it is not `allowed` or the ledger held the key, and a standing key is forbidden exactly where it is a member's plain key and the last setting before the entry asked is not `allowed`
