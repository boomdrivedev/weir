# cadence Specification

## Purpose
Says whether a scheduled thing is due, from its five-field cron
schedule, its last run and now alone, so every host and machine of the
family that asks gets the same answer (59, 60, C.5).

## Requirements

### Requirement: A thing that has never run is due

Cadence SHALL say due for a thing whose last run is that it never has
(84), whatever its schedule and whatever now is (59).

#### Scenario: First tick of a new schedule

- **WHEN** a thing scheduled `0 9 * * *` has never run and now is
  2026-11-03T08:00 in America/New_York
- **THEN** cadence says due, though 09:00 has not yet come that day

### Requirement: A thing is due when a named time has come since its last run

Cadence SHALL say due exactly when some time its schedule names lies
strictly after the last run and at or before now, and not due otherwise
(59). A named time equal to the last run has not come since it.

#### Scenario: Before the next named time

- **WHEN** a thing scheduled `0 * * * *` last ran at 09:00:00 and now is
  09:59:59 the same day
- **THEN** cadence says not due

#### Scenario: At the next named time

- **WHEN** a thing scheduled `0 * * * *` last ran at 09:00:00 and now is
  10:00:00 the same day
- **THEN** cadence says due

#### Scenario: A run that began on the named time

- **WHEN** a thing scheduled `0 * * * *` last ran at 10:00:00 and now is
  10:00:30 the same day
- **THEN** cadence says not due

#### Scenario: A run that began a fraction before the named time

- **WHEN** a thing scheduled `0 * * * *` last ran at 09:59:59.700 and now
  is 10:00:00.000 the same day
- **THEN** cadence says due

#### Scenario: A last run later than now

- **WHEN** a thing scheduled `0 * * * *` last ran at 11:00:00 and now is
  10:30:00 the same day
- **THEN** cadence says not due

### Requirement: A run missed while the machine slept is caught up once

However many times a schedule named while a machine slept, cadence SHALL
say due once on waking, and once that run is the last run, not due until
the next time the schedule names (60, S13).

#### Scenario: Three hourly times slept through

- **WHEN** a thing scheduled `0 * * * *` last ran at 06:00, the machine
  sleeps until 09:20, and cadence is asked at 09:20
- **THEN** cadence says due, one answer for the 07:00, 08:00 and 09:00
  it missed
- **AND WHEN** the thing then runs at 09:20 and cadence is asked at
  09:21 and at 09:59
- **THEN** cadence says not due both times
- **AND WHEN** cadence is asked at 10:00
- **THEN** cadence says due

### Requirement: Cadence reads the schedule, the last run and now and nothing else

Cadence SHALL answer from the schedule, the last run and now alone, so
two machines given the same three agree (59). Through the clock it SHALL
ask for now and the last run, once each, and for nothing else (85). It
SHALL read no file, network, setting or environment variable to answer.

#### Scenario: Two machines given the same three

- **WHEN** the same schedule, last run and now are given to cadence in
  two processes whose own time zones are Asia/Tokyo and
  America/Los_Angeles
- **THEN** both say the same

#### Scenario: The clock is asked for two things

- **WHEN** cadence is asked whether a thing is due through a clock that
  records what it is asked
- **THEN** the clock was asked for now once and for that thing's last
  run once, and nothing more

### Requirement: The schedule is read in the machine's local time

Cadence SHALL read the times a schedule names in the time zone of the
now it is given (C.5), and the machine's clock SHALL give now in the
machine's local time zone (83; ruling 7 of section 10).

#### Scenario: The same instant in two zones

- **WHEN** a thing scheduled `0 9 * * *` last ran at the instant
  2026-11-02T17:00Z, and now is the instant 2026-11-03T14:30Z
- **THEN** cadence says due when that now is given in Europe/Berlin,
  where it is 15:30 and 09:00 has come since 18:00 the day before, and
  not due when it is given in America/Los_Angeles, where it is 06:30
  and the last run was 09:00 the day before

#### Scenario: The machine's now

- **WHEN** the machine's clock is read in a process whose local time
  zone is Australia/Adelaide
- **THEN** the now it gives is in Australia/Adelaide

### Requirement: A schedule is five-field cron

Cadence SHALL read a schedule of five fields, minute, hour, day of
month, month and day of week, each `*`, a number, a range, a list or a
step over `*` or a range, with month and weekday names. When both day
fields are restricted, a day matching either SHALL do; when one is `*`,
the other alone SHALL decide (C.5).

#### Scenario: Lists, ranges, steps and names

- **WHEN** the schedule `*/15 9-17 * JAN,JUL mon-fri` is read
- **THEN** it names 09:00, 09:15 and onward to 17:45 on weekdays of
  January and July, and no other time

#### Scenario: A weekday with day of month unrestricted

- **WHEN** a thing scheduled `0 9 * * MON` last ran on Monday
  2026-11-02T09:00 and now is Sunday 2026-11-08T23:59
- **THEN** cadence says not due

#### Scenario: Both day fields restricted

- **WHEN** the schedule `0 9 1 * MON` is read
- **THEN** it names 09:00 on the first of each month and on every
  Monday

#### Scenario: Sunday as 0 and as 7

- **WHEN** the schedules `0 9 * * 0` and `0 9 * * 7` are read
- **THEN** both name 09:00 on Sundays alone

### Requirement: A schedule that is not five-field cron is refused

Cadence SHALL refuse, when it is read, a schedule with other than five
fields, a nickname, a seconds or year field, a specifier five-field cron
does not have (`L`, `W`, `#`, `?`, `+`), an unknown name, or a value out
of its field's range, naming the field and why. A refused schedule is
never read as never due.

#### Scenario: Six fields

- **WHEN** the schedule `0 0 9 * * *` is read
- **THEN** it is refused, naming the count of fields

#### Scenario: A nickname

- **WHEN** the schedule `@hourly` is read
- **THEN** it is refused, naming the nickname

#### Scenario: An extension

- **WHEN** the schedule `0 9 L * *` is read
- **THEN** it is refused, naming the day-of-month field and `L`

#### Scenario: A value out of range

- **WHEN** the schedule `60 * * * *` is read
- **THEN** it is refused, naming the minute field and `60`

### Requirement: Daylight-saving changes name each fixed time once

Where the hour field names fewer than all 24 hours, however written, the
times a clock's skip removes SHALL be named once, at the first minute
after it, and a time that occurs twice SHALL be named at its first
occurrence alone. A schedule of all 24 hours SHALL go on through both
passes of a repeated hour, and after a skip at the next time it names. The
day fields SHALL be matched on the date the schedule names (C.5).

#### Scenario: A time the clock skips

- **WHEN** a thing scheduled `30 2 * * *` in America/New_York last ran
  at 2026-03-07T02:30-05:00 and now is 2026-03-08T03:00-04:00, the
  first minute after that morning's skip from 02:00 to 03:00
- **THEN** cadence says due

#### Scenario: A time the clock repeats

- **WHEN** a thing scheduled `30 1 * * *` in America/New_York last ran
  at 2026-11-01T01:30-04:00, in the first pass of that morning's
  repeated hour, and now is 2026-11-01T01:45-05:00, in the second pass
- **THEN** cadence says not due

#### Scenario: Several times the clock skips

- **WHEN** the schedule `0,15,30 2 * * *` is read in America/New_York on
  2026-03-08, whose clock skips from 02:00 to 03:00
- **THEN** it names 03:00 that day, once, and no other time

#### Scenario: Several times the clock repeats

- **WHEN** the schedule `0,15,30 1 * * *` is read in America/New_York on
  2026-11-01, whose clock falls back from 02:00 to 01:00
- **THEN** it names 01:00, 01:15 and 01:30 at -04:00, in the first pass,
  and no other time

#### Scenario: A time before the skip

- **WHEN** a thing scheduled `0 1 * * *` in America/New_York last ran at
  2026-03-08T01:00-05:00 and now is 2026-03-08T03:00-04:00
- **THEN** cadence says not due

#### Scenario: A schedule of every hour on the day of a repeat

- **WHEN** the schedule `*/30 * * * *`, `*/30 0-23 * * *` or
  `*/30 */1 * * *` is read in America/New_York on 2026-11-01
- **THEN** it names 01:00 and 01:30 at -04:00, and again at -05:00

#### Scenario: A schedule of every hour on the day of a skip

- **WHEN** the schedule `15 * * * *` is read in America/New_York on
  2026-03-08
- **THEN** after 01:15 it names 03:15, and not 03:00

#### Scenario: A weekday whose time the clock skips

- **WHEN** a thing scheduled `30 23 * * SAT` in America/Nuuk last ran at
  2026-03-21T23:30-02:00 and now is 2026-03-29T00:00-01:00, a Sunday, the
  first minute after the skip from Saturday 23:00
- **THEN** cadence says due

### Requirement: The pack holds cadence's cases

The conformance pack SHALL hold cases of cadence's shape (C.7), one
folder each at `pack/cadence/<case>/case.toml`, as every case of the
pack lies: each a schedule, a last run or none, a now with the zone it
is read in, and whether the thing is due, citing the clauses it
exercises (67). Every case SHALL be answered by cadence as it says, and
the pack SHALL hold a case citing 59 and a case citing 60.

#### Scenario: Every case is answered as it says

- **WHEN** each cadence case of the pack is given to cadence
- **THEN** cadence says due for every case that says due, and not due
  for every case that says not due

#### Scenario: The two clauses are cited

- **WHEN** the cadence cases of the pack are read
- **THEN** at least one cites 59 and at least one cites 60

#### Scenario: A case that never ran

- **WHEN** a cadence case gives no last run
- **THEN** it is read as a thing that has never run, and cadence says
  due

#### Scenario: A case of the wrong shape

- **WHEN** a cadence case names `last-run` in place of `last_run`, or
  gives `now` as `2026-11-03T09:20:00-05:00` with no zone, or cites no
  clause
- **THEN** the case fails, naming its case and the field

#### Scenario: One folder per case

- **WHEN** the cadence cases of the pack are listed
- **THEN** each is a folder under `pack/cadence/` holding its
  `case.toml`, and no case is a file of its own there

### Requirement: A cadence case of the wrong shape fails naming its case

A cadence case that leaves out a field of cadence's shape (C.7), names
one the shape does not hold, or gives a now with no zone SHALL fail
naming its case.

#### Scenario: A case of the wrong shape

- **WHEN** a cadence case names `last-run` in place of `last_run`, or
  gives `now` as `2026-11-03T09:20:00-05:00` with no zone, or cites no
  clause
- **THEN** the case fails, naming its case and the field

### Requirement: A schedule gives the first time it names after an instant

A schedule SHALL give the first time it names strictly after an instant, read in the time zone given, or none where it names no later time, so a rule's item is named for its window's close (129; C.5, C.9; core.33).

#### Scenario: The first time after an instant

- **WHEN** the schedule `*/30 * * * *` is asked, in UTC, for the first time after 2026-11-12T10:05:00Z
- **THEN** it gives 2026-11-12T10:30:00Z

#### Scenario: An instant on a named time

- **WHEN** the schedule `*/30 * * * *` is asked, in UTC, for the first time after 2026-11-12T10:30:00Z
- **THEN** it gives 2026-11-12T11:00:00Z

#### Scenario: A schedule that names no later time

- **WHEN** the schedule `0 0 30 2 *` is asked for the first time after 2026-11-12T10:05:00Z
- **THEN** it gives none
