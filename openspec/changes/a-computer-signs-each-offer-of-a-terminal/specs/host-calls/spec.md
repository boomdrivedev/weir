## ADDED Requirements

### Requirement: An offer of a terminal's relay is signed by the host's key

weir SHALL sign an offer of a terminal's relay with the key kept for the `host.toml` at its caller's path, and give the host's public key and the signature. The signature SHALL be over `<word>.v1 terminal relay`, then the origin, relay, drive, place, member, browser's key, nonce, host's public key, relay's key and end as text, each after a NUL byte. weir SHALL refuse, by its name, a text that is empty or holds a NUL byte, and a key not of 65 bytes or a nonce not of 16.

#### Scenario: The example's offer
- **WHEN** weir signs the offer of the example that the cloud made for both ends of a relay, with the example's made-up host key
- **THEN** the signed bytes are the example's byte for byte, and the public key and the signature given are the example's

#### Scenario: An offer's field of no form
- **WHEN** a caller asks for an offer whose relay, drive, place, member or end is empty or holds a NUL byte, or whose browser's key, nonce or relay's key is one byte short or one byte long
- **THEN** weir refuses each, naming the field, and gives no signature

#### Scenario: An offer of a host with no key for the file
- **WHEN** a caller asks for an offer with a path where no `host.toml` is, and for a `host.toml` for which the key store keeps the key of another host
- **THEN** weir refuses the first, saying that the host is not attached, and the second, naming the file, and no part of a key's private half is in either error
