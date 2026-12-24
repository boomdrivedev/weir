# Spec Delta

## ADDED Requirements

### Requirement: An age and a soak time are lengths of time

A match's `older` and `soak_time` SHALL each be a string holding a length of time, a whole number and one unit, `s`, `m`, `h`, `d` or `w`. Any other value SHALL refuse the policy naming the key, with what to write in its place (a-length-of-time-is-a-whole-number-and-one-unit).

#### Scenario: Each unit in a match
- **WHEN** one policy's rules give `older` as `"90s"`, `"30m"`, `"48h"`, `"2d"` and `"1w"`, and another's give `soak_time` so
- **THEN** each reads as the time it names

#### Scenario: A length of time in another form
- **WHEN** a rule gives `older = "1h30m"`, and another policy's rule `soak_time = 48`
- **THEN** each policy is refused, the first naming `older` with `90m` to write, and the second naming `soak_time` with `48h` among the forms to write, in quotes

## MODIFIED Requirements

### Requirement: A soak's form is read whole and refused naming the field

A soak SHALL be read from a table of exactly `installation`, a text that is not empty, and `soak_time`, a length of time. An `installation` that is not such a text SHALL refuse the policy naming `<at>.installation`, a `soak_time` that is not a length of time naming `<at>.soak_time`, and a table of one of the two keys without the other, or of a third key, naming `<at>`.

#### Scenario: A soak read
- **WHEN** a rule's `when` is `{ installation = "production", soak_time = "2d" }`
- **THEN** it reads as a soak of `production` of two days

#### Scenario: A soak out of its form
- **WHEN** a rule's `when` is `{ installation = "production", soak_time = "2x" }`, `{ installation = "production", soak_time = 48 }`, `{ installation = "", soak_time = "1d" }`, `{ installation = 3, soak_time = "1d" }`, `{ installation = "production" }` or `{ installation = "production", soak_time = "1d", fact = "level" }`
- **THEN** each policy is refused, naming `rules[0].when.soak_time`, `rules[0].when.soak_time`, `rules[0].when.installation`, `rules[0].when.installation`, `rules[0].when` and `rules[0].when`, in that order

#### Scenario: A soak out of its form under any
- **WHEN** a rule's `when` is `{ any = [{ installation = "production", soak_time = "1x" }] }`
- **THEN** the policy is refused, naming `rules[0].when.any[0].soak_time`

