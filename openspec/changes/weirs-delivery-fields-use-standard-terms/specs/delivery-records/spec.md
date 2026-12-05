## MODIFIED Requirements

### Requirement: A delivery's records are the four of C.8

`weir-delivery` SHALL define four records, each naming its format and major (`a-deliverys-records-name-four-formats`):

- `weir-delivery/2`: `key`, `sequence`, a `reader` for each reader in the order given, `message`, `recorded_at`, `expires_at`;
- `weir-handover/1`: `key`, `reader`, `by`, `at`;
- `weir-confirmation/2`: `key`, `sequence`, `reader`, `at`;
- `weir-known/1`: `reader`, `known_at`.

#### Scenario: Each record names its format
- **WHEN** a delivery, a dispatch, a confirmation and a known name are made
- **THEN** their formats are `weir-delivery/2`, `weir-handover/1`, `weir-confirmation/2` and `weir-known/1`

### Requirement: The records are spelled in recutils

`weir-delivery` SHALL spell records as recutils text in the order given, `format` first and then each field in the order its format names them, one `reader` field per reader of a delivery. It SHALL read the same text back into the same records, and the text it writes SHALL pass `recfix` (`records-are-recutils-at-rest-and-json-in-flight`).

#### Scenario: Four records spelled and read back
- **WHEN** a delivery numbered 3 for two readers, a dispatch, a confirmation and a known name are spelled in recutils and read back
- **THEN** the four records read back equal to those spelled, in order, the delivery's `sequence` field directly after its `key`, and the text passes `recfix`

## REMOVED Requirements

### Requirement: A record out of its format is refused

**Reason**: Its words and its scenarios' names take the terms of message logs (`weirs-delivery-form-uses-the-terms-of-message-logs`), as "A record out of its format is refused, naming its field" does, which takes its place.

**Migration**: A caller of `owed`, `hand`, `past` or `let_go` calls `pending`, `dispatch`, `read_after` or `trim`; a record's `number` is its `sequence`.

### Requirement: The records are spelled in JSON

**Reason**: Its words and its scenarios' names take the terms of message logs (`weirs-delivery-form-uses-the-terms-of-message-logs`), as "The records are spelled in JSON lines" does, which takes its place.

**Migration**: A caller of `owed`, `hand`, `past` or `let_go` calls `pending`, `dispatch`, `read_after` or `trim`; a record's `number` is its `sequence`.

### Requirement: A number is a whole number from one

**Reason**: Its words and its scenarios' names take the terms of message logs (`weirs-delivery-form-uses-the-terms-of-message-logs`), as "A sequence number is a whole number from one" does, which takes its place.

**Migration**: A caller of `owed`, `hand`, `past` or `let_go` calls `pending`, `dispatch`, `read_after` or `trim`; a record's `number` is its `sequence`.

## ADDED Requirements

### Requirement: A record out of its format is refused, naming its field

Reading recutils text SHALL refuse a record whose `format` the crate does not read, one lacking a field its format names, and one holding a field its format does not name, each naming the field (`every-record-names-its-format-and-major`).

#### Scenario: A record of a format the crate does not read
- **WHEN** recutils text holds a record whose `format` is `weir-delivery/3`
- **THEN** reading it is refused, naming `format` and the format

#### Scenario: A field the format does not name
- **WHEN** a `weir-confirmation/2` record holds a field `note`
- **THEN** reading it is refused, naming `note`

#### Scenario: A delivery of the current major with no sequence number
- **WHEN** a `weir-delivery/2` record holds no `sequence` field
- **THEN** reading it is refused, naming `sequence`

### Requirement: The records are spelled in JSON lines

`weir-delivery` SHALL spell each record as one JSON object on one line, `format` first and its fields in the order its format names them, a delivery's readers as a list `readers` and a `sequence` as a JSON integer. It SHALL read each line back into the same record, and SHALL refuse a field missing or one the format does not name, naming it (`weir-delivery-alone-spells-a-deliverys-records`).

#### Scenario: C.8's example read
- **WHEN** the four JSON lines of C.8's example are read: a `weir-delivery/1` for `planner`, its dispatch by `notice`, its `weir-confirmation/1` and the name `planner` known
- **THEN** they read as those four records, each in the major it names, and spell back as the same four lines

#### Scenario: A log of the current majors read
- **WHEN** four lines are read: a `weir-delivery/2` numbered 1 for `planner`, its dispatch by `notice`, a `weir-confirmation/2` by `planner` holding its key and the sequence number 1, and the name `planner` known
- **THEN** they read as those four records, and spell back as the same four lines

#### Scenario: A delivery with its readers left out
- **WHEN** a `weir-delivery/2` line has no `readers`
- **THEN** it is refused naming `readers`

### Requirement: A sequence number is a whole number from one

A `sequence` SHALL be a whole number of at least one: in recutils, decimal digits with no sign and no leading zero; in JSON, an integer. Any other SHALL be refused naming `sequence`.

#### Scenario: A sequence number of nought
- **WHEN** a `weir-delivery/2` record's `sequence` is given as `0` in recutils
- **THEN** reading it is refused, naming `sequence`

#### Scenario: A sequence number written as a JSON string
- **WHEN** a `weir-confirmation/2` line gives its `sequence` as the string `"4"`
- **THEN** reading it is refused, naming `sequence`
