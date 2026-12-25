# Spec Delta

## ADDED Requirements

### Requirement: A kit opens a store with what a tool says of its fields

A kit SHALL let a test open its store with the same words that a tool gives at its own opening: the fields that may hold a path, the fields that hold an identifier, and the tool's own check. A store that a test opens without them SHALL have none.

#### Scenario: A tool's fields in the kit
- **WHEN** a kit's test opens a store with a field named for a path, and commits an event with a path in that field and then one with a path in another
- **THEN** the store takes the first and refuses the second, naming its field
