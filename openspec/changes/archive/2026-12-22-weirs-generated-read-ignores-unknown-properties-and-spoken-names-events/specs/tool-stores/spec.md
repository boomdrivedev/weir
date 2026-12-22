# Spec Delta

## MODIFIED Requirements

### Requirement: A tool opens its store with the store as the cloud speaks it

A tool SHALL give, with its store's schema, the store as the cloud speaks it: the name `v<N>.<Name>` of each event that the cloud speaks, the store's check of an event against its version, and the field of each event that names its maker. weir SHALL check each commit to the store against it, and SHALL open no store without it.

#### Scenario: The test store as the cloud speaks it
- **WHEN** a tool opens the test store with each event name of its generated Rust as spoken and the test store's generated check, and commits `v1.NoteWritten` with the id `note-0a1b2c3d` and the text `Milk.`
- **THEN** the store holds the note

## ADDED Requirements

### Requirement: A store takes an event that holds a property its schema lacks

Where a store's object gives an event that holds a property that the tool's schema lacks, the store SHALL take the event, write its tables from the rest of it, and keep the event in its log as the object gave it. The store's sync SHALL go on past the event.

#### Scenario: A property that the tool's schema lacks
- **WHEN** the fake cloud writes `v1.NoteWritten` with a property `mood` that the test store's schema lacks and then a second `v1.NoteWritten` without it, and a tool opens a copy of the store
- **THEN** the copy's tables hold both notes, and its log holds the first event with its `mood`

### Requirement: A tool that takes a new set reads what its older set lacked

Where a tool opens a store with a new build whose schema gives an event a property that the build before lacked, the opening SHALL build the store's tables again from its log, so that they hold the property of each event that the log holds with it, those taken before the new build among them.

#### Scenario: A set that gains a property
- **WHEN** a tool with the revision `a1` holds a copy whose log has `v1.NoteWritten` with a property `mood` that its schema lacks, shuts it, and opens it with the revision `a2`, whose schema gives `v1.NoteWritten` an optional `mood` that its tables keep
- **THEN** the copy's tables hold the note with its `mood`
