# Spec Delta

## ADDED Requirements

### Requirement: A store's newest copy of a weir record is held to weir's definition

An event of a store's schema whose `format` property gives `const` a weir format, `weir-<record>/<major>`, is a copy of that weir record. weir SHALL hold each event's copy in the newest version that holds the event's name to weir's one definition of the format, and SHALL refuse a copy that differs, naming its file, the place, the format and the keyword. weir SHALL hold no older copy of the name, and no body of a schema of calls.

#### Scenario: A copy of weir's definition
- **WHEN** `v4/Delivery.schema.json` gives the shape of weir's definition of `weir-delivery/3`, its key and its readers through the shared definitions of `v4`
- **THEN** weir reads the schema

#### Scenario: A copy that limits the message
- **WHEN** `v4/Delivery.schema.json` is a copy of `weir-delivery/3` that gives `maxLength` 12000 at `/properties/message`
- **THEN** weir refuses the schema, naming `v4/Delivery.schema.json`, `/properties/message`, `weir-delivery/3` and `maxLength`

#### Scenario: A copy that lacks a limit
- **WHEN** `v4/Delivery.schema.json` is a copy of `weir-delivery/3` whose `key` refers to a definition of `v4/shared.schema.json` that gives no `pattern`
- **THEN** weir refuses the schema, naming `v4/Delivery.schema.json`, `/properties/key`, `weir-delivery/3` and `pattern`

#### Scenario: A field that weir's definition lacks
- **WHEN** `v4/Delivery.schema.json` is a copy of `weir-delivery/3` that names a property `note` beside the fields of weir's definition
- **THEN** weir refuses the schema, naming `v4/Delivery.schema.json`, `/properties/note` and `weir-delivery/3`

#### Scenario: An older copy that a later version replaces
- **WHEN** `v4/Delivery.schema.json` gives `maxLength` 12000 at `/properties/message`, and `v5/Delivery.schema.json` gives the shape of weir's definition of `weir-delivery/3`
- **THEN** weir reads the schema

#### Scenario: A newer copy that differs
- **WHEN** `v4/Delivery.schema.json` gives the shape of weir's definition of `weir-delivery/3`, and `v5/Delivery.schema.json` gives `maxLength` 12000 at `/properties/message`
- **THEN** weir refuses the schema, naming `v5/Delivery.schema.json` and `/properties/message`

#### Scenario: An event of no weir format
- **WHEN** an event's `format` property gives `const` `notes-note/1`
- **THEN** weir holds the event to no definition of weir's

#### Scenario: A body of a schema of calls
- **WHEN** a body of a schema of calls gives `const` `weir-delivery/3` at `/properties/format`, and `maxLength` 12000 at `/properties/message`
- **THEN** weir reads the schema of calls

### Requirement: A copy is compared by its shape

weir SHALL compare a copy with weir's definition by its shape. Each subschema that gives `$ref` and only notes beside it SHALL read as the definition that it names. Each note, `title`, `description`, `$comment` and `examples`, and the root's `$schema` and `x-permission`, SHALL be left out. The names of each `required` SHALL compare in any order. A `$ref` beside any other keyword SHALL compare as written, and so differs.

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

### Requirement: A copy names a weir format that weir defines

weir SHALL refuse an event's copy in the newest version that holds its name, where its `format` property gives `const` a weir format that weir does not define, naming the file, `/properties/format` and the format.

#### Scenario: A major that weir does not define
- **WHEN** `v4/Delivery.schema.json` gives `const` `weir-delivery/9` at `/properties/format`
- **THEN** weir refuses the schema, naming `v4/Delivery.schema.json`, `/properties/format` and `weir-delivery/9`

### Requirement: A copy is held once its version keeps the form

weir SHALL hold a copy to weir's definition only where its version's folder breaks no other rule of the form. It SHALL give the refusals of the copies with every other refusal of the schema, at once.

#### Scenario: A refusal of the form and a copy that differs
- **WHEN** `v1/NoteWritten.schema.json` names no permission, and `v2/Delivery.schema.json` is a copy of `weir-delivery/3` that gives `maxLength` 12000 at `/properties/message`
- **THEN** weir refuses the schema once, naming `v1/NoteWritten.schema.json` and `v2/Delivery.schema.json`

#### Scenario: A copy in a version that breaks the form
- **WHEN** `v4/Delivery.schema.json` is a copy of `weir-delivery/3` that refers to `shared.schema.json#/$defs/missing`, which `v4/shared.schema.json` does not define
- **THEN** weir refuses the schema, naming the reference to `missing`, and holds the copy to no definition
