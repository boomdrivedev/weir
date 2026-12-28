# Spec Delta

## MODIFIED Requirements

### Requirement: An older is a duration

A guard's `older` SHALL be a string holding a length of time, a whole number and one unit, `s`, `m`, `h`, `d` or `w`, read as a stage's `quiet` is, and any other SHALL be refused naming it and what to write (a-length-of-time-is-a-whole-number-and-one-unit).

#### Scenario: An older that is no duration
- **WHEN** a guard declares `{ ev = "seen", older = "2 days" }`
- **THEN** the declaration is refused naming that guard's `older`

#### Scenario: An older of days
- **WHEN** a guard declares `{ ev = "seen", older = "2d" }`
- **THEN** it reads as two days

#### Scenario: An older of more than one part
- **WHEN** a guard declares `{ ev = "seen", older = "1h30m" }`
- **THEN** the declaration is refused naming that guard's `older`, with `90m` to write
