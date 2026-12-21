## ADDED Requirements

### Requirement: weir-sign's software keys sign for other crates' tests

weir-sign SHALL give the software keys of its own tests behind its feature `soft` alone: security keys of both types, passkeys and plain keys, each made from a seed and signing as OpenSSH writes a signature. A signature that one makes with its person present SHALL pass weir's check of a person's signature.

#### Scenario: A software key's signature taken by the check
- **WHEN** a test signs an act in `timber-key` with the feature's `sk-ecdsa-sha2-nistp256` key of seed 1, its person present
- **THEN** weir's check takes the signature under that key, and answers that a touch signed it
