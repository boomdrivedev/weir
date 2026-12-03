# resident-tasks Specification

## Purpose
A resident's tasks on one tracker under one tree of stop tokens, its core's calls on the bounded blocking pool, the one runtime that its `main` builds, and the clock that its edge gives its core.

## Requirements

### Requirement: Each task of a resident runs under its one stop

weir SHALL run each task that a resident gives it on the resident's one task tracker, with a stop token that is a child of the resident's root token. A stop SHALL cancel the root token and SHALL return only once every task on the tracker has ended.

#### Scenario: A stop with three tasks
- **WHEN** a resident runs three tasks that each wait on their stop token, and the resident stops
- **THEN** each task sees its token cancelled, and the stop returns once all three have ended

### Requirement: A scope stops with its parent and alone

weir SHALL give a part of a resident, such as a place or a repository, a scope whose token is a child of the resident's. A stop of the scope SHALL end the scope's tasks alone. A stop of the resident SHALL end every scope's tasks.

#### Scenario: One scope stopped
- **WHEN** a resident has the scopes `a` and `b`, each with one task, and stops `a`
- **THEN** the task of `a` ends, and the task of `b` runs on

#### Scenario: The resident stopped
- **WHEN** a resident with the scopes `a` and `b` stops
- **THEN** the tasks of `a` and of `b` both end

### Requirement: A core call runs on the blocking pool under the tracker

weir SHALL run each synchronous call of a resident's core on the runtime's blocking pool, as a task of the resident's tracker, and give its answer to the caller. A panic in the call SHALL reach the caller. A stop SHALL wait for each core call that runs.

#### Scenario: A core call and a stop
- **WHEN** a core call runs, and the resident stops while it runs
- **THEN** the stop returns only once the call has given its answer

#### Scenario: A core call that panics
- **WHEN** a core call panics
- **THEN** the task that awaits it panics with the same message

### Requirement: main builds the one runtime with a bounded blocking pool

weir SHALL build a resident's runtime for its `main`: a runtime of several threads with every driver on, whose blocking pool holds at most the bound that the tool gives. weir SHALL build no other runtime for a resident.

#### Scenario: A bound of two
- **WHEN** a resident's runtime has a blocking bound of 2, and four core calls each wait for a word
- **THEN** two calls run at one time, and the other two start only as the first two end

### Requirement: The edge gives its core the time of tokio's clock

weir SHALL give a resident's core the wall time from a start time and tokio's clock, so that the core's time moves only as tokio's clock moves. A resident SHALL take the system's time as its start time. A test SHALL give the start time it needs.

#### Scenario: A paused clock moved by 90 seconds
- **WHEN** the edge's clock starts at `2026-01-01T00:00:00Z` on a paused tokio clock, and the test moves the clock by 90 seconds
- **THEN** the core reads `2026-01-01T00:01:30Z`
