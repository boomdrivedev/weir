# store-schema Specification

## Purpose
The form of a store's schema: the folder of JSON Schema, one folder for each version, that a tool keeps for its store's events, and how weir reads it and refuses one that breaks the form.

## Requirements

### Requirement: A store's schema is a folder of version folders

A store's schema SHALL be one folder whose entries are each a folder named `v<N>`, where `<N>` is a whole number from 1, written with no leading zero. Each such folder holds one version. The folder MAY hold one more entry, the file `marks.json`, which marks each version of a published schema. weir SHALL refuse any other entry of the schema's folder, naming it, and SHALL refuse a schema's folder that holds no version.

#### Scenario: Two versions
- **WHEN** weir reads a schema whose folder holds `v1` and `v2`, each a valid version
- **THEN** it reads two versions, 1 and 2, in that order

#### Scenario: Two versions and their marks
- **WHEN** weir reads a schema whose folder holds `v1` and `v2`, each a valid version, and a `marks.json` that marks each
- **THEN** it reads two versions, 1 and 2, in that order

#### Scenario: An entry that is no version
- **WHEN** weir reads a schema whose folder holds `v1` and a file `notes.txt`
- **THEN** it refuses the schema, naming `notes.txt`

#### Scenario: Marks in a folder
- **WHEN** weir reads a schema whose folder holds `v1` and a folder `marks.json`
- **THEN** it refuses the schema, naming `marks.json`

#### Scenario: A version with a leading zero
- **WHEN** weir reads a schema whose folder holds `v01`
- **THEN** it refuses the schema, naming `v01`

#### Scenario: No version
- **WHEN** weir reads a schema whose folder is empty
- **THEN** it refuses the schema, saying that it holds no version

#### Scenario: Marks and no version
- **WHEN** weir reads a schema whose folder holds a `marks.json` of `[]` alone
- **THEN** it refuses the schema, saying that it holds no version

### Requirement: Each event is one file of its version

In a version's folder, each event SHALL be one file named `<Name>.schema.json`, where `<Name>` starts with a capital letter and holds only letters and digits. The event's name SHALL be `v<N>.<Name>`. The folder MAY hold one more file, `shared.schema.json`. weir SHALL refuse any other entry, naming it, and SHALL refuse a version with no event.

#### Scenario: An event's name
- **WHEN** weir reads the file `v1/NoteWritten.schema.json`
- **THEN** it reads the event `v1.NoteWritten`

#### Scenario: A file named for no event
- **WHEN** a version's folder holds `noteWritten.schema.json`
- **THEN** weir refuses the schema, naming `v1/noteWritten.schema.json`

#### Scenario: A version with shared definitions alone
- **WHEN** a version's folder holds `shared.schema.json` and no event's file
- **THEN** weir refuses the schema, naming the version as holding no event

### Requirement: Each event names the one permission it needs

Each event's file SHALL name the one permission that the event needs, as the text of the keyword `x-permission` at the file's root. A permission SHALL be one or more words of lowercase letters, digits and hyphens, each word starting with a letter, joined by dots. weir SHALL refuse an event's file whose permission is missing or is not such a name, naming the file.

#### Scenario: A permission
- **WHEN** the file `v1/NoteWritten.schema.json` holds `"x-permission": "note.write"` at its root
- **THEN** weir reads `note.write` as the permission of `v1.NoteWritten`

#### Scenario: No permission
- **WHEN** an event's file holds no `x-permission`
- **THEN** weir refuses the schema, naming the file and `/x-permission`

#### Scenario: A permission that is no name
- **WHEN** an event's file holds `"x-permission": "Note Write"`
- **THEN** weir refuses the schema, naming the file and `/x-permission`

### Requirement: Each file is closed JSON Schema of draft 2020-12

Each event's file and each `shared.schema.json` SHALL be JSON Schema that names draft 2020-12 in `$schema` and passes its meta-schema. An event's root SHALL be an object. Every object that a file describes SHALL be closed: it names `additionalProperties: false`, or it names no `properties` and gives `additionalProperties` the schema of each value, as a map. weir SHALL refuse a file that breaks this, naming it and the JSON Pointer of the place.

#### Scenario: An open object
- **WHEN** an event's file describes, at `/properties/body`, an object with `properties` and no `additionalProperties`
- **THEN** weir refuses the schema, naming the file and `/properties/body`

#### Scenario: Another draft
- **WHEN** an event's file names `http://json-schema.org/draft-07/schema#` in `$schema`
- **THEN** weir refuses the schema, naming the file and `/$schema`

#### Scenario: A file that fails the meta-schema
- **WHEN** an event's file gives `"type": "text"` at `/properties/body`
- **THEN** weir refuses the schema, naming the file and `/properties/body/type`

#### Scenario: A map
- **WHEN** an event's file describes, at `/properties/tags`, an object with no `properties` and `additionalProperties: {"type": "string"}`
- **THEN** weir reads it as a map of text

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

### Requirement: A type is one kind of value, or one kind or null

A `type` SHALL name one of `string`, `integer`, `number`, `boolean`, `object` and `array`, or a list of one of them and `null`. An `enum` SHALL list text alone. A `oneOf` SHALL list closed objects that each fix one same property, the tag, to a different text by `const`. weir SHALL refuse a file that breaks this, naming it and the place.

#### Scenario: A value or null
- **WHEN** an event's file gives `"type": ["string", "null"]` at `/properties/title`
- **THEN** weir reads `title` as text or null

#### Scenario: Two kinds of value
- **WHEN** an event's file gives `"type": ["string", "integer"]` at `/properties/title`
- **THEN** weir refuses the schema, naming the file and `/properties/title/type`

#### Scenario: A union with no tag
- **WHEN** an event's file gives, at `/properties/body`, a `oneOf` of two objects that fix no same property by `const`
- **THEN** weir refuses the schema, naming the file and `/properties/body/oneOf`

### Requirement: A reference stays in its version

`shared.schema.json` SHALL hold its definitions in `$defs` at its root, and no event's file SHALL hold `$defs`. An event's file SHALL refer only to a definition of its version's `shared.schema.json`, as `shared.schema.json#/$defs/<name>`. `shared.schema.json` SHALL refer only to its own definitions, as `#/$defs/<name>`. weir SHALL refuse any other reference, and a reference to a definition that is not there, naming the file and the place.

#### Scenario: Definitions in an event's file
- **WHEN** an event's file holds `$defs` at its root
- **THEN** weir refuses the schema, naming the file and `/$defs`

#### Scenario: A shared definition
- **WHEN** `v1/NoteWritten.schema.json` gives `"$ref": "shared.schema.json#/$defs/note_id"` at `/properties/id`, and `v1/shared.schema.json` defines `note_id`
- **THEN** weir reads `id` as the shared definition `note_id`

#### Scenario: A reference to another version
- **WHEN** `v2/NoteWritten.schema.json` gives `"$ref": "../v1/shared.schema.json#/$defs/note_id"`
- **THEN** weir refuses the schema, naming the file and the place of the reference

#### Scenario: A definition that is not there
- **WHEN** an event's file refers to `shared.schema.json#/$defs/missing`, and the version's `shared.schema.json` defines no `missing`
- **THEN** weir refuses the schema, naming the file, the place and `missing`

### Requirement: A shared definition is named apart from each event

Each definition of `shared.schema.json` SHALL be named with lowercase letters, digits and underscores, starting with a letter. Its name in the generated code SHALL differ from each event's name in the same version. weir SHALL refuse a definition that breaks this, naming it.

#### Scenario: A definition named as an event
- **WHEN** `v1` holds the event `NoteWritten` and `v1/shared.schema.json` defines `note_written`
- **THEN** weir refuses the schema, naming `note_written` and the event `v1.NoteWritten`

### Requirement: A schema holds only the shapes both sides write

weir SHALL refuse, naming the file and the place: an object whose `required` names a property it does not name; `properties` or `additionalProperties` where `type` is not `object`; a `const` that is not text; an `enum` that lists one text twice; an item of a `oneOf` that is no object given in place; a shared definition that refers to itself; and an event or a definition named `Events` or `Schema` in the code, or a definition named in the code as another is.

#### Scenario: A required property not named
- **WHEN** an event's file gives, at `/properties/body`, an object with `"required": ["text"]` and no property `text`
- **THEN** weir refuses the schema, naming the file and `/properties/body/required`

#### Scenario: A definition that refers to itself
- **WHEN** `v1/shared.schema.json` defines `chain`, whose items refer to `link`, and `link`, whose items refer to `chain`
- **THEN** weir refuses the schema, naming `v1/shared.schema.json`, `/$defs/chain` and `/$defs/link`

#### Scenario: An event named as an import
- **WHEN** a version's folder holds `Events.schema.json`
- **THEN** weir refuses the schema, naming `v1/Events.schema.json`

### Requirement: A schema is checked whole

weir SHALL read every file of a schema before it answers. It SHALL give every refusal of the schema at once, each naming its file and its place, and SHALL generate nothing from a schema that it refuses.

#### Scenario: Two refusals in two files
- **WHEN** one event's file has no permission and another's describes an open object
- **THEN** weir refuses the schema once, with both refusals, each naming its file and its place

### Requirement: Each event takes a variant of its own

An event `<Name>` SHALL take the variant `<Name>` of the generated `Event` in the lowest version that holds `<Name>`, and `V<N><Name>` in each later version `<N>` that holds it. weir SHALL refuse a store's schema in which two events would take one variant, naming both events.

#### Scenario: Two events of one variant
- **WHEN** version 1 holds `NoteWritten` and `V2NoteWritten`, and version 2 holds `NoteWritten`
- **THEN** weir refuses the schema, naming `v1.V2NoteWritten` and `v2.NoteWritten`

#### Scenario: One name in three versions
- **WHEN** versions 1, 2 and 3 each hold `NoteWritten`
- **THEN** weir takes the schema, whose events take the variants `NoteWritten`, `V2NoteWritten` and `V3NoteWritten`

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
