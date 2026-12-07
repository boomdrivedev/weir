# Spec Delta

## ADDED Requirements

### Requirement: A refused push waits on the store

Where the cloud's object refuses a push of a store, the store SHALL stay open, SHALL keep each event of the push and each event after it, and SHALL take each later commit. Its sync SHALL send the events again on LiveStore's backoff until the object takes them, with no act of the tool or the person. weir SHALL take back no event and drop none.

#### Scenario: Two notes refused until the cause is fixed
- **WHEN** a store's backend refuses each push as the cloud's object does, its tool commits a note and then a second note, and later the backend takes each push
- **THEN** the store's tables hold both notes while the backend refuses them, and once it takes pushes the backend holds both notes in the order of their commits
