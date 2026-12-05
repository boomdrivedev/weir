## MODIFIED Requirements

### Requirement: A delivery case names one thing that must come of its call

A delivery case SHALL name exactly one of: `added.rec`, the records added in order; the key held, for `record`; the reader's position by its `sequence` and key, for `dispatch` and `confirm`; the refusal, by its field and a phrase of its reason; for `pending`, each reader's deliveries by key, expired or not, their dispatches' ways, whether the name is known, and the keys complete; for `read_after`, the keys and the last sequence number; or, for `trim`, `kept.rec`, the records that stay.

#### Scenario: A case that expects both records and a refusal
- **WHEN** a delivery case holds `added.rec` and a refusal
- **THEN** reading it fails, naming the case

#### Scenario: A case that expects what its call never gives
- **WHEN** a delivery case calls `pending` and holds `kept.rec`
- **THEN** reading it fails, naming the case and `pending`

### Requirement: The delivery cases hold A.14

The pack SHALL hold delivery cases exercising a delivery recorded, numbered and refused, a sequence number after a trim, a key held, a confirmation taken, at the position and refused, a later key passing the earlier, a dispatch with and without a confirmation and at the position, an expired delivery shown and confirmed, the sequence order, a name known and not, a delivery complete and not, a read after a position, a trim and its refusal, and an earlier log, citing every clause of 100 to 107.

#### Scenario: The cases named
- **WHEN** the delivery cases of the pack are read
- **THEN** a case of each thing this requirement names is among them, each reads, and every clause of 100 to 107 is cited by one

#### Scenario: Every case through weir's crate
- **WHEN** weir-pack's tests run every delivery case through a store holding its records as a list
- **THEN** every case passes, among them `deliveries-numbered-in-order`, `a-sequence-number-after-a-trim`, `a-later-key-passes-the-earlier`, `a-confirmation-at-the-position`, `dispatch-at-the-position`, `read-after-a-position`, `a-trim-keeps-each-position`, `a-trim-of-a-delivery-not-complete` and `an-earlier-log-loses-nothing-pending`

## REMOVED Requirements

### Requirement: A delivery case holds a store's starting records and one call

**Reason**: Its words and its scenarios' names take the terms of message logs (`weirs-delivery-form-uses-the-terms-of-message-logs`), as "A delivery case holds one call and a store's starting records" does, which takes its place.

**Migration**: A caller of `owed`, `hand`, `past` or `let_go` calls `pending`, `dispatch`, `read_after` or `trim`; a record's `number` is its `sequence`.

## ADDED Requirements

### Requirement: A delivery case holds one call and a store's starting records

A delivery case SHALL hold, in its folder under `pack/delivery/`, `case.toml` naming its clauses in `satisfies` and one call of `record`, `dispatch`, `confirm`, `pending`, `read_after` or `trim` with its arguments, and `start.rec`, the store's starting records in recutils, of any major `weir-delivery` reads, which may be absent. A field the case format does not name SHALL fail the case's read, naming the case and the field.

#### Scenario: A misspelt call
- **WHEN** a delivery case names `[call.confrim]`
- **THEN** reading it fails, naming the case and `confrim`

#### Scenario: A case that calls read_after
- **WHEN** a delivery case names `[call.read_after]` with `after = 1` and `reader = "planner"`
- **THEN** it reads as a call of `read_after` after 1 for `planner`
