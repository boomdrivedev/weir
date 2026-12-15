## MODIFIED Requirements

### Requirement: An offer carries a key, a source and an event time

An offer SHALL be read only when it holds `key`, `source` and `event_at`, the event time in RFC 3339 with its offset; `title`, `url`, `raw`, `excerpt`, `facts`, `soaks` and `wait` are optional, `facts` an object of the facts its source states, each spelled as C.9 spells it, and a field the contract does not name SHALL be ignored (2, 5, 13; C.1, C.9; core.6). The event time SHALL be kept as offered.

#### Scenario: A missing required field refuses the offer
- **WHEN** an offer holds a key and a source but no `event_at`
- **THEN** it is refused, naming `event_at` as missing

#### Scenario: An event time without its offset refuses the offer
- **WHEN** an offer's `event_at` is `2026-10-10T14:02:11`
- **THEN** it is refused, naming `event_at` as not an RFC 3339 time with an offset

#### Scenario: The event time is kept as offered
- **WHEN** an offer's `event_at` is `2026-10-10T16:02:11+02:00`
- **THEN** the offer read holds `2026-10-10T16:02:11+02:00`, unchanged

#### Scenario: An offer's facts are read
- **WHEN** an offer's `facts` is `{"level": "patch", "attendee": ["dana@acme.com"]}`
- **THEN** the offer read holds the stated facts `attendee` and `level` with those values

#### Scenario: An offer stating a fact C.9 does not spell
- **WHEN** an offer's `facts` is `{"says": "request"}`
- **THEN** it is refused, naming `facts.says` and the offer's key

## ADDED Requirements

### Requirement: An offer's soaks name each installation and its soak's start

An offer's `soaks` SHALL be an object whose each key is an installation's name, a text that is not empty, and whose each value is the start of that installation's soak of the version, an RFC 3339 date-time with its offset. A `soaks` that is not such an object, or names an installation with no name, SHALL refuse the offer naming `soaks`, and a start that is no such time naming `soaks.<installation>` (a-soak-names-an-installation-and-a-duration-in-timber-and-weir).

#### Scenario: An offer's soaks are read
- **WHEN** an offer's `soaks` is `{"production": "2026-12-14T09:00:00Z", "staging east": "2026-12-13T04:00:00-05:00"}`
- **THEN** the offer read holds the soak of `production` from 2026-12-14T09:00:00Z and of `staging east` from 2026-12-13T09:00:00Z

#### Scenario: An offer's soaks out of their form
- **WHEN** an offer's `soaks` is `["production"]`, `{"": "2026-12-14T09:00:00Z"}`, `{"production": "2026-12-14T09:00:00"}`, `{"production": "2026-12-14"}` or `{"production": 1765702800}`
- **THEN** each offer is refused with its key, naming `soaks`, `soaks`, `soaks.production`, `soaks.production` and `soaks.production`, in that order

### Requirement: An offer names the wait it answers

An offer's `wait` SHALL be an object of `rule`, a rule's name as a policy spells it, and `signal`, the signal that waits, `<key>#<n>`, its key by the key rule and `<n>` a whole number from 1. A `wait` that is not an object SHALL refuse the offer naming `wait`, and a missing or misspelled part naming `wait.rule` or `wait.signal`. An offer that names a wait and holds an own excerpt SHALL be refused naming `excerpt` (a-rules-soak-waits-as-a-row-in-millpond).

#### Scenario: An offer's wait is read
- **WHEN** an offer's `wait` is `{"rule": "after-production", "signal": "release/x/1.4.1#1"}`
- **THEN** the offer read answers the wait of the signal `release/x/1.4.1#1` on the rule `after-production`

#### Scenario: An offer's wait out of its form
- **WHEN** an offer's `wait` is `"after-production"`, `{"signal": "release/x/1.4.1#1"}`, `{"rule": "After_Production", "signal": "release/x/1.4.1#1"}`, `{"rule": "after-production", "signal": "release/x/1.4.1"}`, `{"rule": "after-production", "signal": "release/x/1.4.1#0"}` or `{"rule": "after-production", "signal": "moves/x#1"}`
- **THEN** each offer is refused with its key, naming `wait`, `wait.rule`, `wait.rule`, `wait.signal`, `wait.signal` and `wait.signal`, in that order

#### Scenario: An offer that answers a wait with an own excerpt
- **WHEN** an offer names a wait and holds an own excerpt
- **THEN** it is refused with its key, naming `excerpt`
