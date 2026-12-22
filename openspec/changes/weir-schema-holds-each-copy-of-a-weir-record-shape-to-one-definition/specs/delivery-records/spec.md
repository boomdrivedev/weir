# Spec Delta

## ADDED Requirements

### Requirement: Each record has one definition in JSON Schema

`weir-delivery` SHALL give one definition of each of its four records, closed JSON Schema of draft 2020-12 with no reference. It names the fields that the record's format names, each required, and fixes `format` by `const`. A key, a reader and a way are each one line, a message is never empty, a time is a `date-time`, and a delivery has one reader or more (`each-stores-copy-of-a-weir-record-shape-is-held-to-weirs-one-definition`).

#### Scenario: The definition of a delivery
- **WHEN** the definition of `weir-delivery/3` is read
- **THEN** it names `format`, `key`, `readers`, `message`, `recorded_at` and `expires_at`, each required and no other, and gives `message` `minLength` 1 and no `maxLength`

#### Scenario: Each definition names its format
- **WHEN** the four definitions are read
- **THEN** their `format` properties fix `weir-delivery/3`, `weir-handover/1`, `weir-confirmation/3` and `weir-known/1` by `const`, and each names the fields that its format names in JSON

#### Scenario: A store can hold each definition
- **WHEN** each definition is given as an event's file of a store's schema, with a permission
- **THEN** weir reads the schema

### Requirement: The records' reads agree with their definitions

Each event that `weir-delivery` spells in JSON SHALL pass the definition of its format. A key, a reader or a way that `weir-delivery` refuses, a message or a time that it refuses, and a delivery for no reader SHALL fail the definition at the field's place, and each that it reads SHALL pass it. A reader named twice, and a leap second on a day that ends no month, SHALL each be refused by `weir-delivery` alone (`weir-delivery-alone-spells-a-deliverys-records`).

#### Scenario: Each record spelled passes its definition
- **WHEN** a delivery for `planner` and `reviewer`, a handover, a confirmation and a known name are spelled in JSON
- **THEN** each passes the definition of its format

#### Scenario: One line in both
- **WHEN** any text is read as a key, a reader or a way
- **THEN** `weir-delivery` reads it exactly where the definition's field accepts it

#### Scenario: A time with no offset in both
- **WHEN** a confirmation's `at` is `2026-11-08T10:40:12`
- **THEN** `weir-delivery` refuses it, and the definition of `weir-confirmation/3` refuses the confirmation at `/at`

#### Scenario: A time with a space for its T in both
- **WHEN** a confirmation's `at` is `2026-11-08 10:40:12Z`
- **THEN** `weir-delivery` refuses it, and the definition of `weir-confirmation/3` refuses the confirmation at `/at`

#### Scenario: A leap second on no month's last day
- **WHEN** a confirmation's `at` is `2026-11-08T23:59:60Z`
- **THEN** `weir-delivery` refuses it, and the definition of `weir-confirmation/3` passes the confirmation

#### Scenario: An empty message in both
- **WHEN** a delivery's `message` is empty
- **THEN** `weir-delivery` refuses it, and the definition of `weir-delivery/3` refuses the delivery at `/message`

#### Scenario: A delivery for no reader in both
- **WHEN** a delivery's `readers` is an empty list
- **THEN** `weir-delivery` refuses it, and the definition of `weir-delivery/3` refuses the delivery at `/readers`
