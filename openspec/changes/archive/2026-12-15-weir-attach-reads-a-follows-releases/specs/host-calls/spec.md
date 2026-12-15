# Spec Delta

## MODIFIED Requirements

### Requirement: The caller gives the calls' first word and scheme

Each call SHALL take from its caller the first word of the statement's context and the scheme of the `Authorization` header, a fixed part of the statement's form, version 1, at every version of host calls. weir SHALL name neither. It SHALL refuse a word that is not lowercase letters and digits starting with a letter, or a scheme that is not letters and digits starting with a letter, naming it, before any call.

#### Scenario: A word with a space
- **WHEN** a caller asks for a sync token with the word `ex ample`
- **THEN** weir refuses, naming the word, and sends nothing

### Requirement: An attach sends the code, the key, the machine and the key's signature

An attach SHALL post to `<origin>/host/v3/attach` with `Authorization: Bearer <code>` and the body `key`, `machine` and `signature`. The signature SHALL be the key's over `<word>.v1 attach`, then the origin, `sha256:` and the lowercase hex of the SHA-256 digest of the code's bytes, and the key's 32 bytes, each after a NUL byte. The caller SHALL give the machine's name, 1 to 255 characters.

#### Scenario: The attach's body and signature
- **WHEN** weir attaches with the code `bda1.acct.code.secret` to `https://cloud.example` with the word `example` and the machine `studio`
- **THEN** the Worker receives `Bearer bda1.acct.code.secret`, the key in base64url, `studio`, and a signature that verifies over `example.v1 attach`, NUL, `https://cloud.example`, NUL, `sha256:cedec921e8cca17a5784562d25ee01702d7db4329d8ede993eb85c2a3e77a348`, NUL and the key's 32 bytes

#### Scenario: A code that cannot be sent
- **WHEN** a caller attaches with an empty code, or one that holds a space or a control character
- **THEN** weir refuses, saying that the code cannot be sent, with none of the code's bytes in its words, and sends nothing

### Requirement: An attach's answer is the host's attachment

weir SHALL read a 200 answer to an attach as the host, its account and the account's drives, each with the stores that the answer gives it, and give the attachment with the cloud's origin. It SHALL refuse an answer whose host is not the id of the key it sent, naming both ids.

#### Scenario: An attach answered
- **WHEN** the Worker answers an attach with the key's own host id, the account `acct-1`, the drive `atlas` with the stores `notes` and `ledger`, and the drive `boreas` with no store
- **THEN** weir gives an attachment of that host, account, origin and drives, in that order, `atlas` holding the stores `notes` and `ledger` in that order and `boreas` an empty list of stores

#### Scenario: Another host named
- **WHEN** the Worker answers an attach with a host id that is not the key's
- **THEN** weir refuses the answer, naming both ids

### Requirement: The sync token and forge token calls send their one field

A sync token's ask SHALL post the body `store` to `<origin>/host/v3/sync-token`, and a forge token's ask the body `repository`, an `owner/name`, to `<origin>/host/v3/forge-token`, each under a fresh statement for what it asks. weir SHALL refuse, before any call, a repository that is not of the form `owner/name`.

#### Scenario: A forge token's ask
- **WHEN** weir asks for a forge token of `example/app`
- **THEN** the Worker receives the body `{"repository":"example/app"}` at `/host/v3/forge-token`, under a statement whose last field is `example/app`

#### Scenario: A forge token given
- **WHEN** the Worker answers a forge token's ask with 200, the repository, a token and its end
- **THEN** weir gives the token and its end to its caller, and keeps neither

### Requirement: An ask for uploads posts a store's files on its sync token

An ask for uploads SHALL post the body `store` and `files`, each file by its `fingerprint` and `size` in the order its caller gives, to `/host/v3/file-uploads` at the `cloud_origin` of the `host.toml` at the path its caller gives, with `Authorization: Bearer <token>`, the sync token that its caller holds. The body's `store` SHALL be the token's store, and the ask SHALL carry no statement. Where no `host.toml` is at the path, weir SHALL send nothing.

#### Scenario: An ask for two files
- **WHEN** a caller holding the sync token `bds1.abc` of the store `test_atlas` asks for the uploads of two files
- **THEN** the Worker receives one POST at `/host/v3/file-uploads` with `Authorization: Bearer bds1.abc` and the body `store` `test_atlas` and `files` the two files, in the order given

#### Scenario: Uploads asked for a host that is not attached
- **WHEN** a caller asks for uploads with a path where no `host.toml` is
- **THEN** weir refuses, saying that the host is not attached, and sends nothing

### Requirement: An ask for downloads posts a store's files on its sync token

An ask for downloads SHALL post the body `store` and `files`, each file by its `fingerprint` and `size` in the order its caller gives, to `/host/v3/file-downloads` at the `cloud_origin` of the `host.toml` at the path its caller gives, with `Authorization: Bearer <token>`, the sync token that its caller holds. The body's `store` SHALL be the token's store, and the ask SHALL carry no statement. Where no `host.toml` is at the path, weir SHALL send nothing.

#### Scenario: An ask for two downloads
- **WHEN** a caller holding the sync token `bds1.abc` of the store `test_atlas` asks for the downloads of two files
- **THEN** the Worker receives one POST at `/host/v3/file-downloads` with `Authorization: Bearer bds1.abc` and the body `store` `test_atlas` and `files` the two files, in the order given

#### Scenario: Downloads asked for a host that is not attached
- **WHEN** a caller asks for downloads with a path where no `host.toml` is
- **THEN** weir refuses, saying that the host is not attached, and sends nothing
