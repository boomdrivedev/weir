## ADDED Requirements

### Requirement: weir checks a host's statement from its fields

weir SHALL check a host's signed statement of an attach, a connect or a sync from its fields. It SHALL rebuild the call's context with the first word that its caller gives, the origin, the key's 32 bytes and each field that the call binds, as weir forms each statement, and verify the Ed25519 signature under the key. A statement that does not verify, or a field of no form, SHALL be refused, naming why.

#### Scenario: An attach's statement checked
- **WHEN** weir forms the attach's statement of RFC 8032's first test key at `https://cloud.example` with the word `example`, and checks it from its origin, its code's digest and its signature
- **THEN** the check passes

#### Scenario: A statement checked under another word
- **WHEN** weir checks that statement with the word `other`
- **THEN** the check is refused, naming that the signature does not verify

#### Scenario: A sync's statement of another store
- **WHEN** weir forms the sync token call's statement for `test_atlas`, and checks it as a statement for `test_other`
- **THEN** the check is refused, naming that the signature does not verify

#### Scenario: A nonce of no form
- **WHEN** weir checks a connect's statement whose nonce is not 16 bytes in base64url
- **THEN** the check is refused, naming the nonce
