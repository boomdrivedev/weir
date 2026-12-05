# delivery-cases Specification

## Purpose
The pack's delivery cases, their format, and the run that holds weir's
crate and any deliverer's store to them (65, 87, 112, 113, C.7).

## Requirements

### Requirement: A delivery case names one thing that must come of its call

A delivery case SHALL name exactly one of: `added.rec`, the records added in order; the key held, for `record`; the reader's position by its `sequence` and key, for `dispatch` and `confirm`; the refusal, by its field and a phrase of its reason; for `pending`, each reader's deliveries by key, expired or not, their dispatches' ways, whether the name is known, and the keys complete; for `read_after`, the keys and the last sequence number; or, for `trim`, `kept.rec`, the records that stay.

#### Scenario: A case that expects both records and a refusal
- **WHEN** a delivery case holds `added.rec` and a refusal
- **THEN** reading it fails, naming the case

#### Scenario: A case that expects what its call never gives
- **WHEN** a delivery case calls `pending` and holds `kept.rec`
- **THEN** reading it fails, naming the case and `pending`

### Requirement: The pack runs a delivery case through a store its caller hands it

`weir-pack` SHALL run a delivery case through an empty store its caller hands it, as C.7 says: add the starting records, read them back, make the call with `weir-delivery` over what it read, add what the call returns, and read the store back. It SHALL compare the store with the starting records followed by `added.rec`, record by record, or the answer with the case's, naming each difference (65, 87, 112, 113; core.52).

#### Scenario: The cases through a store of each spelling
- **WHEN** weir-pack's tests run every delivery case through a store holding its records as a list, one holding them as recutils text, and one holding them as JSON lines
- **THEN** every case passes through each store

### Requirement: The pack fails a store that does not read back what it added

The run SHALL name, for each case a store fails, every record it added and did not read back as written, and every record it read back that the case does not expect. It SHALL run every delivery case of a pack, each through a fresh store its caller makes, so a deliverer runs it over its own store (87, 113; S25; core.35).

#### Scenario: A store that drops expired deliveries (S25)
- **WHEN** weir-pack's tests run the delivery cases through a store that leaves out of its reads every delivery whose `expires_at` is before `2026-11-10T00:00:00Z`
- **THEN** the run fails `an-expired-delivery-is-shown`, naming the `weir-delivery/1` record it did not read back

#### Scenario: A store that loses known names
- **WHEN** weir-pack's tests run the delivery cases through a store that adds no `weir-known/1` record
- **THEN** the run fails `a-name-stays-known`, naming the `weir-known/1` record it did not read back

### Requirement: The delivery cases hold A.14

The pack SHALL hold delivery cases exercising a delivery recorded, numbered and refused, a sequence number after a trim, a key held, a confirmation taken, at the position and refused, a later key passing the earlier, a dispatch with and without a confirmation and at the position, an expired delivery shown and confirmed, the sequence order, a name known and not, a delivery complete and not, a read after a position, a trim and its refusal, and an earlier log, citing every clause of 100 to 107.

#### Scenario: The cases named
- **WHEN** the delivery cases of the pack are read
- **THEN** a case of each thing this requirement names is among them, each reads, and every clause of 100 to 107 is cited by one

#### Scenario: Every case through weir's crate
- **WHEN** weir-pack's tests run every delivery case through a store holding its records as a list
- **THEN** every case passes, among them `deliveries-numbered-in-order`, `a-sequence-number-after-a-trim`, `a-later-key-passes-the-earlier`, `a-confirmation-at-the-position`, `dispatch-at-the-position`, `read-after-a-position`, `a-trim-keeps-each-position`, `a-trim-of-a-delivery-not-complete` and `an-earlier-log-loses-nothing-pending`

### Requirement: The delivery cases run from fixed inputs alone

Every delivery case SHALL run from its own files alone, its times written in it, with no clock, no network and no source, and SHALL give the same verdict on every machine (68; core.35).

#### Scenario: A case read from its folder
- **WHEN** a delivery case is run
- **THEN** it reads only the files of its folder, and every time it uses is one the case writes

### Requirement: A delivery case holds one call and a store's starting records

A delivery case SHALL hold, in its folder under `pack/delivery/`, `case.toml` naming its clauses in `satisfies` and one call of `record`, `dispatch`, `confirm`, `pending`, `read_after` or `trim` with its arguments, and `start.rec`, the store's starting records in recutils, of any major `weir-delivery` reads, which may be absent. A field the case format does not name SHALL fail the case's read, naming the case and the field.

#### Scenario: A misspelt call
- **WHEN** a delivery case names `[call.confrim]`
- **THEN** reading it fails, naming the case and `confrim`

#### Scenario: A case that calls read_after
- **WHEN** a delivery case names `[call.read_after]` with `after = 1` and `reader = "planner"`
- **THEN** it reads as a call of `read_after` after 1 for `planner`
