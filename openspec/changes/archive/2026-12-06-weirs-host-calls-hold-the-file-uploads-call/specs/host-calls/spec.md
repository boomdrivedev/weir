# Spec Delta

## ADDED Requirements

### Requirement: An ask for uploads posts a store's files on its sync token

An ask for uploads SHALL post the body `store` and `files`, each file by its `fingerprint` and `size` in the order its caller gives, to `/host/v1/file-uploads` at the `cloud_origin` of the `host.toml` at the path its caller gives, with `Authorization: Bearer <token>`, the sync token that its caller holds. The body's `store` SHALL be the token's store, and the ask SHALL carry no statement. Where no `host.toml` is at the path, weir SHALL send nothing.

#### Scenario: An ask for two files
- **WHEN** a caller holding the sync token `bds1.abc` of the store `test_atlas` asks for the uploads of two files
- **THEN** the Worker receives one POST at `/host/v1/file-uploads` with `Authorization: Bearer bds1.abc` and the body `store` `test_atlas` and `files` the two files, in the order given

#### Scenario: Uploads asked for a host that is not attached
- **WHEN** a caller asks for uploads with a path where no `host.toml` is
- **THEN** weir refuses, saying that the host is not attached, and sends nothing

### Requirement: An ask for uploads not of its version is refused before any call

weir SHALL refuse, before any call, an ask for uploads of no file, of more than 64 files, or of a file whose fingerprint is not 64 lowercase hexadecimal characters. The refusal SHALL name the body's fault and none of its values, and weir SHALL send nothing.

#### Scenario: Too many files asked
- **WHEN** a caller asks for the uploads of 65 files
- **THEN** weir refuses, naming the file uploads call's body, and no connection reaches the Worker

#### Scenario: A fingerprint in upper case asked
- **WHEN** a caller asks for the upload of one file whose fingerprint holds an upper-case letter
- **THEN** weir refuses, naming the file uploads call's body and not the fingerprint, and no connection reaches the Worker

### Requirement: An uploads answer gives each file held or its upload, in the order asked

weir SHALL read a 200 answer to an ask for uploads as each file asked, in the order asked: held, or not held with its upload's URL, the headers that its upload sends and the URL's end. It SHALL fail the call, naming it, where the answer names another store, other files or another order, a file not held that lacks its URL, its headers or its end, a file held with a URL, or an end not in RFC 3339.

#### Scenario: A file not held
- **WHEN** the Worker answers an ask for one file of 5 bytes with `held` false, a URL, the headers `content-length` `5` and `x-amz-checksum-sha256` `LPJNul+wow4m6DsqxbninhsWHlwfp0JecwQzYpOLmCQ=`, and `expires_at` `2026-12-01T10:15:00Z`
- **THEN** weir gives the file as not held, with that URL, those two headers and that end

#### Scenario: A file held
- **WHEN** the Worker answers an ask for one file with `held` true and no URL
- **THEN** weir gives the file as held

#### Scenario: Files answered in another order
- **WHEN** the Worker answers an ask for two files with the same two files in the other order
- **THEN** the call fails, naming the file uploads call

#### Scenario: A file not held with no URL
- **WHEN** the Worker answers an ask for one file with `held` false and no URL
- **THEN** the call fails, naming the file uploads call

### Requirement: weir sends no file's bytes

weir SHALL make no request to an upload's URL. Its caller SHALL send each file's bytes by the URL and the headers that weir gives.

#### Scenario: An upload given and not made
- **WHEN** the Worker answers an ask for one file with `held` false and a URL at a second server that the test serves
- **THEN** weir gives the upload, and no connection reaches the second server

### Requirement: The file uploads call tries again under the token calls' policy

The file uploads call SHALL try again as the sync token and forge token calls do, under the same policy, the same bound on its waits and the same reading of `Retry-After`, each try sending the same sync token.

#### Scenario: A busy Worker asked for uploads
- **WHEN** the Worker answers an ask for uploads 503, then 200 with the file held
- **THEN** the call gives the file as held, and two requests reached the Worker, each with the same `Authorization`

### Requirement: No word of an upload holds its credential

The debug form of an uploads answer SHALL show its store and each file's fingerprint, size, whether it is held and its URL's end, and no URL. No error and no debug form of an ask for uploads SHALL hold its sync token or a URL.

#### Scenario: An uploads answer's debug form
- **WHEN** weir gives an uploads answer whose file is not held, with a URL that holds `X-Amz-Signature=feedface`
- **THEN** its debug form holds the file's fingerprint and end, and no part of the URL

#### Scenario: A refused ask's error
- **WHEN** an ask for uploads on the sync token `bds1.secret` is refused 401 with `token`
- **THEN** the error's text and debug form hold no part of `secret`

## MODIFIED Requirements

### Requirement: A refused call names the Worker's check

Where the Worker answers other than 200, weir SHALL fail the call, naming the call, the status, and the answer's `refused` and `words` where its body is a refusal. Where a 200 answer is not of its call's answer, weir SHALL fail the call, naming it. weir SHALL follow no redirect.

#### Scenario: A statement refused
- **WHEN** the Worker answers a sync token's ask with 401 and `{"refused": "statement", "words": "The statement was not taken."}`
- **THEN** the call fails, naming the sync token call, 401, `statement` and the words

#### Scenario: An answer of another form
- **WHEN** the Worker answers a sync token's ask with 200 and a body that lacks `expires_at`
- **THEN** the call fails, naming the sync token call

#### Scenario: A removed host's ask
- **WHEN** the Worker answers a sync token's ask with 401 and `{"refused": "removed", "words": "The host was removed."}`
- **THEN** the call fails, naming the sync token call, 401, `removed` and the words

### Requirement: An answer that refuses the call is never tried again

An answer of any status other than 200, 429, 502, 503 and 504 SHALL end the call at once, with no further try, as SHALL a 200 answer that weir does not read. A refusal of the host, its key, its statement or its drive SHALL never be tried again.

#### Scenario: A refusal tried once
- **WHEN** the Worker answers a sync token's ask 401 with the refusal `statement`
- **THEN** one request reached the Worker, and the call fails naming 401 and `statement`, as a failure that its caller does not try again

#### Scenario: A server's error tried once
- **WHEN** the Worker answers a forge token's ask 500
- **THEN** one request reached the Worker, and the call fails naming 500

#### Scenario: A token refused
- **WHEN** the Worker answers an ask for uploads 401 with the refusal `token`
- **THEN** one request reached the Worker, and the call fails naming the file uploads call, 401 and `token`, as a failure that its caller does not try again
