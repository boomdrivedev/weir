# inbox-gates Specification

## Purpose
An inbox has no gates: its settings hold none, and what is sorted always stands.

## Requirements

### Requirement: An inbox's settings hold no gates

An inbox's settings document that holds `gates` SHALL be refused, naming `gates` as no key there, both where its policy and where its people list is read (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).

#### Scenario: Settings with a list of gates
- **WHEN** the settings hold `[[gates]]` with a `name`, a `match` and a `policy`
- **THEN** the policy and the people list are each refused, naming `gates`, and the reason says that it is not a key there

#### Scenario: Settings with a table of the host's own
- **WHEN** the settings hold rules, a people list and a table `[host]` of the host's own, and no `gates`
- **THEN** the policy and the people list are each read
