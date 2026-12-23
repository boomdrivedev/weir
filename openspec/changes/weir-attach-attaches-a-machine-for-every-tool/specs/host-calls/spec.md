# Spec Delta

## ADDED Requirements

### Requirement: An ask for a sign-in code sends the machine's name alone

An ask for a sign-in code SHALL post the body `machine`, the name that its caller gives, 1 to 255 characters, to `<origin>/host/v7/sign-in-code`, with no `Authorization` header. weir SHALL give the answer's code, confirm page's address, link and lapse, and SHALL keep its secret and its interval for the asks that follow. It SHALL refuse an answer whose address or link is not at the origin asked, naming both origins.

#### Scenario: A sign-in code asked for
- **WHEN** weir asks a Worker for a sign-in code for the machine `studio`
- **THEN** the Worker receives one POST at `/host/v7/sign-in-code` with the body `{"machine":"studio"}` and no `Authorization` header, and weir gives the code, the address, the link and the lapse that it answers

#### Scenario: A confirm page at another origin
- **WHEN** the Worker answers an ask for a sign-in code with an address at `https://other.example`
- **THEN** the call fails, naming the sign-in code call, `https://other.example` and the origin asked

### Requirement: An ask for a sign-in's attach code sends its secret alone

An ask for the attach code of a sign-in SHALL post the body `secret`, the sign-in code's own, to `<origin>/host/v7/attach-code`, with no `Authorization` header. weir SHALL read a 200 answer whose `code` is null as a sign-in that waits, and one with a `code` as the attach code.

#### Scenario: A sign-in that waits
- **WHEN** the Worker answers the ask with 200 and a null `code`
- **THEN** the Worker received one POST at `/host/v7/attach-code` with the sign-in's secret as its body's one field and no `Authorization` header, and weir reads that the sign-in waits

#### Scenario: A sign-in confirmed
- **WHEN** the Worker answers the ask with 200 and an attach code
- **THEN** weir reads that attach code

### Requirement: The two sign-in calls try again under the token calls' policy

An ask for a sign-in code and an ask for a sign-in's attach code SHALL each try again as a sync token's ask does, under the same policy, limit and halt. A refusal of either SHALL end the call at once.

#### Scenario: A busy Worker at a sign-in
- **WHEN** the Worker answers an ask for a sign-in code 503, then 200 with a code
- **THEN** the call gives the code, and two requests reached the Worker

#### Scenario: A sign-in code that lapsed
- **WHEN** the Worker answers an ask for a sign-in's attach code 403 with the refusal `lapsed`
- **THEN** one request reached the Worker, and the call fails, naming the attach code call, 403, `lapsed` and the refusal's words

### Requirement: No word of a sign-in holds its secret

No error, debug form or text that weir gives SHALL hold a sign-in's secret or an attach code, or any part of either. weir SHALL give a sign-in code and its link to its caller alone, and SHALL print neither.

#### Scenario: The words of a sign-in that fails
- **WHEN** each of the two sign-in calls is refused, is answered with a body of another form and reaches no Worker, and weir writes each error and the debug form of a sign-in that waits
- **THEN** none of the texts holds the secret, the attach code or its last part

### Requirement: An answer that its version gained a property for is read

weir SHALL read an answer, and a refusal, of a call by its body's file, leaving out each property that the pinned file lacks, at any depth, and SHALL hold the rest to the file. It SHALL hold each request that it sends to the file closed.

#### Scenario: A property that the pinned version lacks
- **WHEN** the Worker answers a sync token's ask with 200 and an answer that its schema takes but for a property `colour` that the version lacks
- **THEN** the call gives the token

#### Scenario: A refusal with a property that the pinned version lacks
- **WHEN** the Worker answers an attach 403 with the refusal `removed`, its words and a property `colour`
- **THEN** the call fails, naming the attach, 403, `removed` and the words

## MODIFIED Requirements

### Requirement: An attach sends the code, the key, the machine and the key's signature

An attach SHALL post to `<origin>/host/v7/attach` with `Authorization: Bearer <code>` and the body `key`, `machine` and `signature`. The signature SHALL be the key's over `<word>.v1 attach`, then the origin, `sha256:` and the lowercase hex of the SHA-256 digest of the code's bytes, and the key's 32 bytes, each after a NUL byte. The caller SHALL give the machine's name, 1 to 255 characters.

#### Scenario: The attach's body and signature
- **WHEN** weir attaches with the code `bda1.acct.code.secret` to `https://cloud.example` with the word `example` and the machine `studio`
- **THEN** the Worker receives `Bearer bda1.acct.code.secret` at `/host/v7/attach`, the key in base64url, `studio`, and a signature that verifies over `example.v1 attach`, NUL, `https://cloud.example`, NUL, `sha256:cedec921e8cca17a5784562d25ee01702d7db4329d8ede993eb85c2a3e77a348`, NUL and the key's 32 bytes

#### Scenario: A code that cannot be sent
- **WHEN** a caller attaches with an empty code, or one that holds a space or a control character
- **THEN** weir refuses, saying that the code cannot be sent, with none of the code's bytes in its words, and sends nothing

### Requirement: The sync token and forge token calls send their one field

A sync token's ask SHALL post the body `store` to `<origin>/host/v7/sync-token`, and a forge token's ask the body `repository`, an `owner/name`, to `<origin>/host/v7/forge-token`, each under a fresh statement for what it asks. weir SHALL refuse, before any call, a repository that is not of the form `owner/name`.

#### Scenario: A forge token's ask
- **WHEN** weir asks for a forge token of `example/app`
- **THEN** the Worker receives the body `{"repository":"example/app"}` at `/host/v7/forge-token`, under a statement whose last field is `example/app`

#### Scenario: A forge token given
- **WHEN** the Worker answers a forge token's ask with 200, the repository, a token and its end
- **THEN** weir gives the token and its end to its caller, and keeps neither

### Requirement: An ask for uploads posts a store's files on its sync token

An ask for uploads SHALL post the body `store` and `files`, each file by its `fingerprint` and `size` in the order its caller gives, to `/host/v7/file-uploads` at the `cloud_origin` of the `host.toml` at the path its caller gives, with `Authorization: Bearer <token>`, the sync token that its caller holds. The body's `store` SHALL be the token's store, and the ask SHALL carry no statement. Where no `host.toml` is at the path, weir SHALL send nothing.

#### Scenario: An ask for two files
- **WHEN** a caller holding the sync token `bds1.abc` of the store `test_atlas` asks for the uploads of two files
- **THEN** the Worker receives one POST at `/host/v7/file-uploads` with `Authorization: Bearer bds1.abc` and the body `store` `test_atlas` and `files` the two files, in the order given

#### Scenario: Uploads asked for a host that is not attached
- **WHEN** a caller asks for uploads with a path where no `host.toml` is
- **THEN** weir refuses, saying that the host is not attached, and sends nothing

### Requirement: An ask for downloads posts a store's files on its sync token

An ask for downloads SHALL post the body `store` and `files`, each file by its `fingerprint` and `size` in the order its caller gives, to `/host/v7/file-downloads` at the `cloud_origin` of the `host.toml` at the path its caller gives, with `Authorization: Bearer <token>`, the sync token that its caller holds. The body's `store` SHALL be the token's store, and the ask SHALL carry no statement. Where no `host.toml` is at the path, weir SHALL send nothing.

#### Scenario: An ask for two downloads
- **WHEN** a caller holding the sync token `bds1.abc` of the store `test_atlas` asks for the downloads of two files
- **THEN** the Worker receives one POST at `/host/v7/file-downloads` with `Authorization: Bearer bds1.abc` and the body `store` `test_atlas` and `files` the two files, in the order given

#### Scenario: Downloads asked for a host that is not attached
- **WHEN** a caller asks for downloads with a path where no `host.toml` is
- **THEN** weir refuses, saying that the host is not attached, and sends nothing
