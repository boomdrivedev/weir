# Spec Delta

## ADDED Requirements

### Requirement: An event's file can mark the event skippable

An event's file MAY hold the keyword `x-skippable` at its root, whose one value is `true`: a reader that does not know the event may pass over it. weir SHALL read an event as marked skippable where its file holds the mark. It SHALL read every other event as critical, one that a reader that does not know it stops at. weir SHALL refuse an event's file that gives `x-skippable` another value, naming the file and `/x-skippable`.

#### Scenario: An event marked skippable
- **WHEN** the file `v1/NoteArchived.schema.json` holds `"x-skippable": true` at its root
- **THEN** weir reads `v1.NoteArchived` as marked skippable

#### Scenario: An event with no mark
- **WHEN** the file `v1/NoteWritten.schema.json` holds no `x-skippable`
- **THEN** weir reads the schema, and `v1.NoteWritten` as critical

#### Scenario: A mark that is not true
- **WHEN** an event's file gives `x-skippable` as `false`, `"true"`, `1` or `null` at its root
- **THEN** weir refuses each, naming the file and `/x-skippable`

#### Scenario: One name marked in one version alone
- **WHEN** `v1/NoteWritten.schema.json` holds no `x-skippable`, and `v2/NoteWritten.schema.json` holds `"x-skippable": true`
- **THEN** weir reads `v1.NoteWritten` as critical and `v2.NoteWritten` as marked skippable

## MODIFIED Requirements

### Requirement: A file uses only the keywords both sides write

Beside `x-permission`, `x-skippable` and `$defs` where they stand, a file SHALL use only `$schema`, `$ref`, `type`, `properties`, `required`, `additionalProperties`, `items`, `enum`, `const`, `oneOf`, the limits `pattern`, `format`, `minLength`, `maxLength`, `minimum`, `maximum`, `exclusiveMinimum`, `exclusiveMaximum`, `minItems` and `maxItems`, and the notes `title`, `description`, `$comment` and `examples`. weir SHALL refuse another keyword, naming the file, the place and the keyword.

#### Scenario: A keyword outside the set
- **WHEN** an event's file gives `"if"` at `/properties/body`
- **THEN** weir refuses the schema, naming the file, `/properties/body` and `if`

#### Scenario: A mark beneath the root
- **WHEN** an event's file gives `"x-skippable": true` at `/properties/body`
- **THEN** weir refuses the schema, naming the file, `/properties/body` and `x-skippable`

#### Scenario: A mark in the shared definitions
- **WHEN** `v1/shared.schema.json` gives `"x-skippable": true` at its root
- **THEN** weir refuses the schema, naming `v1/shared.schema.json` and `x-skippable`

### Requirement: A copy is compared by its shape

weir SHALL compare a copy with weir's definition by its shape. Each subschema that gives `$ref` and only notes beside it SHALL read as the definition that it names. Each note, `title`, `description`, `$comment` and `examples`, and the root's `$schema`, `x-permission` and `x-skippable`, SHALL be left out. The names of each `required` SHALL compare in any order. A `$ref` beside any other keyword SHALL compare as written, and so differs.

#### Scenario: The store's own notes and permission
- **WHEN** a copy of `weir-delivery/3` gives the shape of weir's definition, with its own `title`, `description` and `examples`, and `"x-permission": "note.write"`
- **THEN** weir reads the schema

#### Scenario: A definition given in place
- **WHEN** a copy of `weir-delivery/3` gives `key` in place, as the definition that weir's gives, with no reference to `shared.schema.json`
- **THEN** weir reads the schema

#### Scenario: Required in another order
- **WHEN** a copy of `weir-delivery/3` gives the shape of weir's definition, its `required` naming the fields in another order
- **THEN** weir reads the schema

#### Scenario: A reference beside a limit
- **WHEN** a copy of `weir-delivery/3` gives, at `/properties/message`, `$ref` to a shared definition and `maxLength` 12000 beside it
- **THEN** weir refuses the schema, naming the copy's file, `/properties/message` and `weir-delivery/3`

#### Scenario: The store's own mark
- **WHEN** a copy of `weir-delivery/3` gives the shape of weir's definition, and `"x-skippable": true` at its root
- **THEN** weir reads the schema
