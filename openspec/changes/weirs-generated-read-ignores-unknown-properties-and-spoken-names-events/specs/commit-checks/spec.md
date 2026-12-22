# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: An event is of a version the cloud speaks`
- TO: `### Requirement: An event's name is one that the cloud speaks`

## MODIFIED Requirements

### Requirement: An event is checked in the object's order

weir SHALL check an event first for its size, then for its name and its arguments, then for its maker, the order in which the store's object checks a push, and SHALL refuse the event for the first check that it fails.

#### Scenario: An event too large of a version not spoken
- **WHEN** a tool commits an event of a version that the cloud does not speak, whose one message would be past the cap
- **THEN** weir refuses it for its size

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
