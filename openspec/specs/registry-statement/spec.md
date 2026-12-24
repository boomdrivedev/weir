# registry-statement Specification

## Purpose
A host's statement for the cloud's registry, which the cloud takes as the host's refresh token: its form and what the host's key signs, the key and the origin that it is for, how a tool's resident gives it to an ask on its socket, and how an ask is refused.

## Requirements

### Requirement: A registry statement is the key's signature of the origin and the time

weir SHALL form a host's registry statement as `host.<key>.<time>.<signature>`: the public key's 32 bytes, the time in whole Unix seconds as digits, and the Ed25519 signature, each byte field in base64url with no padding. The signature SHALL be over `<word>.v1 registry`, then the origin, the key's bytes and the time's digits, each after a NUL byte, and nothing after the time. The first word SHALL be the one that the caller gives for the host's calls.

#### Scenario: A registry statement's bytes
- **WHEN** weir forms the registry statement of RFC 8032's first test key for `https://packages.example`, with the word `example` and the time 1796000000
- **THEN** it is `host.11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo.1796000000.RC8Jiz6N8WUe9DqKY0ZjVfRf9w8RxoFudaOTuIexnbJyjlvVHQRBa3G2-097WGvsIf5GzQAJleDNJpTQBWE2Cw`

#### Scenario: Another origin, time or word
- **WHEN** weir forms the statement again for `https://other.example`, then at the time 1796000001, and then with the word `other`
- **THEN** no signature of the three verifies over the first statement's context

### Requirement: A registry statement is for the origin that its caller names

weir SHALL give a registry statement for the `host.toml` at a path, an origin and a time that its caller gives. It SHALL sign over the origin given, which can be another than the file's `cloud_origin`, with the key kept for that `host.toml`. It SHALL make no connection and keep nothing of the statement past the call.

#### Scenario: An origin that is not the file's
- **WHEN** a caller asks for the statement of a host whose `host.toml` names the origin of a server that the test serves, for `https://packages.example` at the time 1796000000
- **THEN** the statement holds the key kept for that `host.toml` and the time `1796000000`, its signature verifies over the context of `https://packages.example`, and no connection reaches the server

#### Scenario: A host attached to two accounts
- **WHEN** a caller asks for a statement for each of two `host.toml` files, each with a key of its own, for one origin at one time
- **THEN** each statement holds the key kept for its own file

### Requirement: A registry statement is refused where the host has no key for the file

Where no `host.toml` is at the path, weir SHALL refuse, saying that the host is not attached. Where the key store keeps no key for the file, or keeps the key of another host, weir SHALL refuse, naming the file. A refusal SHALL give no statement.

#### Scenario: A host that is not attached
- **WHEN** a caller asks for a registry statement with a path where no `host.toml` is
- **THEN** weir refuses, saying that the host is not attached

#### Scenario: No key kept, and another host's key
- **WHEN** a caller asks for a registry statement of a `host.toml` for which the key store keeps no key, and of one for which it keeps the key of another host
- **THEN** weir refuses each, naming the file

### Requirement: No word of a registry statement holds its credential

A registry statement's debug form SHALL show its origin and its time alone. No error of an ask for one SHALL hold a key's private half, a statement or a signature.

#### Scenario: A registry statement's debug form
- **WHEN** weir gives a registry statement for `https://packages.example`
- **THEN** its debug form holds that origin and the time, and no part of its key's or its signature's text

#### Scenario: A refused ask's error
- **WHEN** a caller asks for the registry statement of a host whose key store gives the key of another host
- **THEN** the error's text and debug form hold no part of either key's private half, and no statement

### Requirement: A resident gives the registry statement to the program that asks on its socket

weir SHALL give a tool's resident a host's registry statement for each ask that the resident's socket takes, for the `host.toml` that the tool names and the origin that the ask names. It SHALL form the statement as weir forms each one, so that neither the tool nor the program that asks signs. weir SHALL open no socket: the tool's own carries the ask and the answer.

#### Scenario: An ask on a tool's socket
- **WHEN** a program asks a resident on a Unix socket for the registry statement for `https://packages.example`, and the resident's socket code asks weir and writes the answer
- **THEN** the program reads a statement that equals the one that weir forms with the key kept for the tool's `host.toml`, for that origin at the statement's own time

#### Scenario: An ask of a resident on a host not attached
- **WHEN** the resident's socket code asks weir with a path where no `host.toml` is
- **THEN** weir refuses, saying that the host is not attached

### Requirement: A resident's registry statement is signed at the time of its ask

weir SHALL sign each statement that it gives a resident at the system clock's time as the host's key is asked for, and SHALL keep no statement and no key between two asks.

#### Scenario: Two asks
- **WHEN** a resident asks weir for two statements for one origin, the first at the time 1796000000 and the second at 1796000400
- **THEN** each statement holds its own ask's time, and the key store is read once for each

#### Scenario: The system's time
- **WHEN** a resident asks weir for a statement
- **THEN** the statement's time is no earlier than the system clock's second before the ask, and no later than its second after the answer

### Requirement: An ask for a registry statement ends at its caller's halt

An ask for a registry statement SHALL end at the halt that its caller gives while the host's key is read, and SHALL then give no statement and say that it was stopped as its caller asked. The key's read SHALL be awaited, so that it holds no thread of the caller's runtime.

#### Scenario: A halt while the key is read
- **WHEN** a resident asks weir for a statement with a key store whose read ends only at its halt, and the halt is set
- **THEN** the ask ends with no statement, saying that the read was stopped as its caller asked

#### Scenario: Another task during the read
- **WHEN** that ask waits on its read on a runtime of one thread
- **THEN** another task of the runtime runs to its end before the halt is set
