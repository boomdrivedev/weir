## ADDED Requirements

### Requirement: A caught core call gives its panic back as words

weir SHALL run a resident's caught core call as it runs each core call: on the runtime's blocking pool, as a task of the resident's tracker, and a stop SHALL wait for it. A panic in a caught call SHALL end that call alone. The caller SHALL get an error that holds the panic's words, where its payload is a `String` or a `&str`, or that says that the panic had no words. The error SHALL say that the core call panicked, with those words. The caller SHALL run on, and its next core call SHALL run.

#### Scenario: A caught core call that panics with words
- **WHEN** a caught core call panics with the words `the core's own words`, and its caller then makes a caught core call that answers 7
- **THEN** the first call gives an error that holds `the core's own words` and says `the core call panicked: the core's own words`, and the second call answers 7

#### Scenario: A caught core call that panics with no words
- **WHEN** a caught core call panics with a payload that is neither a `String` nor a `&str`
- **THEN** the call gives an error that holds no words and says `the core call panicked with no words`

#### Scenario: A caught core call and a stop
- **WHEN** a caught core call runs, and the resident stops while it runs
- **THEN** the stop returns only once the call has given its answer
