# Spec Delta

## ADDED Requirements

### Requirement: The schema commands take a schema of calls

`weir schema gen` and `weir schema check` SHALL take `--calls`, and with it read `<schema>` as a schema of calls and write or check what the generator writes from one, by the same options and exits as for a store's schema. Without `--calls`, they SHALL read `<schema>` as a store's schema.

#### Scenario: A schema of calls written
- **WHEN** `weir schema gen <schema> --calls --rust <r> --typescript <t>` runs over the test schema of calls
- **THEN** `<r>` and `<t>` hold, byte for byte, the Rust and the TypeScript of calls that weir's test expects, and the command exits 0

#### Scenario: A schema of calls checked
- **WHEN** `weir schema check <schema> --calls --rust <r>` runs over the folder that `weir schema gen` wrote from the same schema of calls
- **THEN** it writes nothing and exits 0

#### Scenario: A schema of calls read as a store's
- **WHEN** `weir schema gen <schema> --rust <r>` runs over the test schema of calls, with no `--calls`
- **THEN** it writes one line on standard error for each body's file, naming it and `/x-permission`, `<r>` is not made, and the command exits 1
