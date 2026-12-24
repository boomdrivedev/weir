# Spec Delta

## ADDED Requirements

### Requirement: The adapter checks name an item not taken that lacks a part

The adapter checks SHALL name as a breach of 9 a completion whose `not_taken` is out of its form, or holds an entry whose `why`, or whose `repository` or `version` where it has one, is empty. A completion whose entries are whole SHALL be no breach, whatever its count of the listing.

#### Scenario: An entry with an empty part
- **WHEN** the checks are given, in turn, a completion with one item not taken whose `repository`, whose `version` or whose `why` is empty
- **THEN** each time they name the completion's line breaking 9, and the empty field, such as `done.not_taken[0].why`

#### Scenario: An entry with no reason
- **WHEN** a completion lists an item not taken with its `key` and no `why`
- **THEN** the checks name its line breaking 9 and `done.not_taken[0].why`

#### Scenario: A run that says what it left
- **WHEN** the checks are given one offer, a completion that lists one item not taken with its key and its reason, and success
- **THEN** they name no breach
