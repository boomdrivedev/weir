## MODIFIED Requirements

### Requirement: A delivery's records are the four of C.8

`weir-delivery` SHALL define four records, each naming its format and major (`a-deliverys-records-name-four-formats`):

- `weir-delivery/2`: `key`, `number`, a `reader` for each reader in the order given, `message`, `recorded_at`, `expires_at`;
- `weir-handover/1`: `key`, `reader`, `by`, `at`;
- `weir-confirmation/2`: `key`, `number`, `reader`, `at`;
- `weir-known/1`: `reader`, `known_at`.

#### Scenario: Each record names its format
- **WHEN** a delivery, a handover record, a confirmation and a known name are made
- **THEN** their formats are `weir-delivery/2`, `weir-handover/1`, `weir-confirmation/2` and `weir-known/1`

### Requirement: The records are spelled in recutils

`weir-delivery` SHALL spell records as recutils text in the order given, `format` first and then each field in the order its format names them, one `reader` field per reader of a delivery. It SHALL read the same text back into the same records, and the text it writes SHALL pass `recfix` (`records-are-recutils-at-rest-and-json-in-flight`).

#### Scenario: Four records spelled and read back
- **WHEN** a delivery numbered 3 for two readers, a handover record, a confirmation and a known name are spelled in recutils and read back
- **THEN** the four records read back equal to those spelled, in order, the delivery's `number` field directly after its `key`, and the text passes `recfix`

## REMOVED Requirements

### Requirement: The records are spelled in JSON

**Reason**: Its words and its scenarios' names take the words of `weirs-delivery-form-uses-the-terms-of-message-logs`, as "The records are spelled in JSON lines" does, which takes its place.

**Migration**: A caller of `owed`, `hand`, `past` or `let_go` calls `pending`, `deliver`, `read_after` or `prune`.

## ADDED Requirements

### Requirement: The records are spelled in JSON lines

`weir-delivery` SHALL spell each record as one JSON object on one line, `format` first and its fields in the order its format names them, a delivery's readers as a list `readers` and a `number` as a JSON integer. It SHALL read each line back into the same record, and SHALL refuse a field missing or one the format does not name, naming it (`weir-delivery-alone-spells-a-deliverys-records`).

#### Scenario: C.8's example read
- **WHEN** the four JSON lines of C.8's example are read: a `weir-delivery/1` for `planner`, its handover record by `notice`, its `weir-confirmation/1` and the name `planner` known
- **THEN** they read as those four records, each in the major it names, and spell back as the same four lines

#### Scenario: A log of the current majors read
- **WHEN** four lines are read: a `weir-delivery/2` numbered 1 for `planner`, its handover record by `notice`, a `weir-confirmation/2` by `planner` holding its key and the number 1, and the name `planner` known
- **THEN** they read as those four records, and spell back as the same four lines

#### Scenario: A delivery with its readers left out
- **WHEN** a `weir-delivery/2` line has no `readers`
- **THEN** it is refused naming `readers`
