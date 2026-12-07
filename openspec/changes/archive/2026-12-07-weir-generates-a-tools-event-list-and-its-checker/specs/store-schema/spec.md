# Spec Delta

## ADDED Requirements

### Requirement: Each event takes a variant of its own

An event `<Name>` SHALL take the variant `<Name>` of the generated `Event` in the lowest version that holds `<Name>`, and `V<N><Name>` in each later version `<N>` that holds it. weir SHALL refuse a store's schema in which two events would take one variant, naming both events.

#### Scenario: Two events of one variant
- **WHEN** version 1 holds `NoteWritten` and `V2NoteWritten`, and version 2 holds `NoteWritten`
- **THEN** weir refuses the schema, naming `v1.V2NoteWritten` and `v2.NoteWritten`

#### Scenario: One name in three versions
- **WHEN** versions 1, 2 and 3 each hold `NoteWritten`
- **THEN** weir takes the schema, whose events take the variants `NoteWritten`, `V2NoteWritten` and `V3NoteWritten`
