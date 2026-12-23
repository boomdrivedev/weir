# Spec Delta

## ADDED Requirements

### Requirement: The adapter checks name a version not taken that lacks a part

The adapter checks SHALL name as a breach of 9 a completion whose `not_taken` is out of its form, or holds an entry whose `version`, `repository` or `why` is empty. A completion whose entries each hold the three SHALL be no breach, whatever its count of the listing.

#### Scenario: An entry with an empty part
- **WHEN** the checks are given, in turn, a completion with one version not taken whose `version`, whose `repository` or whose `why` is empty
- **THEN** each time they name the completion's line breaking 9, and the empty field, such as `done.not_taken[0].why`

#### Scenario: An entry with no reason
- **WHEN** a completion lists a version not taken with its `version` and its `repository` and no `why`
- **THEN** the checks name its line breaking 9 and `done.not_taken[0].why`

#### Scenario: A run that says what it left
- **WHEN** the checks are given one offer, a completion that lists one version not taken with its three parts, and success
- **THEN** they name no breach
