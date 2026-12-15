## RENAMED Requirements

- FROM: `### Requirement: The capture record is weir-capture/1 in recutils`
- TO: `### Requirement: The capture record is weir-capture/2 in recutils`

## MODIFIED Requirements

### Requirement: The capture record is weir-capture/2 in recutils

A taken capture SHALL be written as one recutils record naming `format: weir-capture/2`, with its key, source, event time, title and link as offered, its pointer, how it came in (`run:<adapter>`, `intake` or `import:<body>`), the machine, the taken-at time, whether it is unread, and its stated facts as `fact` fields, never a joined fact; a field with no value is left out, and the record SHALL pass `recfix` (16, 22, 40, 121; C.2; core.22, core.24, core.57).

#### Scenario: A capture from a run
- **WHEN** an offer from a run of the adapter `releases` is taken on `deneb`
- **THEN** its record names `format: weir-capture/2`, `came_in: run:releases` and `machine: deneb`, and passes `recfix`

#### Scenario: A multi-line value stays one field
- **WHEN** an offer's title holds a newline
- **THEN** the record holds it as one field across lines, it passes `recfix`, and it reads back as the title offered

#### Scenario: A capture's stated facts are written with it
- **WHEN** a meeting's offer states `length` as `900` and `attendee` as `["dana@acme.com"]`, and the take is given C.9's people list and policy
- **THEN** the record holds `fact: attendee "dana@acme.com"` and `fact: length 900` after `unread`, holds no `attendee.` fact, passes `recfix`, and reads back with those facts

#### Scenario: A record of weir-capture/1
- **WHEN** a capture's record names `format: weir-capture/1`, its other fields as a capture from a run writes them
- **THEN** reading it is refused, naming `format`
