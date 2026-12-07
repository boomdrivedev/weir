## ADDED Requirements

### Requirement: A halt can be awaited

`Halt` SHALL give a wait that returns once the halt is set, by any of its clones and from any thread, and at once where it is set already. The wait SHALL run on any tokio runtime, of one thread or of several, and SHALL start no thread and no runtime, so that a call made in its own process ends at its caller's halt while a try is in flight.

#### Scenario: A wait on a halt set later
- **WHEN** a task on a tokio runtime of one thread awaits a halt's wait, and another thread sets a clone of the halt 200 ms later
- **THEN** the wait returns within a second of the set

#### Scenario: A wait on a halt already set
- **WHEN** a halt is set, and then its wait is awaited
- **THEN** the wait returns at once
