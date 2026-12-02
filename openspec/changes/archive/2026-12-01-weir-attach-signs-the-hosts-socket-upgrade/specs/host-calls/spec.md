## ADDED Requirements

### Requirement: The socket's upgrade is a statement over the connect's context

For the `host.toml` at the path its caller gives, weir SHALL give the upgrade of the host's socket, version 1, with `Authorization: <scheme> <key>.<time>.<nonce>.<signature>` in an ask's form, at the caller's time and under a fresh nonce, signed by the key kept for that `host.toml`. The signature SHALL be over `<word>.v1 connect`, then the file's `cloud_origin`, the key's bytes, the time's digits and the nonce's bytes, each after a NUL byte, and nothing after the nonce.

#### Scenario: The connect's statement
- **WHEN** weir forms the connect's statement of RFC 8032's first test key at `https://cloud.example`, with the word `example`, the scheme `ExampleHost`, the time 1796000000 and a nonce of 16 zero bytes
- **THEN** the header is `ExampleHost 11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo.1796000000.AAAAAAAAAAAAAAAAAAAAAA.<signature>`, and the signature verifies under the key over `example.v1 connect`, NUL, `https://cloud.example`, NUL, the key's 32 bytes, NUL, `1796000000`, NUL and 16 zero bytes, and over no context with a field after the nonce

#### Scenario: The upgrade of an attached host
- **WHEN** a caller asks for the upgrade of a host whose `host.toml` names `https://cloud.example`, at the time 1796000000
- **THEN** the header's key is the key kept for that `host.toml`, its time is `1796000000`, and its signature verifies under that key over the connect's context of `https://cloud.example`, that time and the header's own nonce

#### Scenario: Two upgrades
- **WHEN** a caller asks twice for the upgrade of one host at one time
- **THEN** the two headers' nonces differ

### Requirement: The socket's address is the connect route at the cloud's origin

weir SHALL give the upgrade's address as `/host/v1/connect` at the `cloud_origin` of the `host.toml`, over `wss` for an `https` origin and `ws` for an `http` one.

#### Scenario: The cloud's origin over TLS
- **WHEN** a caller asks for the upgrade of a host whose `host.toml` names `https://cloud.example`
- **THEN** its address is `wss://cloud.example/host/v1/connect`

#### Scenario: A cloud served on this machine
- **WHEN** a caller asks for the upgrade of a host whose `host.toml` names `http://localhost:8787`
- **THEN** its address is `ws://localhost:8787/host/v1/connect`

### Requirement: weir opens no socket and keeps no upgrade

weir SHALL make no connection for an upgrade and keep nothing of it past the call: its caller opens the socket. Where no `host.toml` is at the path, weir SHALL refuse, saying that the host is not attached.

#### Scenario: An upgrade given
- **WHEN** a caller asks for the upgrade of a host whose `host.toml` names the origin of a server that the test serves
- **THEN** weir gives the upgrade, and no connection reaches the server

#### Scenario: A host that is not attached
- **WHEN** a caller asks for an upgrade with a path where no `host.toml` is
- **THEN** weir refuses, saying that the host is not attached

### Requirement: No word of an upgrade holds its credential

The upgrade's debug form SHALL show its address alone. No error of an upgrade SHALL hold a key's private half, a statement or a signature.

#### Scenario: An upgrade's debug form
- **WHEN** weir gives an upgrade
- **THEN** its debug form holds its address, and no part of its header

#### Scenario: A refused upgrade's error
- **WHEN** a caller asks for the upgrade of a host whose key store gives the key of another host
- **THEN** weir refuses, and the error's text and debug form hold no part of either key's private half, and no statement or signature

### Requirement: A socket opens at the cloud's local stage on weir's upgrade

Against the cloud, run locally in its local stage from a checkout of the cloud, a socket opened at the upgrade's address with its header SHALL open, for a host attached by a code that the stage's member took.

#### Scenario: A socket opened
- **WHEN** weir attaches a host with a code that the stage's member took, and the test opens a socket at the upgrade's address with its header
- **THEN** the socket opens, with no subprotocol

#### Scenario: A statement sent again
- **WHEN** the test opens a second socket with the header of the first
- **THEN** the cloud answers 401 with the refusal `statement`, as it refuses a nonce it took before
