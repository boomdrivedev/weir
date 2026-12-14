## RENAMED Requirements

- FROM: `### Requirement: A kit gives a scratch state folder that goes with it`
- TO: `### Requirement: A kit gives a scratch data folder and state folder that go with it`

## MODIFIED Requirements

### Requirement: A kit gives a scratch data folder and state folder that go with it

A kit SHALL give its test a data folder and a state folder of its own, each made new for the test, and SHALL remove both at the kit's end.

#### Scenario: The state folder of a kit
- **WHEN** a kit's test writes a file in the kit's state folder
- **THEN** the file is there for the test, and the folder is gone after the kit's end

#### Scenario: The data folder of a kit
- **WHEN** a kit's test writes a file in the kit's data folder
- **THEN** the file is there for the test, and the folder is gone after the kit's end

### Requirement: A kit opens a store for its test

A kit SHALL open a store of the schema that the test gives, with the store as the cloud speaks it that the test gives beside it, with the kit's data folder and state folder, for the drive `local`, through the same opening that a tool takes, so that the store lies in the kit's data folder. The store SHALL never sync, and SHALL shut at the kit's end.

#### Scenario: A test store and a wait on it
- **WHEN** a kit's test opens a store, waits until the note `n1` is written, and commits the event that writes it
- **THEN** the wait returns, and no network is reached

#### Scenario: The kit's store lies in its data folder
- **WHEN** a kit's test opens a store
- **THEN** the store's folder is `stores/kit_local/` of the kit's data folder, and the kit's state folder holds no `stores/kit_local/`
