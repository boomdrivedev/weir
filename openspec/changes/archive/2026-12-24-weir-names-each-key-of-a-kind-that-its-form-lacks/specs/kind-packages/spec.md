# Spec Delta

## ADDED Requirements

### Requirement: A package's kind gives its unknown keys
A package's one kind SHALL give the unknown keys that the same kind
gives when it is read from a declaration, whichever format it is in. A
package with an unknown key SHALL read, with its identity and its content
hash as before.

#### Scenario: A package of each format with a misspelled key
- **WHEN** one package's `kind.toml` declares a simple kind whose stage holds `polcy = "manual"`, and another's declares a statechart kind whose own table holds `lables = "x"`
- **THEN** both read, the first's kind gives `polcy` of its stage suggesting `policy`, and the second's gives `lables` suggesting `label`
