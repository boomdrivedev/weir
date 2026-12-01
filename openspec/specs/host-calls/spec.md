# host-calls Specification

## Purpose
A host's calls to the cloud's Worker, version 1: the statement that the host's key signs, the attach, the sync token and the forge token calls, the words their caller gives, the limit of each try, and how a refused call is told.

## Requirements

### Requirement: The caller gives the calls' first word and scheme

Each call SHALL take from its caller the first word of the statement's context and the scheme of the `Authorization` header, a fixed part of host calls version 1. weir SHALL name neither. It SHALL refuse a word that is not lowercase letters and digits starting with a letter, or a scheme that is not letters and digits starting with a letter, naming it, before any call.

#### Scenario: A word with a space
- **WHEN** a caller asks for a sync token with the word `ex ample`
- **THEN** weir refuses, naming the word, and sends nothing

### Requirement: A statement is the key's signature over the call's context

A sync token's and a forge token's ask SHALL carry `Authorization: <scheme> <key>.<time>.<nonce>.<signature>`: the public key's 32 bytes, the caller's time in whole Unix seconds as digits, 16 random bytes, and the Ed25519 signature, each byte field in base64url with no padding. The signature SHALL be over `<word>.v1 <name>`, then the origin, the key's bytes, the time's digits, the nonce's bytes and what the call asks for, each after a NUL byte.

#### Scenario: A sync token's statement
- **WHEN** weir forms the statement of RFC 8032's first test key for the store `test_atlas` at `https://cloud.example`, the word `example`, the scheme `ExampleHost`, the time 1796000000 and a nonce of 16 zero bytes
- **THEN** the header is `ExampleHost 11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo.1796000000.AAAAAAAAAAAAAAAAAAAAAA.<signature>`, and the signature verifies under the key over `example.v1 sync`, NUL, `https://cloud.example`, NUL, the key's 32 bytes, NUL, `1796000000`, NUL, 16 zero bytes, NUL and `test_atlas`

#### Scenario: A forge token's context
- **WHEN** weir forms the statement of a forge token's ask for `example/app`
- **THEN** its context's name is `forge token`, and its last field is `example/app`

#### Scenario: A fresh nonce for each statement
- **WHEN** weir forms two statements with the same key, origin, time and store
- **THEN** their nonces differ

### Requirement: No field of a context holds a NUL byte

weir SHALL refuse, before any call, a store id or a repository that is empty or holds a NUL byte, naming it, so that no field of a context can end early.

#### Scenario: A store id with a NUL byte
- **WHEN** a caller asks for a sync token of a store whose id holds a NUL byte
- **THEN** weir refuses, naming the store, and sends nothing

### Requirement: An attach sends the code, the key, the machine and the key's signature

An attach SHALL post to `<origin>/host/v1/attach` with `Authorization: Bearer <code>` and the body `key`, `machine` and `signature`. The signature SHALL be the key's over `<word>.v1 attach`, then the origin, `sha256:` and the lowercase hex of the SHA-256 digest of the code's bytes, and the key's 32 bytes, each after a NUL byte. The caller SHALL give the machine's name, 1 to 255 characters.

#### Scenario: The attach's body and signature
- **WHEN** weir attaches with the code `bda1.acct.code.secret` to `https://cloud.example` with the word `example` and the machine `studio`
- **THEN** the Worker receives `Bearer bda1.acct.code.secret`, the key in base64url, `studio`, and a signature that verifies over `example.v1 attach`, NUL, `https://cloud.example`, NUL, `sha256:cedec921e8cca17a5784562d25ee01702d7db4329d8ede993eb85c2a3e77a348`, NUL and the key's 32 bytes

#### Scenario: A code that cannot be sent
- **WHEN** a caller attaches with an empty code, or one that holds a space or a control character
- **THEN** weir refuses, saying that the code cannot be sent, with none of the code's bytes in its words, and sends nothing

### Requirement: An attach's answer is the host's attachment

weir SHALL read a 200 answer to an attach as the host, its account and the account's drives, and give the attachment with the cloud's origin. It SHALL refuse an answer whose host is not the id of the key it sent, naming both ids.

#### Scenario: An attach answered
- **WHEN** the Worker answers an attach with the key's own host id, the account `acct-1` and the drives `atlas` and `boreas`
- **THEN** weir gives an attachment of that host, account, origin and drives, in that order

#### Scenario: Another host named
- **WHEN** the Worker answers an attach with a host id that is not the key's
- **THEN** weir refuses the answer, naming both ids

### Requirement: The sync token and forge token calls send their one field

A sync token's ask SHALL post the body `store` to `<origin>/host/v1/sync-token`, and a forge token's ask the body `repository`, an `owner/name`, to `<origin>/host/v1/forge-token`, each under a fresh statement for what it asks. weir SHALL refuse, before any call, a repository that is not of the form `owner/name`.

#### Scenario: A forge token's ask
- **WHEN** weir asks for a forge token of `example/app`
- **THEN** the Worker receives the body `{"repository":"example/app"}` under a statement whose last field is `example/app`

#### Scenario: A forge token given
- **WHEN** the Worker answers a forge token's ask with 200, the repository, a token and its end
- **THEN** weir gives the token and its end to its caller, and keeps neither

### Requirement: A refused call names the Worker's check

Where the Worker answers other than 200, weir SHALL fail the call, naming the call, the status, and the answer's `refused` and `words` where its body is a refusal. Where a 200 answer is not of its call's answer, weir SHALL fail the call, naming it. weir SHALL follow no redirect.

#### Scenario: A statement refused
- **WHEN** the Worker answers a sync token's ask with 401 and `{"refused": "statement", "words": "The statement was not taken."}`
- **THEN** the call fails, naming the sync token call, 401, `statement` and the words

#### Scenario: An answer of another form
- **WHEN** the Worker answers a sync token's ask with 200 and a body that lacks `expires_at`
- **THEN** the call fails, naming the sync token call

### Requirement: Each try runs to the family's limit and its caller's halt

Each call SHALL make one try, which SHALL run no longer than `weir-bounded`'s `TRY_FOR`. A call whose caller's halt is set SHALL send nothing. A try past its limit, or one that reaches no Worker, SHALL fail with words that name the call and the origin. weir SHALL try no call twice.

#### Scenario: A Worker that never answers
- **WHEN** a call's try, given a limit of 300 ms for the test, reaches a server that takes the connection and never answers
- **THEN** it fails within five seconds, with `weir-bounded`'s words for a call stopped at its limit, naming the call, the origin and `300ms`

#### Scenario: A halted call
- **WHEN** a caller asks for a sync token with its halt set
- **THEN** no connection reaches the server, and the call fails with `weir-bounded`'s words for a halted call

#### Scenario: No Worker at the origin
- **WHEN** a call is made to an origin where nothing listens
- **THEN** it fails once, naming the call and the origin, and says that the Worker was not reached

### Requirement: No word of a call holds a credential

weir SHALL write no code, statement, signature or token into an error, a debug form or any text that it gives, and SHALL write no line of its own.

#### Scenario: A refused attach's error
- **WHEN** an attach with the code `bda1.acct.code.secret` is refused 401 with `code`
- **THEN** the error's text and debug form hold no part of `secret`, and no signature or statement
