# Spec Delta

## MODIFIED Requirements

### Requirement: A stop before a request's commit leaves nothing done

The helper SHALL stop the tool once its function has decided a request and nothing is committed. It SHALL hold that the caller got no answer of yes, that the store has no new event, and that no effect was done. After the start it SHALL make the request again, with the same id.

#### Scenario: A tool that acts as it decides
- **WHEN** the helper runs a tool whose deciding function itself changes the outside
- **THEN** the case fails, naming the stop before the commit

## ADDED Requirements

### Requirement: A request made twice is done once

In the run with no stop, once the request's act has ended, the helper SHALL make the request a second time with the same id. It SHALL hold that the caller gets as many events as the first time, that no store has a new event, and that no effect was done. A failure SHALL name the request made again.

#### Scenario: A tool that knows its request
- **WHEN** the helper runs a tool whose events hold the id of their request and whose records find them by it
- **THEN** the run passes

#### Scenario: A tool that forgets a request
- **WHEN** the helper runs a tool whose records never find a request's events
- **THEN** the run fails, naming the request made again
