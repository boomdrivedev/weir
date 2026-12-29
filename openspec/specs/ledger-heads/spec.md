# ledger-heads Specification

## Purpose
A host's take of its account ledger's signed head: the snapshot ask of the ledger's copy, each head checked by its signature and by the copy's own events against the last head that the host took, the last head kept on the host, and a head that the copy does not produce refused and reported.

## Requirements

### Requirement: Only the ledger's synced copy takes a head

weir SHALL take a ledger head only for an open copy of an account's ledger whose backend is the cloud's object. It SHALL ask the snapshot at the copy's cloud origin on a sync token from the copy's own source, and read the head keys at that origin at each take. Any other store SHALL be refused, naming it, with no request.

#### Scenario: A store that is not the ledger's copy
- **WHEN** a tool asks a head of a store of a drive, or of a ledger copy with no backend
- **THEN** the take is refused, naming the store, and no request reaches the fake cloud

#### Scenario: The calls of a take
- **WHEN** a tool asks the head of `ledger_acct-1`, synced with the fake cloud as an attached host
- **THEN** the fake cloud receives the key's read at `/.well-known/example/tree-head-key` and the snapshot ask of `ledger_acct-1` on the copy's sync token

### Requirement: No head is taken unchecked

weir SHALL take a head only once its signed note verifies under a verifier that weir makes from the head's origin and a key served, and its checkpoint's origin is the copy's, `<domain>/Ledger/<store id>`, and its size is the snapshot's event. A head that fails any of these SHALL not be taken, the last head SHALL stay, and the take SHALL fail, naming why. No call or setting SHALL take a head without these checks.

#### Scenario: A head of another key
- **WHEN** the fake cloud serves one key and answers a head that another key signed
- **THEN** no head is taken, the last head stays, and the take fails, naming the signature and the key that it names

#### Scenario: A head of another store
- **WHEN** the fake cloud answers the ask of `ledger_acct-1` with a head that the served key signed under the origin of `ledger_acct-2`
- **THEN** no head is taken, and the take fails, naming both origins

#### Scenario: A head whose size is not its snapshot's event
- **WHEN** the fake cloud answers a snapshot at event 3 whose checkpoint is a head at size 2
- **THEN** no head is taken, and the take fails, naming both numbers

### Requirement: An earlier key opens no head after a later key's

Where a head is signed by a key served after the first, weir SHALL take it only where no head signed by a later key stands before it: none of the `v1.HeadWritten` among the copy's events up to the head's size, by the checkpoint's signature and whoever `writtenBy` names, and not the last head taken where it is the smaller. Otherwise the head SHALL not be taken, the last head SHALL stay, and the take SHALL fail, naming both keys. A last head taken by an earlier key SHALL stay the last head.

#### Scenario: A cloud that replaced its key
- **WHEN** the copy took the head at size 1 by the one key served, the fake cloud then serves a new key before that one, and answers a head at size 2 by the earlier key and then one at size 3 by the new key
- **THEN** weir takes both heads

#### Scenario: A larger head by the earlier key
- **WHEN** the copy took the head at size 3 by the new key, and the fake cloud answers a head at size 4 by the earlier key
- **THEN** no head is taken, the last head stays, and the take fails, naming the earlier key

#### Scenario: A store's head by the later key
- **WHEN** the ledger's entry 3 is a store's head by the later key, and the fake cloud answers a head by the earlier key at size 2 and then one at size 3
- **THEN** weir takes the head at size 2, and the take of the one at size 3 fails

### Requirement: A head is checked against the copy's synced events

weir SHALL compute the tree's root over the copy's first n synced events, n the new head's size, and over its first m, m the last head's size, in the ledger's order, each event's leaf as the tree's crate makes it. It SHALL leave out each event of the copy that its object has not taken. No take SHALL fail because the last head's signature no longer checks.

#### Scenario: An event of the host's own that waits
- **WHEN** the copy holds the object's events 1 to 3 and an event of its own that waits to go, and the fake cloud answers a head at size 3 over the object's events
- **THEN** weir takes the head at size 3

### Requirement: A take waits for the copy to hold the head's events

Where the copy holds fewer synced events than the larger of n and m, weir SHALL wait for its sync to pull them, for the shorter of the bound that the tool names and what is left of the take's limit. Where that passes first, weir SHALL take no head and refuse none, the last head SHALL stay, and the take SHALL fail, naming the store, the events the copy holds, those it needs and how long it waited.

#### Scenario: A copy that catches up
- **WHEN** the fake cloud holds events 1 to 4, answers a head at size 4, and the copy pulls its events after the ask
- **THEN** weir takes the head at size 4 once the copy holds the four events

#### Scenario: A copy that stays behind
- **WHEN** the fake cloud answers a head at size 4 and holds the copy's pulls past its first 2 events, with a bound of 1 second
- **THEN** after the bound no head is taken and none refused, and the take fails, naming `ledger_acct-1`, 2 events held and 4 needed

#### Scenario: A bound longer than what is left of the limit
- **WHEN** the fake cloud answers a head at size 4 and holds the copy's pulls past its first 2 events, with a bound of 10 minutes, and the take's group has a limit of 2 seconds
- **THEN** the take fails at the group's limit, naming 2 events held, 4 needed and a wait no longer than 2 seconds

### Requirement: A head that extends the last head is taken

weir SHALL take the new head where the copy's root at n is the new head's and its root at m is the last head's, and n is greater than m. With no last head, the host's first take after its attach, weir SHALL take the new head where the copy's root at n is its root. The head taken SHALL be the last head taken from then on.

#### Scenario: The first head
- **WHEN** a copy that has taken no head asks, and the fake cloud answers a head at size 2 over its events
- **THEN** weir takes the head at size 2, and gives no last head before it

#### Scenario: A head that extends the last
- **WHEN** the copy took the head at size 2, the fake cloud then takes events 3 and 4, and answers a head at size 4 over them
- **THEN** weir takes the head at size 4, and names the head at size 2 as the one before it

### Requirement: A head that the copy produces at or below the last head keeps the last head

Where the copy's roots at n and at m are both heads' roots and n is m or less, weir SHALL keep the last head, take none, and report nothing.

#### Scenario: The same head again
- **WHEN** the copy took the head at size 4, and the fake cloud answers the head at size 4 again
- **THEN** the last head stays the head at size 4, and the take reports no refusal

#### Scenario: An older head
- **WHEN** the copy took the head at size 4, and the fake cloud answers a head at size 2 over the same events
- **THEN** the last head stays the head at size 4, and the store's health names no refused head

### Requirement: A head that the copy does not produce is refused and reported

Where the copy's root at n is not the new head's root, or its root at m is not the last head's root, weir SHALL refuse the new head, keep the last head, and report both. The refusal SHALL name the store, each head's size and root, and which root the copy's events do not produce, and the store's health SHALL keep it.

#### Scenario: A head over a changed ledger
- **WHEN** the copy took the head at size 2, and the fake cloud answers a head at size 4 over a ledger whose event 2 it changed
- **THEN** weir refuses the head at size 4, the last head stays the head at size 2, and the refusal names both heads and the new head's root at size 4 as the root that the copy's events do not produce

#### Scenario: A first head that the copy does not produce
- **WHEN** a copy that has taken no head asks, and the fake cloud answers a head at size 2 whose root its events do not give
- **THEN** weir refuses the head, takes none, and the refusal names the head at size 2 and no last head

### Requirement: Each take follows the rule for every log

For every ledger log, every last head and every new head, each made over the log or over a changed log at any size, weir SHALL take, keep or refuse the new head as the requirements of this capability give, and never take a head that the copy's events do not produce.

#### Scenario: Any log and any two heads
- **WHEN** weir's judge of a head is given any generated log, a last head or none, and a new head, each over the log or a changed log at any size up to the log's
- **THEN** it takes the new head exactly where both roots are the copy's and n is greater than m, keeps the last exactly where both are the copy's and n is m or less, and refuses it otherwise

### Requirement: The last head taken is kept on the host

weir SHALL keep the last head taken, its signed note as the cloud signed it, in the copy's folder, written whole by a file beside it renamed into place. It SHALL read it at each take, through the store's shut and a new opening. A kept head that does not read SHALL fail the take, naming its file, and SHALL never be read as no head.

#### Scenario: A head kept through a new opening
- **WHEN** the copy takes the head at size 4, is shut, is opened again, and the fake cloud answers a head at size 2 over the same events
- **THEN** the last head stays the head at size 4, and nothing is reported

#### Scenario: A kept head that does not read
- **WHEN** the copy's kept head holds a note that is no checkpoint
- **THEN** the take fails, naming the file, takes no head and refuses none

### Requirement: A take with no snapshot or a failed call takes nothing

Where the cloud keeps no snapshot of the ledger, weir SHALL take no head and keep the last head. Where the snapshot ask or the keys' read fails, weir SHALL take no head, refuse none and keep the last head, and the take SHALL fail with the call's error.

#### Scenario: No snapshot
- **WHEN** the fake cloud answers the ledger's ask with no snapshot
- **THEN** weir takes no head, and the last head stays

#### Scenario: No key at the address
- **WHEN** the fake cloud answers the key's address 404
- **THEN** weir takes no head, refuses none, and the take fails, naming the key's read and 404

### Requirement: A tool reads the last head that its copy took

weir SHALL give a tool the last head that an open ledger copy took, read from the copy's folder as a take reads it: its size, its root and its note as the cloud signed it, or none where the copy has taken no head. A kept head that does not read SHALL fail the read, naming its file, and SHALL never be read as no head. A store that is not a ledger copy whose backend is the cloud's object SHALL be refused, naming it.

#### Scenario: The head that a copy took
- **WHEN** the copy takes the head at size 4 from the fake cloud, and a tool reads its last head
- **THEN** the last head is the head at size 4, with its root and its note as the fake cloud signed it

#### Scenario: A copy that has taken no head
- **WHEN** a copy synced with the fake cloud has taken no head, and a tool reads its last head
- **THEN** the answer is that the copy has taken no head

#### Scenario: A kept head that does not read
- **WHEN** the copy's kept head holds a note that is no checkpoint, and a tool reads its last head
- **THEN** the read fails, naming the file

#### Scenario: A store that is not a ledger copy
- **WHEN** a tool reads the last head of a store of a drive
- **THEN** the read is refused, naming the store

### Requirement: A tool reads the copy's events under the last head that it took

With the last head taken, weir SHALL give each of the copy's synced events up to the head's size, in the log's order, each with its number, its parent's number, its name, its arguments, and the client and session that wrote it. It SHALL leave out each event kept on the client alone and each of the host's own that waits. Where those events do not give the head's root at its size, weir SHALL refuse, naming the head.

#### Scenario: The events under the head
- **WHEN** the fake cloud writes 250 events, and the copy pulls them and takes the head at size 250
- **THEN** the read gives the head at size 250 and all 250 events in the log's order, each with the number, parent, name, arguments, client and session that the fake cloud gave it

#### Scenario: An event of the host's own under no head
- **WHEN** the copy took the head at size 3 over the object's events 1 to 3, and holds an event of its own that waits to go
- **THEN** the read gives the object's three events and not the host's own

#### Scenario: A kept head that the copy's events do not give
- **WHEN** the copy's kept head is a note of the copy's origin at size 2 whose root the copy's first 2 events do not give
- **THEN** the read is refused, naming the head at size 2 and the root that the events do not give

### Requirement: A take of a head runs as one group

weir SHALL run a take's read of the head keys, its ask of a sync token, its snapshot ask and its wait for the copy as one group, to one limit of `weir-bounded`'s `TRY_FOR` and to the store's shut. Where the limit passes during the calls, the take SHALL fail, naming the store and the limit. Where the store shuts first, it SHALL fail, saying that the store is shut. Either way it SHALL take no head, refuse none and keep the last head.

#### Scenario: A snapshot ask that is never answered
- **WHEN** the fake cloud answers the head key, takes the snapshot ask and never answers it, and the take's group has a limit of 1 second, each call's own being 30
- **THEN** the take fails at the group's limit, naming `ledger_acct-1` and `1s`, no head is taken and none refused, and the last head stays

#### Scenario: A store shut during a take
- **WHEN** the fake cloud takes the snapshot ask and never answers it, and the store shuts
- **THEN** the take fails, saying that the store is shut, and the last head stays
