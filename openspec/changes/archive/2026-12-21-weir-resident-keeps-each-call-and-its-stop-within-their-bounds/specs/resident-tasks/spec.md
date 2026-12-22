# Spec Delta

## ADDED Requirements

### Requirement: A stop waits at most its bound

A stop of a resident, or of a scope, SHALL take the bound that the tool gives, and SHALL wait for its tasks and core calls no longer than that. Where the bound passes first, the stop SHALL return, saying how many still run and the bound that passed. weir SHALL give no bound of its own.

#### Scenario: A core call that ignores its halt
- **WHEN** a core call runs that never reads its halt, and the resident stops with a bound of 15 seconds
- **THEN** the stop returns once 15 seconds have passed, saying that 1 still runs and naming `15s`, while the call still runs

#### Scenario: A task that ignores its stop
- **WHEN** a resident has two tasks that ignore their stop token and one that ends at it, and stops with a bound of 15 seconds
- **THEN** the stop returns once 15 seconds have passed, saying that 2 still run

### Requirement: A core call is given the stop's halt

weir SHALL give each core call, caught or not, a halt for its waits on another tool or a remote. A stop of the resident, or of the scope that the call runs in, SHALL set the halt, also where the task that awaited the call has dropped. A stop of another scope SHALL NOT set it.

#### Scenario: A core call that waits on its halt
- **WHEN** a core call and a caught core call each wait until their halt is set, and the resident stops
- **THEN** both calls answer, and the stop returns with nothing left

#### Scenario: A stop of one scope
- **WHEN** the scopes `a` and `b` each run a core call, and `a` stops
- **THEN** the halt of the call of `a` is set, and the halt of the call of `b` is not

#### Scenario: A core call whose caller has dropped
- **WHEN** the task that awaits a core call drops while the call runs, and the resident then stops
- **THEN** the call's halt is set, and the stop returns once the call has ended

### Requirement: The runtime's drop waits for no blocked call

Where a resident's `main` drops its runtime, weir SHALL drop each task that is left, and SHALL wait at most 1 second for the runtime's threads. A core call that still runs SHALL NOT hold the drop past that.

#### Scenario: A runtime dropped while a core call is blocked
- **WHEN** a core call waits for a word that comes only after the runtime's drop, and `main` drops the runtime
- **THEN** the drop returns while the call still waits

## MODIFIED Requirements

### Requirement: Each task of a resident runs under its one stop

weir SHALL run each task that a resident gives it on the resident's one task tracker, with a stop token that is a child of the resident's root token. A stop SHALL cancel the root token and SHALL return once every task on the tracker has ended, or once its bound has passed.

#### Scenario: A stop with three tasks
- **WHEN** a resident runs three tasks that each wait on their stop token, and the resident stops
- **THEN** each task sees its token cancelled, and the stop returns once all three have ended

### Requirement: A core call runs on the blocking pool under the tracker

weir SHALL run each synchronous call of a resident's core on the runtime's blocking pool, as a task of the resident's tracker, and give its answer to the caller. A panic in the call SHALL reach the caller. A stop SHALL wait for each core call that runs, within the stop's bound.

#### Scenario: A core call and a stop
- **WHEN** a core call runs, and the resident stops while it runs
- **THEN** the stop returns only once the call has given its answer, within its bound

#### Scenario: A core call that panics
- **WHEN** a core call panics
- **THEN** the task that awaits it panics with the same message

### Requirement: A caught core call gives its panic back as words

weir SHALL run a resident's caught core call as it runs each core call, and a stop SHALL wait for it in the same way. A panic in a caught call SHALL end that call alone. The caller SHALL get an error that says that the core call panicked, with the panic's words where its payload is a `String` or a `&str`, or that says that the panic had no words. The caller SHALL run on, and its next core call SHALL run.

#### Scenario: A caught core call that panics with words
- **WHEN** a caught core call panics with the words `the core's own words`, and its caller then makes a caught core call that answers 7
- **THEN** the first call gives an error that holds `the core's own words` and says `the core call panicked: the core's own words`, and the second call answers 7

#### Scenario: A caught core call that panics with no words
- **WHEN** a caught core call panics with a payload that is neither a `String` nor a `&str`
- **THEN** the call gives an error that holds no words and says `the core call panicked with no words`

#### Scenario: A caught core call and a stop
- **WHEN** a caught core call runs, and the resident stops while it runs
- **THEN** the stop returns only once the call has given its answer, within its bound
