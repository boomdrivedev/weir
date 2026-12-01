# Spec Delta

## MODIFIED Requirements

### Requirement: weir renews a held token before it ends, and keeps none

Given the token its caller holds for a store, weir SHALL give that token back, with no call, where it is for the store asked and not due. Otherwise it SHALL ask the Worker for a new token and give that. `weir-attach` SHALL keep no token past the call. An open store's sync is such a caller: it holds its store's token in memory between its connections, and gives it back at each ask.

#### Scenario: A held token not due
- **WHEN** the caller asks for a sync token of `test_atlas`, holding one for `test_atlas` with ten minutes left
- **THEN** weir gives the held token, and no connection reaches the Worker

#### Scenario: A held token due
- **WHEN** the caller asks for a sync token of `test_atlas`, holding one for `test_atlas` with four minutes left
- **THEN** weir asks the Worker once, and gives the new token

#### Scenario: A held token of another store
- **WHEN** the caller asks for a sync token of `test_atlas`, holding one for `test_boreas`
- **THEN** weir asks the Worker for a token of `test_atlas`
