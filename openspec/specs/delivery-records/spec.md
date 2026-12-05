# delivery-records Specification

## Purpose
The four records of a delivery, `weir-delivery/1`, `weir-handover/1`,
`weir-confirmation/1` and `weir-known/1`: their fields, their recutils
and JSON spellings, and each read back as written (100, 104, C.8).

## Requirements

### Requirement: A delivery's records are the four of C.8

`weir-delivery` SHALL define four records, each naming its format and major (`a-deliverys-records-name-four-formats`):

- `weir-delivery/2`: `key`, `sequence`, a `reader` for each reader in the order given, `message`, `recorded_at`, `expires_at`;
- `weir-handover/1`: `key`, `reader`, `by`, `at`;
- `weir-confirmation/2`: `key`, `sequence`, `reader`, `at`;
- `weir-known/1`: `reader`, `known_at`.

#### Scenario: Each record names its format
- **WHEN** a delivery, a dispatch, a confirmation and a known name are made
- **THEN** their formats are `weir-delivery/2`, `weir-handover/1`, `weir-confirmation/2` and `weir-known/1`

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

`weir-delivery` SHALL spell records as recutils text in the order given, `format` first and then each field in the order its format names them, one `reader` field per reader of a delivery. It SHALL read the same text back into the same records, and the text it writes SHALL pass `recfix` (`records-are-recutils-at-rest-and-json-in-flight`).

#### Scenario: Four records spelled and read back
- **WHEN** a delivery numbered 3 for two readers, a dispatch, a confirmation and a known name are spelled in recutils and read back
- **THEN** the four records read back equal to those spelled, in order, the delivery's `sequence` field directly after its `key`, and the text passes `recfix`

### Requirement: A delivery's expiry is its recorded time and its span

A delivery's `expires_at` SHALL be its `recorded_at` and the span its deliverer gave, in `recorded_at`'s offset. A span SHALL be a whole number of seconds, at least one (104; C.8; core.49).

#### Scenario: A week's span
- **WHEN** a delivery is recorded at `2026-11-08T10:02:00-05:00` with a span of 604800 seconds
- **THEN** its `expires_at` is `2026-11-15T10:02:00-05:00`

### Requirement: The earlier majors are read and spelled back as written

`weir-delivery` SHALL read a `weir-delivery/1` record, with `key`, a reader for each reader, `message`, `recorded_at` and `expires_at`, and a `weir-confirmation/1` record, with `key`, `reader` and `at`, in both spellings, and SHALL spell each back as written, in its own major (`every-record-names-its-format-and-major`).

#### Scenario: An earlier delivery spelled in recutils
- **WHEN** a `weir-delivery/1` record for two readers and a `weir-confirmation/1` record are spelled in recutils and read back
- **THEN** both read back equal to those spelled, each naming its earlier major, and the text passes `recfix`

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
