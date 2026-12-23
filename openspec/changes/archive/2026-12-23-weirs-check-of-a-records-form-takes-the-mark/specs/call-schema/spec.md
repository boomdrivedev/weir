# Spec Delta

## MODIFIED Requirements

### Requirement: A schema of calls has a store's schema's form, with no permission

weir SHALL read a schema of calls by every rule of a store's schema: its version folders, one file `<Name>.schema.json` for each body, at most one `shared.schema.json`, closed JSON Schema of draft 2020-12, the keywords, the types and the references. A body SHALL name no permission and hold no skippable mark: weir SHALL refuse `x-permission` and `x-skippable` in it as keywords outside the set, naming the file and the place.

#### Scenario: A body read
- **WHEN** weir reads the test schema of calls, whose version 1 holds `GreetRequest`, `GreetAnswer` and `shared.schema.json`
- **THEN** it takes the schema, with the bodies `GreetRequest` and `GreetAnswer` in version 1

#### Scenario: A body that names a permission
- **WHEN** weir reads a schema of calls whose body's file holds `"x-permission": "greet.send"` at its root
- **THEN** it refuses the schema, naming the file, its root as the place and `x-permission`

#### Scenario: A store's schema read as a schema of calls
- **WHEN** weir reads the test schema of a store as a schema of calls
- **THEN** it refuses the schema, naming each event's file and `x-permission`

#### Scenario: A body marked skippable
- **WHEN** weir reads a schema of calls whose body's file holds `"x-skippable": true` at its root
- **THEN** it refuses the schema, naming the file, its root as the place and `x-skippable`
