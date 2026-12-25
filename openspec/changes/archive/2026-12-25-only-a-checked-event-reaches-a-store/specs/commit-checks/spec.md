# Spec Delta

## MODIFIED Requirements

### Requirement: An event is checked in the object's order

weir SHALL check an event first for its size, then for its name, then for a secret and a path, then for its arguments and then for its maker, and SHALL refuse the event for the first check that it fails. Those that the store's object makes of a push SHALL keep the object's order. The tool's own check SHALL come last.

#### Scenario: An event too large of a version not spoken
- **WHEN** a tool commits an event of a version that the cloud does not speak, whose one message would be past the cap
- **THEN** weir refuses it for its size

#### Scenario: A secret in a property that the version lacks
- **WHEN** a tool commits `v1.NoteWritten` with a property that its version lacks, whose name is a token
- **THEN** weir refuses it for the secret, and the refusal does not hold the name

### Requirement: The check is a function of its inputs

weir's check of an event SHALL read nothing but the store as the cloud speaks it, what the tool says of its fields, the store's client id and principal, and the event's name and arguments. It SHALL keep nothing between calls, reach no network and no disk, and give the same answer for the same inputs.

#### Scenario: One event checked twice
- **WHEN** the check holds one event twice, with the same inputs
- **THEN** it gives the same answer both times
