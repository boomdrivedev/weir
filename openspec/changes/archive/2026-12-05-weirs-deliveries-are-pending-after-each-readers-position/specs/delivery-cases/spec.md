## MODIFIED Requirements

### Requirement: A delivery case holds a store's starting records and one call

A delivery case SHALL hold, in its folder under `pack/delivery/`, `case.toml` naming its clauses in `satisfies` and one call of `record`, `hand`, `confirm`, `owed`, `past` or `let_go` with its arguments, and `start.rec`, the store's starting records in recutils, of any major `weir-delivery` reads, which may be absent. A field the case format does not name SHALL fail the case's read, naming the case and the field.

#### Scenario: A misspelt call
- **WHEN** a delivery case names `[call.confrim]`
- **THEN** reading it fails, naming the case and `confrim`

#### Scenario: A case that calls past
- **WHEN** a delivery case names `[call.past]` with `after = 1` and `reader = "planner"`
- **THEN** it reads as a call of `past` after 1 for `planner`

### Requirement: A delivery case names one thing that must come of its call

A delivery case SHALL name exactly one of: `added.rec`, the records added in order; the key held, for `record`; the reader's position by its number and key, for `hand` and `confirm`; the refusal, by its field and a phrase of its reason; for `owed`, each reader's deliveries by key, owed or expired, their hand-overs' ways, whether the name is known, and the keys done; for `past`, the keys given and the last number; or, for `let_go`, `kept.rec`, the records that stay.

#### Scenario: A case that expects both records and a refusal
- **WHEN** a delivery case holds `added.rec` and a refusal
- **THEN** reading it fails, naming the case

#### Scenario: A case that expects what its call never gives
- **WHEN** a delivery case calls `owed` and holds `kept.rec`
- **THEN** reading it fails, naming the case and `owed`

### Requirement: The delivery cases hold A.14

The pack SHALL hold delivery cases exercising a delivery recorded, numbered and refused, a number after a let-go, a key held, a confirmation taken, at the position and refused, a later key passing the earlier, a hand-over with and without a confirmation and at the position, an expired delivery shown and confirmed, the number order, a name known and not, a delivery done and not, a read past a position, a let-go and its refusal, and an earlier feed, citing every clause of 100 to 107.

#### Scenario: The cases named
- **WHEN** the delivery cases of the pack are read
- **THEN** a case of each thing this requirement names is among them, each reads, and every clause of 100 to 107 is cited by one

#### Scenario: Every case through weir's crate
- **WHEN** weir-pack's tests run every delivery case through a store holding its records as a list
- **THEN** every case passes, among them `deliveries-numbered-in-order`, `a-number-after-a-let-go`, `a-later-key-passes-the-earlier`, `a-confirmation-at-the-position`, `a-hand-over-at-the-position`, `past-a-position`, `a-let-go-keeps-each-position`, `a-let-go-of-a-delivery-not-done` and `an-earlier-feed-loses-nothing-owed`
