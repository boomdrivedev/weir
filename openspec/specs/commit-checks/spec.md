# commit-checks Specification

## Purpose
The check of each event of a tool's commit against what the store's object in the cloud checks before it takes a push: its size, its version and its maker, so that a fault is refused on the host at the commit and never waits on the copy as a refused push.

## Requirements

### Requirement: A commit is checked whole before LiveStore takes it

weir SHALL check each event of a commit, in the commit's order, before LiveStore takes any of them. At the first event that fails a check, weir SHALL refuse the whole commit, and the store SHALL hold none of its events.

#### Scenario: A commit refused whole
- **WHEN** a tool commits two events to `notes_local`, and the second fails its version's check
- **THEN** the commit is refused, naming the second event, and the store holds neither event

#### Scenario: A commit that passes
- **WHEN** a tool commits two events to `notes_local`, and each passes every check
- **THEN** the store holds both, in the order of the commit

### Requirement: An event is checked in the object's order

weir SHALL check an event first for its size, then for its name, then for a secret and a path, then for its arguments and then for its maker, and SHALL refuse the event for the first check that it fails. Those that the store's object makes of a push SHALL keep the object's order. The tool's own check SHALL come last.

#### Scenario: An event too large of a version not spoken
- **WHEN** a tool commits an event of a version that the cloud does not speak, whose one message would be past the cap
- **THEN** weir refuses it for its size

#### Scenario: A secret in a property that the version lacks
- **WHEN** a tool commits `v1.NoteWritten` with a property that its version lacks, whose name is a token
- **THEN** weir refuses it for the secret, and the refusal does not hold the name

### Requirement: An event fits in one message of the sync

An event SHALL pass its size check only where the one pull answer of sync-cf that would carry it alone, each part filled in later at its longest and each Option written with its `_id` as the cloud's longer encoding writes it, is at most 900,000 bytes, livestore-sync-cf's cap on a message.

#### Scenario: An event past the cap
- **WHEN** a tool commits `v1.NoteWritten` whose `text` is 900,000 letters
- **THEN** weir refuses it, giving its size and the cap of 900,000 bytes

#### Scenario: An event at the cap
- **WHEN** the check measures an event whose one message is exactly 900,000 bytes, and one whose message is a byte more
- **THEN** it passes the first, and refuses the second for its size

### Requirement: An event's name is one that the cloud speaks

An event SHALL pass its name check only where its name is one of the event names `v<N>.<Name>` that the tool gives as spoken, and the store's check takes the event's arguments as that event. weir SHALL give the check's own refusal where the check refuses the arguments, a property that the event's version lacks among them.

#### Scenario: A version the cloud does not speak
- **WHEN** the cloud speaks `v1.NoteWritten` alone, and a tool commits `v2.NoteWritten`
- **THEN** weir refuses it, saying that its name is none that the cloud speaks

#### Scenario: A name of no version
- **WHEN** a tool commits an event named `NoteWritten`
- **THEN** weir refuses it, saying that its name is none that the cloud speaks

#### Scenario: An event that a spoken version gained
- **WHEN** the cloud speaks `v1.NoteWritten` alone, the tool's schema also holds `v1.NoteArchived`, and a tool commits `v1.NoteArchived` with arguments that its file takes
- **THEN** weir refuses it, saying that its name is none that the cloud speaks

#### Scenario: Arguments the version refuses
- **WHEN** a tool commits `v1.NoteWritten` whose `id` fails its pattern
- **THEN** weir refuses it with the check's refusal, one failure at `/id` of the keyword `pattern`

#### Scenario: A property the version lacks
- **WHEN** a tool commits `v1.NoteWritten` with a property `mood` that its version lacks
- **THEN** weir refuses it with the check's refusal, one failure at the arguments themselves of the keyword `additionalProperties`

#### Scenario: An event the version does not hold
- **WHEN** the cloud speaks each event of version 1, and a tool commits `v1.NoteDeleted`, which version 1 does not hold
- **THEN** weir refuses it, saying that its name is none that the cloud speaks

### Requirement: An event that names its maker names the store's principal

A store's principal SHALL be the host that `host.toml` attaches as its backend in the cloud, or the principal of the sync that its tool gives. Where the tool names the field of an event that names its maker, and the store has a principal, the event SHALL pass its maker check only where that field is text equal to the principal. A field within a field SHALL be named by both names with a dot between. A store with no backend SHALL check no maker.

#### Scenario: An event made by its host
- **WHEN** a store synced as the host `hst-21fe31dfa154a261626bf854046fd227` commits an event whose maker's field names that host
- **THEN** the event passes its maker check

#### Scenario: An event made by another
- **WHEN** a store synced as the host `hst-21fe31dfa154a261626bf854046fd227` commits an event whose maker's field names another host
- **THEN** weir refuses it, naming the field and not its value

#### Scenario: An event with no maker
- **WHEN** a store synced as a host commits an event that the tool names a maker's field for, and the event holds no text in that field
- **THEN** weir refuses it, naming the field

#### Scenario: A maker named within a field
- **WHEN** a store synced as a host commits an event whose maker the tool names as `writtenBy.host`, and the event's `writtenBy` holds that host in `host`, holds another host there, or holds no `host`
- **THEN** the first passes its maker check, and the others are refused, naming `writtenBy.host`

#### Scenario: A store with no backend checks no maker
- **WHEN** a store with no backend commits an event whose maker's field names any host
- **THEN** the event passes its maker check

#### Scenario: An event made by the principal given
- **WHEN** a store that syncs as its tool gives, as the principal `principal-1`, commits an event whose maker's field names `principal-1`
- **THEN** the event passes its maker check

#### Scenario: An event made by another than the principal given
- **WHEN** a store that syncs as its tool gives, as the principal `principal-1`, commits an event whose maker's field names the host `hst-21fe31dfa154a261626bf854046fd227`
- **THEN** weir refuses it, naming the field and not its value

### Requirement: A refused commit names its event and the reason alone

A refused commit SHALL name the store, the failing event's place in the commit counted from 1, the event's name, and the reason. Its text and its debug form SHALL hold no part of any argument's value, since a value may hold a token.

#### Scenario: The place and the name of the event
- **WHEN** a tool commits three events of `v1.NoteWritten` to `notes_local`, and the second's `id` fails its pattern
- **THEN** the refusal names `notes_local`, the event 2 of the commit, `v1.NoteWritten`, and the failure at `/id` of the keyword `pattern`

#### Scenario: The value kept out
- **WHEN** weir refuses an event whose maker's field holds `bds1.secret`, and an event past the cap whose `text` holds `bds1.secret`
- **THEN** neither refusal's text nor its debug form holds `secret`

### Requirement: The check is a function of its inputs

weir's check of an event SHALL read nothing but the store as the cloud speaks it, what the tool says of its fields, the store's client id and principal, and the event's name and arguments. It SHALL keep nothing between calls, reach no network and no disk, and give the same answer for the same inputs.

#### Scenario: One event checked twice
- **WHEN** the check holds one event twice, with the same inputs
- **THEN** it gives the same answer both times
