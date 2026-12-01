# host-key Specification

## Purpose
The host's key: the Ed25519 key pair that weir makes on the host for an attachment, the host's id that its public half gives, and how weir keeps its private half only in the host's credential store and reads it back.

## Requirements

### Requirement: A host's key is an Ed25519 key pair made on the host

weir SHALL make a host's key as an Ed25519 key pair from 32 bytes of the operating system's random source. The host's id SHALL be `hst-` and the first 32 lowercase hex digits of the SHA-256 digest of the public key's 32 bytes, so weir knows the id before it attaches.

#### Scenario: The id of a known key
- **WHEN** weir reads the id of the key whose private half is RFC 8032's first test key, `9d61b19d…7f60`
- **THEN** the id is `hst-21fe31dfa154a261626bf854046fd227`

#### Scenario: Two keys made
- **WHEN** weir makes two keys
- **THEN** their public halves differ

### Requirement: The key is named in the store by its host.toml's path

weir SHALL keep one key for each `host.toml`, under the service `weir-attach` and the account that is the lowercase hex SHA-256 digest of the bytes of the absolute path of that `host.toml`. weir SHALL refuse a path that is not absolute, naming it.

#### Scenario: The account of a path
- **WHEN** weir names the key of `/Users/example/.config/attach/host.toml`
- **THEN** the account is `453ff9fd258fac04eb4e39410d954cb68ffc7ad7b168eb9f941e2a32aacdb405` and the service `weir-attach`

#### Scenario: A relative path
- **WHEN** weir names the key of `host.toml`
- **THEN** it refuses, naming `host.toml`

### Requirement: On macOS the key is kept and read through /usr/bin/security alone

On macOS, weir SHALL keep and read the key only by running `/usr/bin/security`, waited on to its end. The item SHALL hold the private key's 32 bytes as 64 lowercase hex digits. weir SHALL pass the key to `security` on its standard input, through `security -i`, and never on a command line. No file in the clear SHALL hold the key.

#### Scenario: A key kept and read back
- **WHEN** weir keeps a key in a keychain made for the test, and reads the key of the same name from it
- **THEN** it reads the same key

#### Scenario: No key kept under a name
- **WHEN** weir reads the key of a name that the keychain holds no item for
- **THEN** it answers that no key is kept, and that answer is no error

#### Scenario: The key on no command line
- **WHEN** weir forms the run of `security` that keeps a key
- **THEN** its command line holds no byte of the key in any encoding, and its standard input holds the key's 64 hex digits

### Requirement: A host with no credential store weir can use keeps no key

On an operating system other than macOS, weir SHALL refuse to keep or read a key, naming the operating system, and SHALL write no file.

#### Scenario: Another operating system
- **WHEN** weir is asked to keep a key on Linux
- **THEN** it refuses, naming `linux`, and writes no file

### Requirement: An attach takes the kept key, or a new one only on the caller's ask

For an attach, weir SHALL take the key kept for the `host.toml`'s path where one is, and make and keep a new key where none is. It SHALL make a new key in place of a kept one only where its caller asks. Before the attach sends its code, weir SHALL read the key back from the store, and refuse where the store does not give the same key.

#### Scenario: A host whose host.toml was lost
- **WHEN** weir takes the key for an attach at a path whose key the store keeps and where no `host.toml` is
- **THEN** it takes the kept key, and the host's id is the one it had

#### Scenario: A new key asked for
- **WHEN** the caller asks for a new key for an attach at a path whose key the store keeps
- **THEN** the store keeps the new key under the path's name, and its id differs from the old one's

#### Scenario: A store that does not give the key back
- **WHEN** a store keeps a key without error and then gives another key, or none, under its name
- **THEN** weir refuses the attach before any call, naming the store

### Requirement: A call takes the key of its host.toml's host

For a call, weir SHALL read the key kept for the `host.toml`'s path, and refuse where none is kept or where the key's id is not the `host_id` of that `host.toml`, naming the path and the id it found.

#### Scenario: A key of another host
- **WHEN** a call reads, for a `host.toml` whose `host_id` is `hst-21fe31dfa154a261626bf854046fd227`, a kept key of another id
- **THEN** weir refuses the call before it sends anything, naming the path and the other id

### Requirement: No word of weir's holds the key

weir SHALL write no byte of a private key into an error, a debug form or any text that it gives. A key's debug form SHALL show its host's id alone.

#### Scenario: A key's debug form
- **WHEN** weir writes the debug form of a key
- **THEN** it holds the key's host id and no byte of its private half in any encoding
