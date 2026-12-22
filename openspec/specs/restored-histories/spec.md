# restored-histories Specification

## Purpose
A store's history judged against the head that the host's copy of the ledger holds for it, before the store syncs or takes a commit: a history restored from a backup syncs only once the ledger's head extends its head, and a store kept on its host records the events it lost in one entry.

## Requirements

### Requirement: An open store gives its head

An open store SHALL give its head: the number of events of its history and the root of the tree over them, each leaf as the tree's crate makes it. A synced store's history SHALL be its events that its object took, in the log's order. A store with no backend's history SHALL be every event of its log. Neither SHALL hold an event that LiveStore keeps on the client alone. A store that is shut SHALL refuse, naming it.

#### Scenario: The head of a store with no backend
- **WHEN** a tool commits three notes to `notes_local` and asks the store's head
- **THEN** the head's size is 3, and its root is the root that the tree's crate gives over the store's three events

#### Scenario: The head of a synced store
- **WHEN** `notes_<drive>`, synced with the fake cloud, holds two events that its object took and one of the host's own that waits to go, and the tool asks its head
- **THEN** the head's size is 2, and its root is the root that the tree's crate gives over the two events that the object took

#### Scenario: The head of a store that is shut
- **WHEN** a tool shuts `notes_local` and then asks its head
- **THEN** the ask is refused, naming `notes_local`

### Requirement: A tool gives the ledger's head for its store at the opening

A tool SHALL give at each opening the newest head that the host's copy of its ledger holds for the store, its size and root, or none where it holds none: for a store with no backend, the newest head that its host wrote; for a store whose backend is the cloud's object, the newest head that the object wrote. Where none is given, weir SHALL open the store as it opens any store, and judge nothing.

#### Scenario: No ledger head
- **WHEN** a tool opens `notes_local`, which holds two notes, with no ledger head
- **THEN** the store opens with its two notes, records no entry, and answers no loss

### Requirement: A store that holds the ledger's head opens only where its events give it

Where a store's history holds n events or more, n the ledger head's size, weir SHALL open the store only where the root of its first n events is the ledger head's root, and SHALL then record nothing. Otherwise weir SHALL refuse the opening before the store syncs or takes a commit, naming the store, the ledger's head and the root that its events give at n, and the store's lock SHALL go.

#### Scenario: A history restored at its ledger head
- **WHEN** the folder of `notes_local` is restored from a backup taken when the store held three notes, and a tool opens it with the store's head at size 3 as the ledger's head
- **THEN** the store opens with its three notes, records no entry, and answers no loss

#### Scenario: A copy past the ledger's head
- **WHEN** `notes_<drive>` holds five events that its object took, and a tool opens it with the store's head at size 3 as the ledger's head
- **THEN** the store opens, records no entry, and syncs with the fake cloud as any store does

#### Scenario: A history that the ledger's head does not cover
- **WHEN** `notes_local` holds three notes, and a tool opens it with a ledger head at size 2 whose root its first two events do not give
- **THEN** the opening is refused, naming `notes_local`, the ledger's head at size 2 and the root that the store's events give at size 2; the store's log still holds three events, and a later opening with no ledger head takes the store's lock

### Requirement: A store with no backend that is behind the ledger's head records its loss

Where a store with no backend holds fewer events than the ledger head's size, weir SHALL take the events after its restored head, the store's head at the opening, as lost, since only its host held them. Before it returns, the opening SHALL commit one entry, the event that the tool names for a loss, which names the restored head and the ledger's head, and the opening SHALL answer the loss it recorded.

#### Scenario: A loss recorded
- **WHEN** `notes_local` held five notes, the ledger's head is the store's head at size 5, and the store's folder is restored from a backup taken when it held three
- **THEN** the opening commits one loss entry after the three notes, naming the restored head at size 3 and the ledger's head at size 5, and answers that loss; the store's head is then at size 4

### Requirement: A loss is recorded once

Where a store's log holds a loss entry that names the ledger's head that its tool gives, weir SHALL open the store as it stands, whatever the store's size, and SHALL record no entry and answer no loss.

#### Scenario: A loss opened again
- **WHEN** a tool opens `notes_local` after its loss was recorded as in "A loss recorded", shuts it, and opens it again with the same ledger head at size 5
- **THEN** the store opens, its log holds one loss entry, and the opening answers no loss

#### Scenario: A loss one event short
- **WHEN** `notes_local` held four notes, the ledger's head is the store's head at size 4, the store's folder is restored from a backup taken when it held three, and a tool opens it twice with that ledger head
- **THEN** the first opening records one loss entry, so the store holds four events; the second opens the store, records no entry and is not refused

### Requirement: A loss with no entry to record it is refused

Where a store with no backend is behind the ledger's head, holds no loss entry that names it, and its tool names no event for a loss, weir SHALL refuse the opening, naming the store, the restored head and the ledger's head. It SHALL commit nothing, and the store's lock SHALL go.

#### Scenario: A loss that the tool cannot record
- **WHEN** a tool that names no event for a loss opens `notes_local`, restored at size 3, with a ledger head at size 5
- **THEN** the opening is refused, naming `notes_local`, the restored head at size 3 and the ledger's head at size 5, and the store's log still holds three events

### Requirement: A loss entry holds weir's fields

A loss entry's arguments SHALL be `restored` and `ledger`, each with `size`, the head's number of events, and `root`, the 32 bytes of the head's root in base64 with its padding, as a checkpoint writes a root, and no other field. The entry SHALL pass the store's check as every commit does, and an entry that the check refuses SHALL refuse the opening, naming the event and the check's words, with nothing committed.

#### Scenario: The entry's arguments
- **WHEN** a loss is recorded as in "A loss recorded"
- **THEN** the entry is the event that the tool names, and its arguments are `restored` with `size` 3 and the root at size 3, and `ledger` with `size` 5 and the root at size 5, each root in base64 with its padding

#### Scenario: An entry that the store's check refuses
- **WHEN** a tool names for a loss an event whose check refuses the field `restored`, and opens `notes_local`, restored at size 3, with a ledger head at size 5
- **THEN** the opening is refused, naming the event and the check's words, and the store's log still holds three events

### Requirement: A synced store behind the ledger's head holds its sync until its proof

Where a store whose backend is the cloud's object holds one synced event or more, and fewer than the ledger head's size, weir SHALL open it at once, from its own events, and its sync SHALL open no connection, pull nothing into the store and push nothing until the store's proof holds. The store SHALL take commits while its proof waits, and they SHALL wait to go. A copy with no synced event has nothing to prove.

#### Scenario: A copy that holds none of its object's events
- **WHEN** a tool opens a new copy of `notes_<drive>` with the object's head at size 5 as the ledger's head
- **THEN** the store opens, its sync pulls the object's five events as any sync does, and weir pulls nothing for a proof

#### Scenario: A restored copy that waits for its proof
- **WHEN** `notes_<drive>`, restored from a backup taken when it held three of its object's events, is opened with the object's head at size 5 as the ledger's head, the fake cloud holds its answer to the proof's pull, and the tool commits a note
- **THEN** the opening returns, the commit returns once the leader holds the note on disk, the store holds three of its object's events, and the fake cloud receives no push

### Requirement: A synced store's proof pulls its object's events and takes none

weir SHALL prove a synced store behind the ledger's head by pulling the object's events after the restored head, on the store's own sync token and through its own backend, until it holds the ledger head's size or the object has no more. It SHALL take none of them into the store. The proof SHALL hold where the restored events, then the object's, give the ledger head's root at its size, and the sync SHALL then go on.

#### Scenario: A synced copy restored
- **WHEN** a copy of `notes_<drive>` takes the object's events 1 to 3, is backed up, takes events 4 and 5, is restored from the backup and opened with the object's head at size 5 as the ledger's head, and the tool commits a note while its proof waits
- **THEN** the proof holds, the copy then holds the object's five events, its note reaches the object after them as event 6, and the fake cloud receives no push before the proof's pull ends

### Requirement: A synced store whose proof fails is refused

Where the restored events, then the object's, do not give the ledger head's root at its size, or the object holds fewer events than that size, weir SHALL refuse the restore. The store's sync SHALL stay held while it is open, each later commit SHALL be refused, naming the refusal, and the refusal SHALL name the store, the restored head, the ledger's head, and the root that the events give or the object's head.

#### Scenario: A restored copy that the object's events do not extend
- **WHEN** a copy of `notes_<drive>` restored at size 3 is opened with the object's head at size 5 as the ledger's head, and the fake cloud's event 2 is not the copy's event 2
- **THEN** the restore is refused, naming the restored head at size 3, the ledger's head at size 5 and the root that the events give at size 5; a later commit is refused, naming the refusal, and the fake cloud receives no push

#### Scenario: An object short of the ledger's head
- **WHEN** a copy of `notes_<drive>` restored at size 3 is opened with a ledger head at size 7, and the fake cloud holds five events
- **THEN** the restore is refused, naming the ledger's head at size 7 and the object's head at event 5, and the fake cloud receives no push

### Requirement: A proof that does not reach the object is tried again

Where the proof's pull does not reach the object, weir SHALL try it again on LiveStore's backoff, a second at first and at most 30 seconds, until it reaches the object or the store shuts, and the sync SHALL stay held meanwhile. Each failed try SHALL be the sync's last error, and the proof's calls SHALL end at the store's shut.

#### Scenario: A proof tried again
- **WHEN** a copy of `notes_<drive>` restored at size 3 is opened with the object's head at size 5 as the ledger's head, and the fake cloud refuses the first two connections with 503
- **THEN** the proof holds after the third, and the copy then holds the object's five events

#### Scenario: A store shut while its proof waits
- **WHEN** the fake cloud refuses every connection with 503 while a restored copy's proof waits, and the tool shuts the store
- **THEN** the shut returns, and the fake cloud received no push

### Requirement: Each judge follows the rule for every history

For every history, every ledger head over it or over a changed history at any size, and every loss entry that names that head or another, weir's judge SHALL answer as this capability gives, and SHALL never open or sync a store past a ledger head whose root its events do not give.

#### Scenario: Any history and any ledger head
- **WHEN** weir's judge is given any generated history, a ledger head over it or over a changed history at any size up to past the history's length, and loss entries that name that head or another
- **THEN** it lets the store stand exactly where an entry names the head, or where the head's size is at most the history's and the history gives its root; refuses exactly where neither holds and the size is at most the history's; and otherwise answers that the store is behind, with the history's head as its restored head

### Requirement: A loss entry is checked as weir spells it

weir SHALL hold a loss entry's arguments, as weir spells them, to the store's check before the tool makes the event from them. Where the check refuses them, weir SHALL refuse the opening, naming the event and the check's words, with nothing committed.

#### Scenario: An event that lacks a field of the entry
- **WHEN** a tool names for a loss an event that lacks the field `ledger`, whose check refuses the field and whose read leaves it out, and opens `notes_local`, restored at size 3, with a ledger head at size 5
- **THEN** the opening is refused, naming the event and the check's words, and the store's log still holds three events
