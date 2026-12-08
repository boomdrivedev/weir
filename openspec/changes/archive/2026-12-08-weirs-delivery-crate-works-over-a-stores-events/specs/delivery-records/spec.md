## MODIFIED Requirements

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

## ADDED Requirements

### Requirement: Each event has its name in its tool's store

`weir-delivery` SHALL give each event's name in its tool's store: `Delivery`, `Handover`, `Confirmation` and `Known`. A tool's store version `N` SHALL hold each as `v<N>.<Name>`, with the event's JSON object as its arguments (`weir-delivery-alone-spells-a-deliverys-records`).

#### Scenario: The four names
- **WHEN** a delivery, a handover, a confirmation and a known name are made
- **THEN** their names are `Delivery`, `Handover`, `Confirmation` and `Known`

## REMOVED Requirements

### Requirement: A number is a whole number from one
**Reason**: No event holds a number. A delivery's number is its event's place in its store's settled order, which the store gives with the event (`a-deliverys-records-name-four-formats`).
**Migration**: A caller passes each event with the number its store gives it, and every call refuses a number of 0 or one that does not rise (delivery-calls).

### Requirement: The earlier majors are read and spelled back as written
**Reason**: No tool reads a delivery log of an earlier form, and weir reads no earlier major of the form's records (`flumes-and-sluices-inboxes-share-one-delivery-form-and-one-crate-in-weir`).
**Migration**: A breaking release of a deliverer starts with no state, and its store holds the current majors alone.
