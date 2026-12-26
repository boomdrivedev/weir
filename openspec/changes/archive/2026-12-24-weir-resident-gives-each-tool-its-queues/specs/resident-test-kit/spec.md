# Spec Delta

## ADDED Requirements

### Requirement: A kit runs a tool's queues with fake acts

A kit SHALL open the same queues that a resident opens, on the kit's tasks and paused clock, with acts whose replies the test scripts by the act's id: an outcome, a failure among them, after a time, a panic, or a reply that is held until the test lets it go. The fake SHALL start no process and SHALL keep each run and each effect. A run that the test did not script SHALL fail the test, naming the act.

#### Scenario: A slow act
- **WHEN** a test scripts a reply after 20 seconds for an act with a timeout of 30
- **THEN** the act's end comes once the clock has moved 20 seconds, with no real wait

#### Scenario: A late act
- **WHEN** a test holds an act's reply, waits until the run has begun, makes another request, and lets the reply go
- **THEN** the function gets the request first and the act's end after it

#### Scenario: An act the test did not script
- **WHEN** the code under test begins the act `push-3`, which the test did not script
- **THEN** the test fails, naming `push-3`

### Requirement: A kit kills a tool's queues at a point

A kit SHALL kill a tool's queues at the point that the test names: before a decision's commit, before an act's run, before the commit of an act's end, or before news is read. A kill SHALL drop each task where it is, with no grace and no answer. The fake's effects and the store's events SHALL stay for the queues that open next. A kit SHALL let a test wait until its queues have no message and no act left.

#### Scenario: A kill before an act runs
- **WHEN** a test kills the queues before an act's run, and opens them again
- **THEN** the store holds the event that begins the act, the fake holds no run from before the kill, and the function gets the act as unfinished

#### Scenario: Queues that are idle
- **WHEN** a test waits until its queues are idle while an act with a reply after 20 seconds runs
- **THEN** the wait returns only once the act's end is in the store
