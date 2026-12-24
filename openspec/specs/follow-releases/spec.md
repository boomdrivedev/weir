# follow-releases Specification

## Purpose
A host's read of one follow's releases through `weir-attach`: the statement that the host's key signs over the drive, the follow and the repository, the request to the cloud's Worker, the answer weir gives, its refusals, its tries and the words it gives.

## Requirements

### Requirement: The read posts the follow's drive, its id and the repository

For the `host.toml` at the path its caller gives, weir SHALL post the body `drive`, `follow` and `repository`, each as its caller gives it, to `/host/v7/follow-releases` at the file's `cloud_origin`. Where no `host.toml` is at the path, weir SHALL refuse, saying that the host is not attached, and SHALL send nothing.

#### Scenario: A follow's read
- **WHEN** a caller reads the releases of `example/app` under the follow `3f2b8c1d-5e6a-4b7c-9d8e-0f1a2b3c4d5e` of the drive `7c9e6679-7425-40de-944b-e07fc1f90ae7`, for a host whose `host.toml` names the Worker's origin
- **THEN** the Worker receives one POST at `/host/v7/follow-releases` with the body `drive` `7c9e6679-7425-40de-944b-e07fc1f90ae7`, `follow` `3f2b8c1d-5e6a-4b7c-9d8e-0f1a2b3c4d5e` and `repository` `example/app`

#### Scenario: A read for a host that is not attached
- **WHEN** a caller reads a follow's releases with a path where no `host.toml` is
- **THEN** weir refuses, saying that the host is not attached, and no connection reaches the Worker

### Requirement: The read's statement signs the drive, the follow and the repository

Each try of the read SHALL carry `Authorization: <scheme> <key>.<time>.<nonce>.<signature>` in a sync token's form, signed by the key kept for the `host.toml`. The signature SHALL be over `<word>.v1 follow releases`, then the file's `cloud_origin`, the key's 32 bytes, the time's digits, the nonce's 16 bytes, the drive, the follow and the repository, each after a NUL byte.

#### Scenario: The read's statement
- **WHEN** weir forms the read's statement of RFC 8032's first test key at `https://cloud.example` for the drive `7c9e6679-7425-40de-944b-e07fc1f90ae7`, the follow `3f2b8c1d-5e6a-4b7c-9d8e-0f1a2b3c4d5e` and the repository `example/app`, with the word `example`, the scheme `ExampleHost`, the time 1796000000 and a nonce of 16 zero bytes
- **THEN** the header is `ExampleHost 11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo.1796000000.AAAAAAAAAAAAAAAAAAAAAA.<signature>`, and the signature verifies under the key over `example.v1 follow releases`, NUL, `https://cloud.example`, NUL, the key's 32 bytes, NUL, `1796000000`, NUL, 16 zero bytes, NUL, `7c9e6679-7425-40de-944b-e07fc1f90ae7`, NUL, `3f2b8c1d-5e6a-4b7c-9d8e-0f1a2b3c4d5e`, NUL and `example/app`

#### Scenario: A read signed by the key of its host.toml
- **WHEN** a caller reads a follow's releases for a host whose `host.toml` names the Worker's origin, at the time 1796000000
- **THEN** the request's header carries the key kept for that `host.toml` and the time `1796000000`, and its signature verifies under that key over the read's context of the Worker's origin, that time, the header's own nonce, the drive, the follow and the repository

### Requirement: A read not of its version is refused before any call

weir SHALL refuse, before any call, a drive, a follow or a repository that the request's schema of version 7 refuses: a drive not of 1 to 64 letters, digits, `_` or `-`, a follow that is not a version 4 UUID in lowercase, or a repository not of the form `owner/name`. The refusal SHALL name the field, and weir SHALL send nothing.

#### Scenario: A follow in upper case
- **WHEN** a caller reads the releases of `example/app` under the follow `3F2B8C1D-5E6A-4B7C-9D8E-0F1A2B3C4D5E`
- **THEN** weir refuses, naming `follow`, and no connection reaches the Worker

#### Scenario: A drive and a repository of another form
- **WHEN** a caller reads under a drive that holds a space, and a caller reads the repository `app` with no owner
- **THEN** weir refuses the first, naming `drive`, and the second, naming `repository`, and no connection reaches the Worker

### Requirement: The answer gives each component's head, moves and versions

weir SHALL read a 200 answer to the read as the repository, the follow's channel and each component, in the answer's order: the component's name, the channel's head by its index and its digest, each move by its index, its digest, its predecessor and its envelope, and each version by its version, its tag, its revision, its index, when it was published and its notes, the last tag and the commits, or none.

#### Scenario: A followed repository's releases
- **WHEN** the Worker answers a read of `example/app` with the channel `stable` and one component `web`, whose head is its second move, with two moves, the first with no predecessor, and two versions, the first with no notes and the second with the last tag `web-v0.42.0` and two commits
- **THEN** weir gives `example/app`, `stable` and the component `web` with that head, the two moves and the two versions in the answer's order, the second version's notes holding `web-v0.42.0` and the two commits in their order

#### Scenario: A channel that no promotion moved
- **WHEN** the Worker answers a read of `example/app` with the channel `edge` and no component
- **THEN** weir gives `example/app` and `edge` with no component

### Requirement: weir gives each move whole and checks none

weir SHALL give each move's envelope as the answer's text, whole, and SHALL check no move's signature and no chain of moves: the caller checks each move before it reports a version. weir SHALL keep nothing of the answer past the call.

#### Scenario: An envelope that no key signed
- **WHEN** the Worker answers a read with one move whose envelope is `eyJwYXlsb2FkX3R5cGUiOiJhcHBsaWNhdGlvbi92bmQuaW4tdG90bytqc29uIn0=`, which holds no signature
- **THEN** weir gives the move with that envelope, byte for byte as the answer gave it

### Requirement: An answer that does not answer the read fails it

weir SHALL fail the read, naming the follow releases call, where its 200 answer is not one that the answer's schema of version 7 takes once each property that it lacks is left out, where it names a repository other than the one asked, in any case, or where a version's publish time does not read as RFC 3339. Such a failure SHALL not be tried again.

#### Scenario: Another repository named
- **WHEN** the Worker answers a read of `example/app` with 200 and the repository `example/other`
- **THEN** one request reached the Worker, and the call fails, naming the follow releases call, `example/other` and `example/app`

#### Scenario: The repository in another case
- **WHEN** the Worker answers a read of `example/app` with 200 and the repository `Example/App`
- **THEN** weir gives the answer, with the repository `Example/App`

#### Scenario: An answer of another form
- **WHEN** the Worker answers a read with 200 and a body whose one version lacks `notes`
- **THEN** one request reached the Worker, and the call fails, naming the follow releases call

### Requirement: A refusal of the read comes back in its own words

Where the Worker answers the read with a status other than 200, 429, 502, 503 and 504, weir SHALL fail it at once, with no further try, naming the follow releases call, the status, and the refusal's `refused` and `words` as the Worker gave them, as a failure that its caller does not try again.

#### Scenario: A follow that does not stand
- **WHEN** the Worker answers a read 404 with `{"refused": "follow", "words": "the drive holds no follow that stands by this id; ask again once the follow stands"}`
- **THEN** one request reached the Worker, and the call fails, naming the follow releases call, 404, `follow` and those words, as a failure that its caller does not try again

#### Scenario: A repository that the follow does not read
- **WHEN** the Worker answers a read 404 with `{"refused": "repository", "words": "the follow reads no repository of this name"}`
- **THEN** one request reached the Worker, and the call fails, naming the follow releases call, 404, `repository` and those words

#### Scenario: A removed host's read
- **WHEN** the Worker answers a read 401 with `{"refused": "removed", "words": "The host was removed."}`
- **THEN** one request reached the Worker, and the call fails, naming the follow releases call, 401, `removed` and those words

### Requirement: The read tries again under the token calls' policy

The read SHALL try again as the sync token and forge token calls do, under the same policy, the same bound on its waits and the same reading of `Retry-After`, each try carrying a statement of its own under a fresh nonce. An answer of 503, as while the followed drive's releases are behind, or of 502, as while the cloud cannot reach the repository's forge, SHALL be tried again so, whatever its body.

#### Scenario: Releases not ready
- **WHEN** the Worker answers a read 503 with the refusal `behind`, then 200 with the repository's releases, with the test's policy of waits under 50 ms
- **THEN** the call gives the releases, and two requests reached the Worker, whose statements' nonces differ and each verify under the host's key

#### Scenario: A forge that does not answer to the end
- **WHEN** the Worker answers each try of a read 502 with the refusal `unreachable`, with the test's policy of three tries and waits under 50 ms
- **THEN** three requests reached the Worker, and the call fails, naming the follow releases call, 502 and its three tries, as a failure that its caller may try again later

### Requirement: The read runs to the family's limit and its caller's halt

Each try of the read SHALL run no longer than `weir-bounded`'s `TRY_FOR`, and the read SHALL read its caller's halt before each try. A halted read SHALL send nothing more, and SHALL fail with `weir-bounded`'s words for a halted call.

#### Scenario: A halted read
- **WHEN** a caller reads a follow's releases with its halt set
- **THEN** no connection reaches the Worker, and the call fails with `weir-bounded`'s words for a halted call

### Requirement: No word of the read holds its credential

No error and no debug form of the read SHALL hold a key's private half, the read's statement or its signature.

#### Scenario: A refused read's error
- **WHEN** a read is refused 401 with `{"refused": "statement", "words": "The statement was not taken."}`
- **THEN** the error's text and debug form hold no part of the signature or the nonce of the `Authorization` header that the Worker received
