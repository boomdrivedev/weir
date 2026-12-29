# ledger-local Specification

## Purpose
The read of a computer's own ledger, a local trust domain's, which has no cloud. Its owner's signatures prove its entries in place of a cloud's signed head. The one read that gives an account's keys gives this ledger's owner, their keys and each machine's keys in the same forms, and says which of the two it read. The ledger comes in as an opened store, or as the entries that the store's holder hands over, and is judged alike.

## Requirements

### Requirement: A computer's own ledger is read with no cloud

weir SHALL read a ledger copy that has no backend where its store is `ledger_local` and its first entry makes a local domain, a `v1.LocalDomainMade`. It SHALL read it from its first entry to its last, and SHALL ask for no head of a cloud. The head that its answers name SHALL be the size and the root of the entries that it holds. An event whose name weir's definition lacks SHALL stop the read just before it, as in an account's ledger.

#### Scenario: A computer's own ledger
- **WHEN** the plain key A makes a local domain at entry 1, registers the owner's plain key B at entry 2, B registers the key D of the machine `deploy` at entry 3, and B revokes A at entry 4
- **THEN** the read gives the owner, by entry 1's digest, and names the head at size 4
- **AND** at entry 4 the owner's standing keys are A and B, at the head they are B, and D stands for `deploy`

### Requirement: A computer's own ledger is read from its entries too

weir SHALL read a computer's own ledger from the list of its entries, each with its number, parent, name, arguments, client and session, from the first and whole. It SHALL judge them by the same code as an opened store's, and work out their size and root itself. It SHALL reach no network, no file and no process, and SHALL leave the form of the answer that carried the entries to its caller. No entry, or a first entry that makes no local domain, SHALL refuse the read, saying which.

#### Scenario: One ledger by both ways
- **WHEN** weir reads a computer's own ledger from its opened store, and again from its entries
- **THEN** the two reads give the same answers, or the same refusal, for each ledger that this spec names

#### Scenario: Entries that are no computer's own ledger
- **WHEN** a caller gives no entry, or entries of which the first is a `v1.TeamMade`
- **THEN** the read is refused, saying that no entry was given, or naming `v1.TeamMade`

### Requirement: The entries go on from the caller's last read

A caller of the read, from an opened store or from entries, SHALL say which of three it knows: nothing, the digest of the first entry that a policy pins, or that digest with the size and the root that it last took. No value SHALL stand for one that the caller left out. weir SHALL refuse the read where the first entry has another digest, naming both, and where the first entries, to that size, do not give that root, saying whether the end was cut or an entry was changed.

#### Scenario: A ledger that grew
- **WHEN** a caller took a ledger at size 2, and gives its size, its root and its first entry's digest with the three entries that the ledger holds now
- **THEN** the read is given, at size 3

#### Scenario: A cut end
- **WHEN** a caller took a ledger at size 3, and is given its first two entries, or none
- **THEN** the read is refused, naming size 3 and that the end was cut, or that no entry was given

#### Scenario: A cut end that the caller cannot know of
- **WHEN** a caller that knows nothing, or the first entry's digest alone, is given the first two entries of a ledger of three
- **THEN** the read is given at size 2, since nothing that the caller gave shows the cut

#### Scenario: An opened store whose last entries are gone
- **WHEN** a caller took a ledger at size 3, whose entry 3 revokes the owner's key A, and opens its store with entries 1 and 2 alone, or with none
- **THEN** the read is refused, naming size 3 and that the end was cut, or that no entry was given
- **AND** the read of an account's copy, given that store, answers that `ledger_local` has no backend

#### Scenario: An entry changed since the last read
- **WHEN** the time of entry 2, which no signature covers, is changed after the caller took the ledger at size 2
- **THEN** the read is refused, saying that an entry up to 2 was changed

#### Scenario: Another first entry than the pinned
- **WHEN** a caller pinned a digest, and the first entry has another, or no entry is given
- **THEN** the read is refused, naming the digest pinned and the one found

### Requirement: The owner's signature proves each entry

weir SHALL hold the first entry to a signature by the key that it names, and each later entry to a signature by a key that stands for the owner before it in the log's order, and never by a time. A plain key of the owner's SHALL prove an entry as a security key does. An entry that is not so proved, or is neither an owner's key event nor a machine's, SHALL refuse the whole read, naming the entry's number. A store's head alone is proved by a machine's key instead, and refuses no read.

#### Scenario: An entry signed by a key that was revoked before it
- **WHEN** the owner's key A is revoked at entry 3, and A signs a machine's key at entry 4
- **THEN** the read is refused whole, naming entry 4 and its signature

#### Scenario: An owner who revokes their last key
- **WHEN** the owner's one key A signs its own revocation at entry 2
- **THEN** the read gives no standing key of the owner at the head, and a further key that A signs at entry 3 refuses the read, naming entry 3

#### Scenario: A first entry that another key signed
- **WHEN** a `v1.LocalDomainMade` of the key A is signed by the key B
- **THEN** the read is refused whole, naming entry 1 and its signature

#### Scenario: A machine's key that a member signs for
- **WHEN** a `v1.MachineKeyRegistered` in a computer's own ledger names a member in `by`
- **THEN** the read is refused whole, naming the entry

#### Scenario: The schema's examples of a local domain
- **WHEN** weir builds the messages of the examples of a local domain's three events, each in the local domain that the shared definitions name for its owner
- **THEN** each signature and each possession verifies over its message under the key that it carries

### Requirement: A machine's key proves each store's head

weir SHALL count a store's head in a computer's own ledger only where its checkpoint is a signed note of its store's origin, of the entry's size and root, that verifies under an `ssh-ed25519` key of a machine. The ledger SHALL have held that key for the head's host at the head's entry: registered before it and not revoked before it.

#### Scenario: An act before and an act after the revocation of its key
- **WHEN** a head at size 3 is at entry 4, the owner's key A is revoked at entry 5, and a head at size 5 is at entry 6, each by the machine's key
- **THEN** A's act numbered 3 counts for good at entry 4, and A's acts numbered 5 and 6 are revoked at entry 5

### Requirement: A head's origin and host have one form

The origin of a store's head in a computer's own ledger SHALL be `<domain>/<store>/<drive>`, and `<domain>/<store>/local/<host>` for the drive `local`, the domain being the caller's word for heads. A key's host SHALL be `hst-` and the first 32 lowercase hex digits of the SHA-256 of the key's 32 bytes.

#### Scenario: A ledger after three writes of the tool that writes heads
- **WHEN** a computer's own ledger holds a machine's key at entry 2, and then the heads of `timber` in `local` at sizes 3 and 4 and in `d1` at size 2, with the bytes that the tool's own tests make
- **THEN** the three heads count, and the act numbered 4 of `timber` in `local` is held by the head at entry 4

### Requirement: A head that is not proved holds no act

A store's head in a computer's own ledger that is not so proved SHALL hold no act and refuse no read, since it gives no one a right. The read SHALL give it apart from the heads that count, by its entry's number and with why.

#### Scenario: A head by a key registered after it
- **WHEN** a head is at entry 3, and the key that signed it is registered for the machine at entry 4
- **THEN** the read gives the head at entry 3 as one that counts for nothing, and it holds no act

#### Scenario: A head by a key revoked before it
- **WHEN** the machine's key is revoked at entry 4, and a head that it signed is at entry 5
- **THEN** the head at entry 5 counts for nothing, naming entry 4, and a head that the key signed at entry 3 still counts

#### Scenario: A head by another host's key
- **WHEN** a head names one host, and the key of another host's machine signed it
- **THEN** the head counts for nothing, naming the host whose key signed it

#### Scenario: A head whose checkpoint does not prove it
- **WHEN** a head's checkpoint is no signed note, is of another origin, size or root, or is signed by a key that the ledger never held
- **THEN** each counts for nothing, with why, and a later head that is proved holds the act

### Requirement: A computer's own ledger takes no head by the cloud

weir's opening of the store `ledger_local` SHALL refuse the commit of a `v1.HeadWritten` whose `writtenBy` is the cloud, and weir SHALL give the check that does so to a tool that opens the store with a schema of its own. Such a head that a computer's own ledger holds all the same SHALL count for nothing, and SHALL refuse no read.

#### Scenario: A head by the cloud in a computer's own ledger
- **WHEN** a tool commits to `ledger_local` a head whose `writtenBy` is the cloud, and a caller gives weir entries that hold such a head
- **THEN** the commit is refused, naming `/writtenBy/is`, and the read counts the head for nothing, saying that it names the cloud as its writer, and answers that no head holds its act

### Requirement: Each entry stands in its place

Each entry SHALL come straight after the one before it, the first numbered 1. A gap, a number twice, an entry out of order and a wrong parent SHALL each refuse the whole read in words of its own that name the entry, before any signature is checked.

#### Scenario: Entries out of their places
- **WHEN** the entries given are 1 and 3, or 1, 2, 2 and 3, or 1, 3 and 2, or entry 3 names the parent 1
- **THEN** the read is refused, naming entry 3 and that entry 2 is missing, entry 2 and that its number comes twice, entry 3 and that entry 2 belongs in its place, or entry 3 and the parent 1

### Requirement: Each entry names the ones before it

Each owner's key event but the first SHALL name the digest of the owner's last one, and each later entry the number and digest of an entry before it. A further key of the owner's SHALL carry its own `possession`. An entry that fails a check SHALL refuse the whole read, naming its number.

#### Scenario: A second first entry
- **WHEN** a second `v1.LocalDomainMade` follows the first
- **THEN** the read is refused whole, naming entry 2

#### Scenario: An owner's further key that fails a check
- **WHEN** a `v1.LocalOwnerKeyRegistered` names a head that is no entry's digest, names a wrong `previous`, is signed by a key that does not stand for the owner, or carries a `possession` that another key made
- **THEN** each read is refused whole, naming the entry and the check

### Requirement: An account's ledger never counts by itself

weir SHALL answer that an account's copy with no backend has none, whatever entries it holds. The read of a computer's own ledger SHALL refuse the copy of an account and a copy that has a backend, naming the store, and a store whose first entry makes no local domain, naming that entry or that there is none. An account's entry behind a local domain's first entry SHALL refuse the read, naming its number.

#### Scenario: An account's copy with no cloud
- **WHEN** the copy of `acct-1` has no backend, and holds an account's entry alone, with a local domain's first entry in front of it or behind it, or a local domain's first entry alone
- **THEN** each read answers that `ledger_acct-1` has no backend, and gives no team, no key and no head
- **AND** the read of a computer's own ledger refuses it, naming `ledger_acct-1`

#### Scenario: A local domain's first entry in front of an account's entries
- **WHEN** `ledger_local` holds a local domain's first entry at entry 1 and an account's entry at entry 2
- **THEN** the read is refused whole, naming entry 2 and that no signature of the owner proves it

### Requirement: Each answer says which ledger it read

The read, and each answer of it, SHALL say whether it is of an account's ledger or of a computer's own. The read of a computer's own SHALL give its owner, a person whose id is the domain's digest, and SHALL say that persons' plain keys are allowed by entry 1. The read of an account's SHALL give no owner, and a local domain's entry under its head SHALL carry nothing.

#### Scenario: A local domain's entry in an account's ledger
- **WHEN** the fake cloud writes a member's first key and then a `v1.LocalDomainMade` of the key A, and the copy takes the head over both
- **THEN** the read says that it is an account's, gives no owner, and A has no holder
