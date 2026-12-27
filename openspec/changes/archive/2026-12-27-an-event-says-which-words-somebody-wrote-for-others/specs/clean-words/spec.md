# Spec Delta

## ADDED Requirements

### Requirement: weir says on which line a secret opens

weir SHALL give the line of words on which the first of one form of what it finds opens, counted from 1, or say that the words hold none. A line SHALL end at a line feed. The answer SHALL hold no part of the words.

#### Scenario: A secret on a line
- **WHEN** a test asks for the line of a token that stands in the first line, in the third line, in the third line of words whose lines end in a carriage return and a line feed, and in both the second and the fourth line
- **THEN** weir gives 1, 3, 3 and 2

#### Scenario: A private key's block
- **WHEN** a test asks for the line of a secret in words whose second line begins a private key's block
- **THEN** weir gives 2

#### Scenario: No secret
- **WHEN** a test asks for the line of a secret in words that hold a path alone
- **THEN** weir says that they hold none
