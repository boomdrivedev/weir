# Spec Delta

## ADDED Requirements

### Requirement: A group of calls in its caller's process runs to one limit

`weir-bounded` SHALL run a group of calls that its caller makes in its own process to one limit and one halt, whatever number of calls the group holds. At whichever comes first, the group SHALL be dropped, so that no later call of it begins, and SHALL be said stopped at its limit or halted. A group begun with its halt set SHALL make no call. The caller SHALL give the timer of the limit, and `weir-bounded` SHALL start none.

#### Scenario: Three calls that together pass the limit
- **WHEN** a group of three calls, each of 20 seconds, runs to the family's limit on a paused clock
- **THEN** it is said stopped at its limit once 30 seconds have passed, the second call was dropped, and the third never began

#### Scenario: A group that ends within its limit
- **WHEN** a group of three calls, each of 5 seconds, runs to the family's limit on a paused clock
- **THEN** it gives the calls' answer once 15 seconds have passed

#### Scenario: A halt during a group
- **WHEN** a group's halt is set during its second call
- **THEN** the group is said halted, the second call was dropped, and the third never began

#### Scenario: A group begun with its halt set
- **WHEN** a group is run with its halt already set
- **THEN** it is said halted, and its first call never began
