# Spec Delta

## MODIFIED Requirements

### Requirement: No real child of a test runs past its limit

Each real child that a kit starts SHALL carry the shorter of its call's limit and the kit's limit of 10 minutes. The kit SHALL measure it on the system's clock, not on the test's paused clock. At that limit, the kit SHALL kill the child's group, the call SHALL answer that the child was stopped at its limit, and the test SHALL fail, naming the child's word and the limit. No test SHALL assert a speed from the limit.

#### Scenario: A real child that never ends
- **WHEN** a kit's test starts a real child `sleep 600` with a limit of 1 second, and awaits its end
- **THEN** the child's group ends at the limit, the await returns, and the test fails, naming the child's word and its limit

#### Scenario: A call whose limit is longer than the kit's
- **WHEN** the kit is told of a child whose call's limit is 30 days, and of one whose limit is 1 second
- **THEN** it holds the first to 10 minutes and the second to 1 second
