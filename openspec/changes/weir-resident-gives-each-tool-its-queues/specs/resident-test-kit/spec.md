# Spec Delta

## ADDED Requirements

### Requirement: A kit opens a tool's queues over a fake of the outside

A kit SHALL open a tool's queues with the tool's own deciding function and a fake of its calls, on the kit's tasks and paused clock. The fake SHALL answer each act by its id as the test plans it: with an outcome, a failure among them, after a time, or with a panic. The fake SHALL start no process and keep each call made. A call that the test did not plan SHALL fail the test, naming the act.

#### Scenario: A slow call
- **WHEN** a test plans that the act `push-1` answers after 20 seconds, within its limit
- **THEN** the act's end comes once the clock has moved 20 seconds, with no real wait, and holds the planned outcome

#### Scenario: A failed call
- **WHEN** a test plans that the act `push-1` answers the tool's failure, and that `push-2` panics
- **THEN** the function gets the failure as the end of `push-1` and the panic's words as the end of `push-2`

#### Scenario: A call the test did not plan
- **WHEN** the code under test begins the act `push-3`, which the test did not plan
- **THEN** the test fails, naming `push-3`

### Requirement: A kit makes a call late

A test SHALL be able to plan a call that answers only after its act's limit, and one that answers only when the test says so. A test SHALL be able to wait until a call has begun, so that no test guesses at a time.

#### Scenario: A call later than its limit
- **WHEN** a test plans that an act with a limit of 30 seconds answers after 32
- **THEN** the act's end says that the limit was reached, and holds the planned outcome

#### Scenario: An answer after another message
- **WHEN** a test holds a call's answer, waits until the call has begun, makes another ask, and then lets the answer go
- **THEN** the function gets the ask first and the act's end after it

### Requirement: A kit restarts a tool in the middle of a call

A kit SHALL restart a tool's queues at the test's word, as a killed process would: each call that runs ends with no outcome, nothing that was decided or ended but not written stays, and the queues open again on the same store with a deciding function made anew. The test SHALL plan whether a call takes effect as it begins or as it answers. The fake SHALL keep what took effect across the restart, and answer a look from it, or that it cannot tell where the test plans so.

#### Scenario: A restart before a call took effect
- **WHEN** a test plans a call that takes effect as it answers, and restarts the tool once the call has begun
- **THEN** the function gets the act as left with no end, and a look at it answers that it did not happen

#### Scenario: A restart after a call took effect
- **WHEN** a test plans a call that takes effect as it begins, and restarts the tool once the call has begun
- **THEN** the function gets the act as left with no end, and a look at it answers the planned outcome

#### Scenario: Nothing in memory stays
- **WHEN** a tool's deciding function counts its calls in memory, and the test restarts the tool
- **THEN** the count begins again at none
