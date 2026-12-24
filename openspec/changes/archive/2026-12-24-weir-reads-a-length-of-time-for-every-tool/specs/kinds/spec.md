# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A stage's quiet time is one whole number of s, m or h`
- TO: `### Requirement: A stage's quiet time is a length of time`

## MODIFIED Requirements

### Requirement: A stage's quiet time is a length of time
A stage's `quiet` SHALL be a string holding a length of time, a whole
number and one unit, `s`, `m`, `h`, `d` or `w`, and SHALL read as the
time it names (a-length-of-time-is-a-whole-number-and-one-unit).
Any other value SHALL be refused naming the field and what to write.

#### Scenario: A stage's quiet time reads as a duration
- **WHEN** five stages declare `quiet = "45m"`, `quiet = "90s"`, `quiet = "2h"`, `quiet = "1d"` and `quiet = "1w"`
- **THEN** they read as forty-five minutes, ninety seconds, two hours, one day and one week

#### Scenario: A quiet time of more than one part is refused
- **WHEN** a stage declares `quiet = "1h30m"`
- **THEN** the declaration is refused naming that stage's `quiet` field, with `90m` to write

#### Scenario: A quiet time with no unit is refused
- **WHEN** a stage declares `quiet = 45`, and another `quiet = "45"`
- **THEN** the declaration is refused naming each stage's `quiet` field, each with `45m` among the forms to write, and the first says to write it in quotes
