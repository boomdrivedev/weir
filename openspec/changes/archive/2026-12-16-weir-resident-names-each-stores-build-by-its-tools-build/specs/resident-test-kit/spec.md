## MODIFIED Requirements

### Requirement: A kit opens a store for its test

A kit SHALL open a store of the schema that the test gives, with the store as the cloud speaks it that the test gives beside it, and the kit's own build, the revision `kit` built by `the kit`, with the kit's data folder and state folder, for the drive `local`, through the same opening that a tool takes, so that the store lies in the kit's data folder. The store SHALL never sync, and SHALL shut at the kit's end.

#### Scenario: A test store and a wait on it
- **WHEN** a kit's test opens a store, waits until the note `n1` is written, and commits the event that writes it
- **THEN** the wait returns, and no network is reached

#### Scenario: The kit's store lies in its data folder
- **WHEN** a kit's test opens a store
- **THEN** the store's folder is `stores/kit_local/` of the kit's data folder, and the kit's state folder holds no `stores/kit_local/`

#### Scenario: The kit's store names the kit's build
- **WHEN** a kit's test opens a store
- **THEN** the store's tables hold `build` with no row, whose column `name` has the default `revision kit, built by the kit`
