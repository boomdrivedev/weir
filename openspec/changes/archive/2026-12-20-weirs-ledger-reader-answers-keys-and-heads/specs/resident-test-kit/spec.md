## ADDED Requirements

### Requirement: A kit serves a fake cloud of a store

The kit SHALL serve a fake cloud for a test on 127.0.0.1. It speaks LiveStore's sync as the cloud's object does, writes events of its own that no client pushed, and answers the head key's address and the snapshot ask with a head that a test seed signs over its log under the domain `example.dev`. It SHALL give the attachment that syncs an opening with it, and reach no other network.

#### Scenario: A copy of a fake cloud's own events
- **WHEN** a test's fake cloud writes two events of its own, and a ledger copy that the kit attaches to it takes its head
- **THEN** the copy's log holds the two events, each with the fake cloud's client and session, and the copy takes the head at size 2
