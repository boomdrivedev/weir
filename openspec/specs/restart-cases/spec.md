# restart-cases Specification

## Purpose
The four cases that prove that a tool loses nothing and does nothing twice where its resident stops and starts again. A tool runs them on its own deciding function and its own acts, from a crate that only tests take.

## Requirements

### Requirement: The restart cases run on a tool's own function and acts

weir SHALL give a helper, in a crate that only tests take, that runs a tool's own deciding function, records and acts, first with no stop, and then once for each of four stops, each on stores and an outside made new. After each stop it SHALL shut the stores and open them again. Each case SHALL end with the same compared state as the run with no stop, and with no effect done twice. A failure SHALL name its case.

#### Scenario: A tool that passes
- **WHEN** the helper runs a tool whose acts check what they changed
- **THEN** all four cases pass

### Requirement: A stop before a request's commit leaves nothing done

The helper SHALL stop the tool once its function has decided a request and nothing is committed. It SHALL hold that the caller got no answer of yes, that the store has no new event, and that no effect was done. After the start it SHALL make the request again, with the same id.

#### Scenario: A tool that acts as it decides
- **WHEN** the helper runs a tool whose deciding function itself changes the outside
- **THEN** the case fails, naming the stop before the commit

### Requirement: A stop before an act's run loses no act

The helper SHALL stop the tool once the event that begins an act is committed and the act has not run. It SHALL hold that no effect was done, and that the act is done once after the start.

#### Scenario: A tool that forgets an unfinished act
- **WHEN** the helper runs a tool that names no unfinished act
- **THEN** the case fails, naming the stop before the act's run

### Requirement: A stop before an end's commit repeats no effect

The helper SHALL stop the tool once an act has run and its end is not committed. It SHALL hold that one effect was done and that the store has no end of the act. After the start, the end SHALL be in the store and the effect SHALL still be done once.

#### Scenario: A tool that repeats with no look
- **WHEN** the helper runs a tool whose check always says that the act was not done, and whose repeat changes the outside again
- **THEN** the case fails, naming the stop before the end's commit and the act

### Requirement: A stop before news is read loses no change

The helper SHALL change the outside, send the tool news, and stop the tool before it takes the news. It SHALL send no news after the start, and SHALL hold that the tool read the outside and that its state holds the change.

#### Scenario: A tool that ignores the news of its start
- **WHEN** the helper runs a tool whose function decides nothing on news
- **THEN** the case fails, naming the stop before the news is read

### Requirement: A request made twice is done once

In the run with no stop, once the request's act has ended, the helper SHALL make the request a second time with the same id. It SHALL hold that the caller gets as many events as the first time, that no store has a new event, and that no effect was done. A failure SHALL name the request made again.

#### Scenario: A tool that knows its request
- **WHEN** the helper runs a tool whose events hold the id of their request and whose records find them by it
- **THEN** the run passes

#### Scenario: A tool that forgets a request
- **WHEN** the helper runs a tool whose records never find a request's events
- **THEN** the run fails, naming the request made again
