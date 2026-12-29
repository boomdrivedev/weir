# ledger-read Specification

## Purpose
weir's one read of the host's copy of an account's ledger. It reads the copy up to the last head that the copy took. From that read it gives every answer about teams, keys and store heads, each answer naming that head, and it counts no entry that the head does not prove.

## Requirements

### Requirement: The read counts only the entries under the last head taken

weir SHALL read an account's ledger copy once, from its first entry up to the size of the last head that the copy took, and SHALL count no entry past that size. This holds whether the object took the later entry or it waits on the host. Each answer of the read SHALL name that head's size and root.

#### Scenario: Entries pulled past the head
- **WHEN** the copy took the head at size 4, and then pulls entries 5 and 6 from the fake cloud, where entry 6 registers a key for a member
- **THEN** the read names the head at size 4, and the key stands for no principal at the head

#### Scenario: A key event of the host's own
- **WHEN** a tool commits a `v1.HostKeyRegistered` to a copy that took the head at size 3
- **THEN** the read names the head at size 3, and the host of that event holds no key

### Requirement: The read holds the copy's events to the head it took

weir SHALL compute the tree's root over the copy's first n events, n the size of the last head taken, through the tree's crate. Where the copy holds fewer than n synced events, or where that root is not the head's root, weir SHALL refuse the whole read, naming the head, and give no team, no key and no head.

#### Scenario: A kept head that the copy's events do not give
- **WHEN** the copy's kept head is a note of the copy's origin at size 2, and the copy's first 2 events do not give that note's root
- **THEN** the read is refused, naming the head at size 2, and gives no team, no key and no head

### Requirement: A copy that has taken no head answers behind

weir SHALL answer a read of a ledger copy that has taken no head as behind, naming the store and that it has taken no head. It SHALL give no team, no key and no head, however many events the copy holds.

#### Scenario: A synced copy with no head
- **WHEN** a copy synced with the fake cloud holds 3 events and has taken no head
- **THEN** the read answers behind, naming `ledger_acct-1` and that it has taken no head, and gives no team, no key and no head

### Requirement: A copy with no backend answers that it has none

weir SHALL answer a read of a ledger copy that has no backend by saying that the copy has no backend, naming the store. It SHALL give no team, no key and no head. A computer's own ledger, whose end no head shows, SHALL be read by the read of `ledger-local` alone.

#### Scenario: A copy opened with no host.toml
- **WHEN** a tool opens the copy of `acct-1` with no `host.toml`, commits a `v1.TeamMade` to it and reads it
- **THEN** the read answers that `ledger_acct-1` has no backend, and gives no team, no key and no head

### Requirement: An entry asked past the head answers behind

weir SHALL answer each question asked at an entry past the size of the last head taken as behind. The answer SHALL name the entry asked and the head's size, and give no key, no holder and no standing.

#### Scenario: Keys asked past the head
- **WHEN** the copy took the head at size 4, and a tool asks for a member's standing keys at entry 6
- **THEN** the answer is behind, naming entry 6 and the head at size 4

### Requirement: The read stops just before an event that its definition lacks

Where the copy's log holds an event under the last head taken whose name weir's pinned definition lacks, weir SHALL read up to the entry before it and no further. Each answer that depends on that entry or a later one SHALL be given as of the entry before, marked stale, naming the entry and its event. An answer about earlier entries SHALL not be stale.

#### Scenario: An event that weir's definition lacks
- **WHEN** the fake cloud writes a member's first key A at entry 1, an event of no key at entry 2, a `v9.NoteWritten` at entry 3 and a later key B of the member at entry 4, and the copy takes the head at size 4
- **THEN** the member's standing keys at entry 2 are A and are not stale, and at the head they are A, marked stale, naming entry 3 and `v9.NoteWritten`

#### Scenario: Teams past the stop
- **WHEN** the fake cloud writes an event of no team at entry 1, a `v1.TeamMade` of `release` at entry 2, a `v9.NoteWritten` at entry 3 and a `v1.TeamMemberAdded` of `m1` to `release` at entry 4, and the copy takes the head at size 4
- **THEN** the read gives the team `release` with no member, and marks the read stale, naming entry 3 and `v9.NoteWritten`

### Requirement: A read of the ledger builds each event kind's checker once

One read of an account's ledger copy, and one fold of team events, SHALL each build the checker of an event kind at most once, from weir's definition of the ledger, and SHALL keep none after it ends. Neither SHALL build a checker for an entry.

#### Scenario: A copy of many entries
- **WHEN** a copy took a head over 40 entries of two event kinds, and weir reads the copy
- **THEN** two checkers were built, and the read gives the teams that the entries make

#### Scenario: A fold that refuses an entry
- **WHEN** a tool folds team events of which one is refused by its event's check
- **THEN** the fold is refused, naming the entry's number and its event, with the check's own refusal

### Requirement: The words of a refusal steer no terminal

The words that weir gives of a refusal, of a stop and of a store's head that counts for nothing SHALL hold no control character, no line's end and no mark of text direction. Where an entry holds one, the words SHALL give its escape. The fields beside the words SHALL hold it as the entry does.

#### Scenario: An event's name that clears a terminal
- **WHEN** the read stops at an entry whose event's name holds a terminal's code and a line's end, or refuses it
- **THEN** the words are one line that names the event with each such character as its escape

### Requirement: An event says who stands for it in one field

weir SHALL judge a first key, a role's grant, a store's head and a host's key's revocation by the kind that its `vouchedBy`, `givenBy`, `writtenBy` or `removedBy` names in `is`, and by nothing that the event lacks. An event without that field, of a kind that is none, or without a property of its kind SHALL refuse the read. A property that the kind lacks SHALL change no judgment, one of another kind among them, and a commit of an event that holds one SHALL be refused.

#### Scenario: An event that does not say who stands for it
- **WHEN** an entry of one of the four events lacks its field, or the field lacks `is`
- **THEN** the read is refused whole, naming the entry and its event, and a commit of the event is refused

#### Scenario: An event whose kind is none
- **WHEN** the field of one of the four events names the kind `script`
- **THEN** the read is refused whole, naming the entry and its event, and a commit of the event is refused

#### Scenario: An event that lacks a property of its kind
- **WHEN** a first key of the kind `passkey`, a grant of the kind `member` or a removal of a host lacks its `signature`
- **THEN** the read is refused whole, naming the entry and its event, and a commit of the event is refused

#### Scenario: An event with a property that its kind lacks
- **WHEN** one of the four events, whose field is right, holds in it a property `colour`, or a property of another kind such as a `signature` beside `sign_in` or a `host` beside `cloud`
- **THEN** the read judges the event by its kind alone, and a commit of the event is refused

#### Scenario: A wrong signature beside a property that its kind lacks
- **WHEN** one of the signed kinds holds a signature that does not verify, and a property `colour`
- **THEN** the read is refused whole, naming the entry and its signature
