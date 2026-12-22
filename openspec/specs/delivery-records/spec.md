# delivery-records Specification

## Purpose
The four records of a delivery, `weir-delivery/1`, `weir-handover/1`,
`weir-confirmation/1` and `weir-known/1`: their fields, their recutils
and JSON spellings, and each read back as written (100, 104, C.8).

## Requirements

### Requirement: A delivery's records are the four of C.8

`weir-delivery` SHALL define four events, each the arguments of one event of its tool's store, naming its format and major, and none holding a number (`a-deliverys-records-name-four-formats`):

- `weir-delivery/3`: `key`, a `reader` for each reader in the order given, `message`, `recorded_at`, `expires_at`;
- `weir-handover/1`: `key`, `reader`, `by`, `at`;
- `weir-confirmation/3`: `key`, `reader`, `at`;
- `weir-known/1`: `reader`, `known_at`.

#### Scenario: Each record names its format
- **WHEN** a delivery, a handover, a confirmation and a known name are made
- **THEN** their formats are `weir-delivery/3`, `weir-handover/1`, `weir-confirmation/3` and `weir-known/1`

#### Scenario: A delivery's event holds no number
- **WHEN** a delivery for `planner` under `place/7f3a/end/2` is spelled in JSON
- **THEN** its object holds `format`, `key`, `readers`, `message`, `recorded_at` and `expires_at`, and no `number`

### Requirement: A key, a reader and a way are each one line

A key, a reader and a way (`by`) SHALL each be one line of text, never empty and never beginning or ending with a space or a tab. Any other SHALL be refused naming the field it was given for (C.8; core.47).

#### Scenario: A key holding a line break
- **WHEN** a key is given as `place/7f3a` followed by a line break and `end/2`
- **THEN** it is refused naming `key`, the reason saying a key is one line

#### Scenario: A reader with a space at its end
- **WHEN** a reader is given as `planner ` with a space at its end
- **THEN** it is refused naming `reader`

### Requirement: A message keeps its lines

A message SHALL be text of one or more lines, never empty, kept as given (100; C.8).

#### Scenario: A message of several lines
- **WHEN** a delivery's message holds three lines, the second empty
- **THEN** the delivery's record holds the three lines as given

### Requirement: A time is RFC 3339, kept as written

A time SHALL be RFC 3339 with its offset, kept as written, and any other text SHALL be refused naming the field (C.8; core.14).

#### Scenario: A time with no offset
- **WHEN** a confirmation's `at` is given as `2026-11-08T10:40:12`
- **THEN** it is refused naming `at`

### Requirement: The records are spelled in recutils

`weir-delivery` SHALL spell events as recutils text in the order given, `format` first and then each field in the order its format names them, one `reader` field per reader of a delivery. It SHALL read the same text back into the same events, and the text it writes SHALL pass `recfix` (`records-are-recutils-at-rest-and-json-in-flight`).

#### Scenario: Four records spelled and read back
- **WHEN** a delivery for two readers, a handover, a confirmation and a known name are spelled in recutils and read back
- **THEN** the four read back equal to those spelled, in order, and the text passes `recfix`

### Requirement: A record out of its format is refused

Reading recutils text SHALL refuse a record whose `format` the crate does not read, one lacking a field its format names, and one holding a field its format does not name, each naming the field (`every-record-names-its-format-and-major`).

#### Scenario: A record of a format the crate does not read
- **WHEN** recutils text holds a record whose `format` is `weir-delivery/4`
- **THEN** reading it is refused, naming `format` and the format

#### Scenario: A field the format does not name
- **WHEN** a `weir-confirmation/3` record holds a field `note`
- **THEN** reading it is refused, naming `note`

#### Scenario: A delivery of the current major with no number
- **WHEN** a `weir-delivery/3` record holds no `number` field
- **THEN** it reads as a delivery, holding no number

#### Scenario: A delivery that holds a number
- **WHEN** a `weir-delivery/3` record holds a field `number`
- **THEN** reading it is refused, naming `number`

#### Scenario: A record of an earlier major
- **WHEN** recutils text holds a record whose `format` is `weir-delivery/2` or `weir-confirmation/1`
- **THEN** reading it is refused, naming `format` and the format

### Requirement: A delivery's expiry is its recorded time and its span

A delivery's `expires_at` SHALL be its `recorded_at` and the span its deliverer gave, in `recorded_at`'s offset. A span SHALL be a whole number of seconds, at least one (104; C.8; core.49).

#### Scenario: A week's span
- **WHEN** a delivery is recorded at `2026-11-08T10:02:00-05:00` with a span of 604800 seconds
- **THEN** its `expires_at` is `2026-11-15T10:02:00-05:00`

### Requirement: The records are spelled in JSON lines

`weir-delivery` SHALL spell each event as one JSON object on one line, the event's arguments in its tool's store: `format` first and its fields in the order its format names them, a delivery's readers as a list `readers`. It SHALL read each line back into the same event, and SHALL refuse a field missing or one the format does not name, naming it (`weir-delivery-alone-spells-a-deliverys-records`).

#### Scenario: C.8's example read
- **WHEN** the four JSON lines of C.8's example are read in the current majors: a `weir-delivery/3` for `planner`, its handover by `notice`, a `weir-confirmation/3` by `planner` of its key, and the name `planner` known
- **THEN** they read as those four events, and spell back as the same four lines

#### Scenario: A log of the current majors read
- **WHEN** a store's events for one delivery to `planner` and `reviewer` are read as JSON lines: the delivery, a handover to each, and a confirmation by each of its key
- **THEN** they read as those five events in order, and spell back as the same five lines

#### Scenario: A delivery with its readers left out
- **WHEN** a `weir-delivery/3` line has no `readers`
- **THEN** it is refused naming `readers`

### Requirement: Each event has its name in its tool's store

`weir-delivery` SHALL give each event's name in its tool's store: `Delivery`, `Handover`, `Confirmation` and `Known`. A tool's store version `N` SHALL hold each as `v<N>.<Name>`, with the event's JSON object as its arguments (`weir-delivery-alone-spells-a-deliverys-records`).

#### Scenario: The four names
- **WHEN** a delivery, a handover, a confirmation and a known name are made
- **THEN** their names are `Delivery`, `Handover`, `Confirmation` and `Known`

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
