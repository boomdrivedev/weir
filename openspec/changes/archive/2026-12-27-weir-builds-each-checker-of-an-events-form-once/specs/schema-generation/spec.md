# Spec Delta

## ADDED Requirements

### Requirement: A store's Rust builds the checker of each event

The `mod.rs` of a store's schema SHALL give a call that builds the checker of a name `v<N>.<Name>` from the files that the version modules hold, as weir's one checker builds it. The generated Rust SHALL hold no static and keep no checker.

#### Scenario: The test schema's instances, by built checkers
- **WHEN** weir's test builds the checker of each event of the test schema with the generated call, and holds to it each example and each instance that the test schema holds as refused
- **THEN** each answer is the one that the generated `check` gives

#### Scenario: A checker of a name of no event
- **WHEN** weir's test asks the generated call for the checker of `v1.NoteDeleted`
- **THEN** it is refused, saying that the schema holds no `v1.NoteDeleted`

### Requirement: An event is read and written by held checkers

`Event` SHALL read an event, make a writer's event, check an event and give an event's LiveStore input by checkers that its caller holds. Each SHALL ask them for the checker of the event's own name, SHALL build none itself, and SHALL give the answer that its call without held checkers gives, a refusal's words among it. The calls without held checkers SHALL stay as they are.

#### Scenario: Both ways alike
- **WHEN** weir's test reads, writes, checks and gives the input of each event of the test schema, from each example and each refused instance, by held checkers and without them
- **THEN** each pair of answers is equal

#### Scenario: No checker built by the event
- **WHEN** weir's test reads the example of `v1.NoteWritten` 100 times by held checkers that count each checker they build
- **THEN** one checker is built
