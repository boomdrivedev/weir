# drive-id Specification

## Purpose
A drive's id key, the drive's id that weir derives from it, the act and the proof of a drive's join to an Account, and the one check of that proof that every part which takes a host's drive calls.

## Requirements

### Requirement: A drive's id key is an Ed25519 key given as an ssh-ed25519 line

weir SHALL hold a drive's id key as an Ed25519 key from the 32 bytes that its caller gives. weir SHALL give the key's public half as an OpenSSH public key line: `ssh-ed25519`, a space and the base64 of the key's data, with no comment.

#### Scenario: The line of a known key
- **WHEN** weir gives the line of the id key whose private half is RFC 8032's first test key, `9d61b19d…7f60`
- **THEN** the line is `ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINdamAGCsQq31Uv+08lkBzoO4XLz2qYjJa8CGmj3B1Ea`

### Requirement: A drive's id is the version 5 UUID of its id key's public key

weir SHALL derive a drive's id from its id key's 32-byte public key as the UUID of version 5 of RFC 9562 whose namespace is `46cfbe64-2e20-4618-bea5-d19f7f1f8692` and whose name is those 32 bytes, written in lower case. weir SHALL tell an id of that form, a host's drive's id, from any other text.

#### Scenario: The id of a known key
- **WHEN** weir derives the id of the id key whose private half is RFC 8032's first test key
- **THEN** the id is `18bff7b3-2316-55de-aade-38259fb31fd0`

#### Scenario: Every key's id
- **WHEN** weir derives the id of any id key, twice
- **THEN** both are the same 36 lower-case characters of a UUID of version 5 and of RFC 9562's variant, the id is a drive's id that host.toml takes, and weir tells it as a host's drive's id

#### Scenario: Ids that are no host's drive's
- **WHEN** weir is asked whether a lower-case UUID of version 8, the upper-case form of a host's drive's id, `0193-c2`, `host` and the empty text are each a host's drive's id
- **THEN** it answers no to each

### Requirement: The act of a join names its format, the drive and the Account

The act that a drive's id key signs for a join SHALL be the bytes of `weir-drive-join/1`, a NUL byte, the drive's id, a NUL byte and the Account's id. weir SHALL refuse to form an act whose Account's id is empty or holds a NUL byte, naming the Account's id.

#### Scenario: The act of a join
- **WHEN** weir forms the act of the drive `18bff7b3-2316-55de-aade-38259fb31fd0` joining the Account `acct-1`
- **THEN** its bytes are those of `weir-drive-join/1`, a NUL byte, `18bff7b3-2316-55de-aade-38259fb31fd0`, a NUL byte and `acct-1`

#### Scenario: An Account's id that no act holds
- **WHEN** weir forms the act of a join to an Account whose id is empty, and to one whose id is `acct` and a NUL byte
- **THEN** it refuses each, naming the Account's id

### Requirement: A join's proof is the id key's SSH signature of the act

weir SHALL sign a drive's join to an Account with the drive's id key as an armored SSH signature of PROTOCOL.sshsig in the namespace `weir-drive-join`, hashed with SHA-512, over the join's act, and SHALL give the proof with the drive's id and the key's line.

#### Scenario: A proof read back
- **WHEN** weir signs the join of an id key's drive to the Account `acct-1`
- **THEN** it gives the drive's id, the key's line and a proof that reads as an armored SSH signature in the namespace `weir-drive-join`, hashed with SHA-512, by the key of that line, which verifies over the act of that drive and `acct-1`

### Requirement: The check takes a proof only where each check passes in order

weir's check SHALL take a drive's id, an Account's id, a key's line and a proof, and SHALL hold only where, in this order: the line is an OpenSSH public key of the type `ssh-ed25519`; that key gives the drive's id; the Account's id forms an act; and weir-sign's check takes the proof, in the namespace `weir-drive-join`, by that key, over the act. It SHALL refuse at the first check that fails, naming it.

#### Scenario: Every proof that weir signs
- **WHEN** weir signs the join of any id key's drive to any Account's id that forms an act, and checks the drive's id, that Account's id, the key's line and the proof
- **THEN** the check holds

#### Scenario: A copied id
- **WHEN** the check is given the id `18bff7b3-2316-55de-aade-38259fb31fd0` of RFC 8032's first test key, the line of its second test key, and that second key's proof of its own drive's join to `acct-1`, as a join to `acct-1`
- **THEN** it refuses, naming the key that gives another drive's id

#### Scenario: A proof copied into another Account
- **WHEN** the check is given a drive's id, its key's line and its proof of the join to `acct-1`, as a join to `acct-2`
- **THEN** it refuses, naming the proof that does not verify

#### Scenario: Lines that are no id key
- **WHEN** the check is given a line that is no OpenSSH public key, and the line of an `sk-ssh-ed25519@openssh.com` key
- **THEN** it refuses each, naming the line that is no key, and the type that no id key is of

#### Scenario: Proofs of no join
- **WHEN** the check is given a drive's id, an Account, the drive's key's line and, as the proof, a text that is no SSH signature, the key's signature of the act in the namespace `file`, its signature of the act hashed with SHA-256, and another key's signature of the act in the namespace `weir-drive-join`
- **THEN** it refuses each, naming the text that is no SSH signature, the namespace `file`, the hash and the other key

### Requirement: No word of weir's holds an id key

weir SHALL write no byte of an id key's private half into an error, a debug form or any text that it gives. An id key's debug form SHALL show its drive's id alone.

#### Scenario: An id key's debug form
- **WHEN** weir writes the debug form of an id key
- **THEN** it holds the key's drive's id and no byte of its private half in hex or in base64
