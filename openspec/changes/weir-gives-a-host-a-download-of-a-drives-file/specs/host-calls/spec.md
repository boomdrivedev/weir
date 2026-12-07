# Spec Delta

## ADDED Requirements

### Requirement: An ask for downloads posts a store's files on its sync token

An ask for downloads SHALL post the body `store` and `files`, each file by its `fingerprint` and `size` in the order its caller gives, to `/host/v1/file-downloads` at the `cloud_origin` of the `host.toml` at the path its caller gives, with `Authorization: Bearer <token>`, the sync token that its caller holds. The body's `store` SHALL be the token's store, and the ask SHALL carry no statement. Where no `host.toml` is at the path, weir SHALL send nothing.

#### Scenario: An ask for two downloads
- **WHEN** a caller holding the sync token `bds1.abc` of the store `test_atlas` asks for the downloads of two files
- **THEN** the Worker receives one POST at `/host/v1/file-downloads` with `Authorization: Bearer bds1.abc` and the body `store` `test_atlas` and `files` the two files, in the order given

#### Scenario: Downloads asked for a host that is not attached
- **WHEN** a caller asks for downloads with a path where no `host.toml` is
- **THEN** weir refuses, saying that the host is not attached, and sends nothing

### Requirement: An ask for downloads not of its version is refused before any call

weir SHALL refuse, before any call, an ask for downloads of no file, of more than 64 files, of a file whose fingerprint is not 64 lowercase hexadecimal characters, or of a file whose size is past 9007199254740991. The refusal SHALL name the body's fault and none of its values, and weir SHALL send nothing.

#### Scenario: Too many downloads asked
- **WHEN** a caller asks for the downloads of 65 files
- **THEN** weir refuses, naming the file downloads call's body, and no connection reaches the Worker

#### Scenario: A download's fingerprint in upper case asked
- **WHEN** a caller asks for the download of one file whose fingerprint holds an upper-case letter
- **THEN** weir refuses, naming the file downloads call's body and not the fingerprint, and no connection reaches the Worker

### Requirement: A downloads answer gives each file's download or not held, in the order asked

weir SHALL read a 200 answer to an ask for downloads as each file asked, in the order asked: held, with its download's URL and the URL's end, or not held. It SHALL fail the call, naming it, where the answer names another store, other files or another order, a file held that lacks its URL or its end, a file not held with a URL, or an end not in RFC 3339.

#### Scenario: A file given for download
- **WHEN** the Worker answers an ask for one file of 5 bytes with `held` true, a URL and `expires_at` `2026-12-01T10:15:00Z`
- **THEN** weir gives the file's download, with that URL and that end

#### Scenario: A file not held for download
- **WHEN** the Worker answers an ask for one file with `held` false and no URL
- **THEN** weir gives the file as not held

#### Scenario: Downloads answered in another order
- **WHEN** the Worker answers an ask for two files with the same two files in the other order
- **THEN** the call fails, naming the file downloads call

#### Scenario: A held file with no URL
- **WHEN** the Worker answers an ask for one file with `held` true and no URL
- **THEN** the call fails, naming the file downloads call

### Requirement: weir fetches no file's bytes

weir SHALL make no request to a download's URL. Its caller SHALL get each file's bytes by the URL that weir gives.

#### Scenario: A download given and not fetched
- **WHEN** the Worker answers an ask for one file with `held` true and a URL at a second server that the test serves
- **THEN** weir gives the download, and no connection reaches the second server

### Requirement: The file downloads call tries again under the token calls' policy

The file downloads call SHALL try again as the sync token and forge token calls do, under the same policy, the same bound on its waits and the same reading of `Retry-After`, each try sending the same sync token.

#### Scenario: A busy Worker asked for downloads
- **WHEN** the Worker answers an ask for downloads 503, then 200 with the file not held
- **THEN** the call gives the file as not held, and two requests reached the Worker, each with the same `Authorization`

### Requirement: No word of a download holds its credential

The debug form of a downloads answer SHALL show its store and each file's fingerprint, size, whether it is held and its URL's end, and no URL. No error and no debug form of an ask for downloads SHALL hold its sync token or a URL.

#### Scenario: A downloads answer's debug form
- **WHEN** weir gives a downloads answer whose file is held, with a URL that holds `X-Amz-Signature=feedface`
- **THEN** its debug form holds the file's fingerprint and end, and no part of the URL

#### Scenario: A refused download ask's error
- **WHEN** an ask for downloads on the sync token `bds1.secret` is refused 401 with `token`
- **THEN** the error's text and debug form hold no part of `secret`

## MODIFIED Requirements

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

#### Scenario: A download's token refused
- **WHEN** the Worker answers an ask for downloads 401 with the refusal `token`
- **THEN** one request reached the Worker, and the call fails naming the file downloads call, 401 and `token`, as a failure that its caller does not try again

#### Scenario: A store refused downloads
- **WHEN** the Worker answers an ask for downloads 404 with the refusal `store`
- **THEN** one request reached the Worker, and the call fails naming the file downloads call, 404 and `store`, as a failure that its caller does not try again
