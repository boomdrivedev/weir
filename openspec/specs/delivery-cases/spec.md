# delivery-cases Specification

## Purpose
The pack's delivery cases, their format, and the run that holds weir's
crate and any deliverer's store to them (65, 87, 112, 113, C.7).

## Requirements

### Requirement: A delivery case names one thing that must come of its call

A delivery case SHALL name exactly one of: `added.rec`, the events added in order; the key held, for `record`; the reader's position by its number and key, for `deliver` and `confirm`; the refusal, by its field and a phrase of its reason; for `pending`, each reader's deliveries by key, expired or not, the ways of their handovers, whether the name is known, and the keys done; for `read_after`, the keys given and the last number; or, for `prune`, the keys it names.

#### Scenario: A case that expects both records and a refusal
- **WHEN** a delivery case holds `added.rec` and a refusal
- **THEN** reading it fails, naming the case

#### Scenario: A case that expects what its call never gives
- **WHEN** a delivery case calls `pending` and holds `[read_after]`
- **THEN** reading it fails, naming the case and `pending`

### Requirement: The pack runs a delivery case through a store its caller hands it

`weir-pack` SHALL run a delivery case through an empty store its caller hands it, as C.7 says: add the starting events, read them back, make the call with `weir-delivery` over what it read, add what the call returns, and read the store back. It SHALL compare the events read back with the starting events followed by `added.rec`, event by event, or the answer with the case's, naming each difference (65, 87, 112, 113; core.52).

#### Scenario: The cases through a store of each spelling
- **WHEN** weir-pack's tests run every delivery case through a store holding its events as a list, one holding them as recutils text, one holding them as JSON lines, and one whose numbers skip
- **THEN** every case passes through each store

### Requirement: The pack fails a store that does not read back what it added

The run SHALL name, for each case a store fails, every event it added and did not read back as written, every event it read back that the case does not expect, and a number that does not rise. It SHALL run every delivery case of a pack, each through a fresh store its caller makes, so a deliverer runs it over its own store (87, 113; S25; core.35).

#### Scenario: A store that drops expired deliveries (S25)
- **WHEN** weir-pack's tests run the delivery cases through a store that leaves out of its reads every delivery whose `expires_at` is before `2026-11-10T00:00:00Z`
- **THEN** the run fails `an-expired-delivery-is-shown`, naming the `weir-delivery/3` event it did not read back

#### Scenario: A store that loses known names
- **WHEN** weir-pack's tests run the delivery cases through a store that adds no `weir-known/1` event
- **THEN** the run fails `a-name-stays-known`, naming the `weir-known/1` event it did not read back

#### Scenario: A store whose numbers do not rise
- **WHEN** weir-pack's tests run the delivery cases through a store that numbers every event 1
- **THEN** the run fails each case whose store holds two events or more, naming `number`

### Requirement: The delivery cases hold A.14

The pack SHALL hold delivery cases exercising a delivery recorded and refused, a key held, a later delivery under a held key passed over, a confirmation taken, at the position and refused, a later key passing the earlier, a delivery to a reader with and without a confirmation and at the position, an expired delivery shown and confirmed, the store's order, a name known and not, a delivery done and not, a read after a position, and a prune and its refusal, citing every clause of 100 to 107.

#### Scenario: The cases named
- **WHEN** the delivery cases of the pack are read
- **THEN** a case of each thing this requirement names is among them, each reads, and every clause of 100 to 107 is cited by one

#### Scenario: Every case through weir's crate
- **WHEN** weir-pack's tests run every delivery case through a store holding its events as a list
- **THEN** every case passes, among them `pending-in-the-order-recorded`, `a-later-delivery-under-a-held-key-is-passed-over`, `a-later-key-passes-the-earlier`, `a-confirmation-at-the-position`, `deliver-at-the-position`, `read-after-a-position`, `a-prune-of-a-done-delivery` and `a-prune-of-a-delivery-not-done`

### Requirement: The delivery cases run from fixed inputs alone

Every delivery case SHALL run from its own files alone, its times written in it, with no clock, no network and no source, and SHALL give the same verdict on every machine (68; core.35).

#### Scenario: A case read from its folder
- **WHEN** a delivery case is run
- **THEN** it reads only the files of its folder, and every time it uses is one the case writes

### Requirement: A delivery case holds one call and a store's starting records

A delivery case SHALL hold, in its folder under `pack/delivery/`, `case.toml` naming its clauses in `satisfies` and one call of `record`, `deliver`, `confirm`, `pending`, `read_after` or `prune` with its arguments, and `start.rec`, the store's starting events in recutils, in the majors `weir-delivery` reads, with no number, which may be absent. A field the case format does not name SHALL fail the case's read, naming the case and the field.

#### Scenario: A misspelt call
- **WHEN** a delivery case names `[call.confrim]`
- **THEN** reading it fails, naming the case and `confrim`

#### Scenario: A case that calls read_after
- **WHEN** a delivery case names `[call.read_after]` with `after = 1` and `reader = "planner"`
- **THEN** it reads as a call of `read_after` after 1 for `planner`

### Requirement: A number in a case is a place in the store's order

A number a case writes SHALL be a place among the events its store holds, from 1, and 0 before every event. The run SHALL give the call the store's own number of the event at that place, and SHALL read each number of the answer back as the place of the event its store gave that number.

#### Scenario: A case through a store whose numbers skip
- **WHEN** `read-after-a-position` runs through a store that numbers its three events 10, 20 and 30
- **THEN** the run calls `read_after` after 10, reads the answer's last number 30 back as 3, and the case passes

### Requirement: A prune case names the deliveries its call names

A case that calls `prune` SHALL name, under `[prune]`, the keys of the deliveries that `prune` names, in number order, and the run SHALL compare them with `prune`'s answer, naming each difference.

#### Scenario: A prune case read
- **WHEN** a delivery case names `[call.prune]` with `keys = ["place/7f3a/end/5"]` and `[prune]` with the same keys
- **THEN** it reads as a call of `prune` that must name the delivery under `place/7f3a/end/5`
