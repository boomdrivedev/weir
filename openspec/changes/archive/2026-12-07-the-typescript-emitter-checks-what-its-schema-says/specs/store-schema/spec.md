# Spec Delta

## ADDED Requirements

### Requirement: A format is one that both ends check

A `format` SHALL be `date-time`, the one format that each end's check of an event and the generated TypeScript both check, and SHALL stand beside a `type` of `string`, or of `string` and `null`. weir SHALL refuse another format, or a format beside another `type`, naming the file, the place of the field and the format.

#### Scenario: A format neither end checks
- **WHEN** an event's file gives `{"type": "string", "format": "email"}` at `/properties/field`
- **THEN** weir refuses the schema, naming the file, `/properties/field` and `email`

#### Scenario: A format on what is no text
- **WHEN** an event's file gives `{"type": "integer", "maximum": 9, "format": "date-time"}` at `/properties/field`
- **THEN** weir refuses the schema, naming the file and `/properties/field`

#### Scenario: A date-time
- **WHEN** an event's file gives `{"type": "string", "format": "date-time"}` at `/properties/field`, or `{"type": ["string", "null"], "format": "date-time"}`
- **THEN** weir reads the schema

### Requirement: Each integer has a maximum that JavaScript holds exactly

Each schema whose `type` names `integer` SHALL give `maximum` of at most 9007199254740991, 2^53 − 1, the greatest integer that JavaScript holds exactly. weir SHALL refuse one that gives no `maximum`, or a greater one, naming the file and the place of the field.

#### Scenario: An integer with no maximum
- **WHEN** an event's file gives, at `/properties/field`, `{"type": "integer", "minimum": 0}`, `{"type": ["integer", "null"]}` or `{"type": "integer", "exclusiveMaximum": 10}`
- **THEN** weir refuses the schema, naming the file and `/properties/field`

#### Scenario: An integer past what JavaScript holds
- **WHEN** an event's file gives `{"type": "integer", "maximum": 9007199254740992}` at `/properties/field`
- **THEN** weir refuses the schema, naming the file and `/properties/field`

#### Scenario: An integer JavaScript holds
- **WHEN** an event's file gives `{"type": "integer", "maximum": 9007199254740991}` at `/properties/field`
- **THEN** weir reads the schema

#### Scenario: An integer in a shared definition
- **WHEN** `v1/shared.schema.json` defines `size` as `{"type": "integer", "minimum": 0}`
- **THEN** weir refuses the schema, naming `v1/shared.schema.json` and `/$defs/size`
