# Spec Delta

## ADDED Requirements

### Requirement: A loss entry is checked as weir spells it

weir SHALL hold a loss entry's arguments, as weir spells them, to the store's check before the tool makes the event from them. Where the check refuses them, weir SHALL refuse the opening, naming the event and the check's words, with nothing committed.

#### Scenario: An event that lacks a field of the entry
- **WHEN** a tool names for a loss an event that lacks the field `ledger`, whose check refuses the field and whose read leaves it out, and opens `notes_local`, restored at size 3, with a ledger head at size 5
- **THEN** the opening is refused, naming the event and the check's words, and the store's log still holds three events
