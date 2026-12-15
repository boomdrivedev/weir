## RENAMED Requirements

- FROM: `### Requirement: A reader reads every earlier major and writes none it did not read`
- TO: `### Requirement: A reader reads the newest major alone and writes none it did not read`

## MODIFIED Requirements

### Requirement: Every record names its format and major

Every record SHALL name `format: weir-<record>/<major>` as its first field: `weir-capture/2`, `weir-signal/1`, `weir-move/1`, `weir-batch/1`, `weir-item/1` and `weir-send/1`, and a brief `weir-brief/1` on its first line (40; C.2; core.22). A record naming no format, or a format other than the one its place holds, SHALL be refused naming its path and record.

#### Scenario: A record with no format

- **WHEN** `moves.rec` holds a record with no `format` field
- **THEN** reading the inbox is refused, naming `inbox/moves/moves.rec` and the record's place in it

#### Scenario: A record of another format where it lies

- **WHEN** an item's `sends.rec` holds a record naming `weir-move/1`
- **THEN** reading the inbox is refused, naming the path and the format it holds

#### Scenario: Every record written names its format first

- **WHEN** any operation forms a write
- **THEN** every record in every `.rec` file it adds or appends names its format as its first field, and every brief it writes names `weir-brief/1` on its first line

### Requirement: A reader reads the newest major alone and writes none it did not read

A reader SHALL read the newest major of each format alone, the major the requirement above names, and SHALL refuse an inbox holding an earlier or a later major, naming the path and the format, so that it never writes into an inbox it could not read (`every-record-names-its-format-and-major`; 40; core.22). Every record the crate writes SHALL be in a major it reads back.

#### Scenario: An earlier major

- **WHEN** a `capture.rec` holds a record naming `weir-capture/1`
- **THEN** reading the inbox is refused, naming the path and `weir-capture/1` as an earlier major than the reader reads, which is 2, and no write can be formed on that tip

#### Scenario: A later major

- **WHEN** `moves.rec` holds a record naming `weir-move/2`
- **THEN** reading the inbox is refused, naming the path and `weir-move/2` as a later major than the reader reads, and no write can be formed on that tip

#### Scenario: Written and read back

- **WHEN** every kind of record is written and the inbox read again
- **THEN** each reads back as it was written
