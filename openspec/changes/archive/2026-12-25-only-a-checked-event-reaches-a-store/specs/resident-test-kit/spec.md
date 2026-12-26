# Spec Delta

## ADDED Requirements

### Requirement: The kit writes what a store's sync brings
The kit SHALL give a test `brought`, which writes events into an open store as the store's sync writes what the cloud sends: with no check, since the cloud took each event from its writer. It exists under the feature `kit` alone, so no tool's program holds it. The events SHALL have the store's own client. A test that needs another writer uses the fake cloud's `Cloud::write`.

#### Scenario: An event that a sync brings
- **WHEN** a test gives `brought` an event with a path in a field of words, which the store's commit refuses
- **THEN** the store holds the event, with the store's own client as its writer

#### Scenario: A store that is shut
- **WHEN** a test gives `brought` an event for a store that is shut
- **THEN** it gives the words that say so, and writes nothing

### Requirement: A kit opens a store with what a tool says of its fields

A kit SHALL let a test open its store with the same words that a tool gives at its own opening: the fields that may hold a path, the fields that hold an identifier, the folders that it knows, and the tool's own check. A store that a test opens without them SHALL have none.

#### Scenario: A tool's fields in the kit
- **WHEN** a kit's test opens a store with a field named for a path, and commits an event with a path in that field and then one with a path in another
- **THEN** the store takes the first and refuses the second, naming its field
