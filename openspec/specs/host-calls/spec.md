# host-calls Specification

## Purpose
A host's calls to the cloud's Worker, version 1: the statement that the host's key signs, the attach, the sync token and the forge token calls, the words their caller gives, the limit of each try, and how a refused call is told.

## Requirements

### Requirement: The caller gives the calls' first word and scheme

Each call SHALL take from its caller the first word of the statement's context and the scheme of the `Authorization` header, a fixed part of the statement's form, version 1, at every version of host calls. weir SHALL name neither. It SHALL refuse a word that is not lowercase letters and digits starting with a letter, or a scheme that is not letters and digits starting with a letter, naming it, before any call.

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

An attach SHALL post to `<origin>/host/v7/attach` with `Authorization: Bearer <code>` and the body `key`, `machine` and `signature`. The signature SHALL be the key's over `<word>.v1 attach`, then the origin, `sha256:` and the lowercase hex of the SHA-256 digest of the code's bytes, and the key's 32 bytes, each after a NUL byte. The caller SHALL give the machine's name, 1 to 255 characters.

#### Scenario: The attach's body and signature
- **WHEN** weir attaches with the code `bda1.acct.code.secret` to `https://cloud.example` with the word `example` and the machine `studio`
- **THEN** the Worker receives `Bearer bda1.acct.code.secret` at `/host/v7/attach`, the key in base64url, `studio`, and a signature that verifies over `example.v1 attach`, NUL, `https://cloud.example`, NUL, `sha256:cedec921e8cca17a5784562d25ee01702d7db4329d8ede993eb85c2a3e77a348`, NUL and the key's 32 bytes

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

A sync token's ask SHALL post the body `store` to `<origin>/host/v7/sync-token`, and a forge token's ask the body `repository`, an `owner/name`, to `<origin>/host/v7/forge-token`, each under a fresh statement for what it asks. weir SHALL refuse, before any call, a repository that is not of the form `owner/name`.

#### Scenario: A forge token's ask
- **WHEN** weir asks for a forge token of `example/app`
- **THEN** the Worker receives the body `{"repository":"example/app"}` at `/host/v7/forge-token`, under a statement whose last field is `example/app`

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

#### Scenario: A removed host's ask
- **WHEN** the Worker answers a sync token's ask with 401 and `{"refused": "removed", "words": "The host was removed."}`
- **THEN** the call fails, naming the sync token call, 401, `removed` and the words

#### Scenario: A drive refused
- **WHEN** the Worker answers a sync token's ask with 404 and `{"refused": "drive", "words": "the host's account holds no drive by this id; ask for an identity of a drive of the host's account"}`
- **THEN** the call fails, naming the sync token call, 404, `drive` and the words, as a failure that its caller does not try again

### Requirement: Each try runs to the family's limit and its caller's halt

Each try of a call SHALL run no longer than `weir-bounded`'s `TRY_FOR`. A call SHALL read its caller's halt before each try, and the halt SHALL end a try in flight and a wait between tries at once. A halted call SHALL send nothing more, and SHALL fail with `weir-bounded`'s words for a halted call. A call whose last try ran past its limit, or reached no Worker, SHALL fail with words that name the call, the origin and how many tries it made.

#### Scenario: A Worker that never answers
- **WHEN** a sync token's ask, given a try limit of 300 ms and the test's policy of two tries with waits under 50 ms, reaches a server that takes each connection and never answers
- **THEN** two connections reach the server, and the call fails within five seconds with `weir-bounded`'s words for a call stopped at its limit, naming the call, the origin and `300ms`, and saying that it made two tries

#### Scenario: A halted call
- **WHEN** a caller asks for a sync token with its halt set
- **THEN** no connection reaches the server, and the call fails with `weir-bounded`'s words for a halted call

#### Scenario: A halt during a try
- **WHEN** a caller sets its halt 200 ms into a sync token's try that the server holds and never answers, the try's limit thirty seconds
- **THEN** the call fails within a second of the halt with `weir-bounded`'s words for a halted call, and no second connection reaches the server

#### Scenario: A halt during a wait
- **WHEN** a caller sets its halt during the wait that follows a 503 answer to a sync token's ask, the test's policy waiting ten seconds
- **THEN** the call fails within a second of the halt with `weir-bounded`'s words for a halted call, and one request reached the server

#### Scenario: No Worker at the origin
- **WHEN** a call is made, with the test's policy of three tries and waits under 50 ms, to an origin where nothing listens
- **THEN** it fails after three tries, naming the call, the origin and its three tries, and says that the Worker was not reached

### Requirement: No word of a call holds a credential

weir SHALL write no code, statement, signature or token into an error, a debug form or any text that it gives, and SHALL write no line of its own.

#### Scenario: A refused attach's error
- **WHEN** an attach with the code `bda1.acct.code.secret` is refused 401 with `code`
- **THEN** the error's text and debug form hold no part of `secret`, and no signature or statement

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

### Requirement: The sync token and forge token calls try again under one policy

The sync token and forge token calls SHALL try again after a try that reached no Worker, a try stopped at its limit, and an answer of 429, 502, 503 or 504, whatever its body. Between tries a call SHALL wait on an exponential backoff with jitter: after its n-th try, a wait drawn from 2^(n-1) seconds up to twice that, its base never past thirty seconds. A call SHALL make at most five tries, and the waits it draws SHALL add up to thirty seconds at most.

#### Scenario: A busy Worker
- **WHEN** the Worker answers a sync token's ask 503, then 200 with a token
- **THEN** the call gives the token, and two requests reached the Worker

#### Scenario: A Worker busy to the end
- **WHEN** the Worker answers each forge token's ask 502, with the test's policy of three tries and waits under 50 ms
- **THEN** three requests reached the Worker, and the call fails naming the forge token call, 502 and its three tries, as a failure that its caller may try again later

#### Scenario: The policy's waits
- **WHEN** the policy gives the wait after each try of a call, many times over
- **THEN** each wait after the first try lies from one second up to two, after the second from two up to four, after the third from four up to eight and after the fourth from eight up to sixteen, and after the fifth try the policy gives no wait

### Requirement: Each try carries a statement of its own

Each try of the sync token and forge token calls SHALL carry a statement of its own, signed with a fresh nonce, at the caller's time with the time the call has run added, so that the cloud, which refuses a nonce it took before, takes each try.

#### Scenario: Two tries, two statements
- **WHEN** the Worker answers a sync token's ask 503, then 200 with a token
- **THEN** the two requests carry statements whose nonces differ, each verifies under the host's key, and the second's time is no earlier than the first's

### Requirement: A call waits as long as the cloud's Retry-After names

Where an answer that the policy tries again carries `Retry-After` in whole seconds, the call SHALL wait no less than that before its next try. Where it names more than thirty seconds, the call SHALL make no further try, and SHALL fail at once, naming the status and the wait the cloud asked for. A `Retry-After` in any other form SHALL be read as absent.

#### Scenario: A wait the cloud names
- **WHEN** the Worker answers a sync token's ask 429 with `Retry-After: 1`, then 200 with a token, with the test's policy of waits under 50 ms
- **THEN** the second request reaches the Worker no sooner than one second after the first answer, and the call gives the token

#### Scenario: A wait past the bound
- **WHEN** the Worker answers a sync token's ask 503 with `Retry-After: 120`
- **THEN** one request reached the Worker, and the call fails at once, naming 503 and the 120 seconds asked for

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

### Requirement: The attach makes one try

The attach SHALL make one try, whatever its failure, since its code works once and a person runs the attach again. It SHALL read its caller's halt and stop at its limit as every call does.

#### Scenario: An attach answered 503
- **WHEN** the Worker answers an attach 503
- **THEN** one request reached the Worker, and the attach fails naming the attach and 503

### Requirement: Each call runs on its caller's runtime

Each call SHALL be async, and SHALL run on its caller's tokio runtime, of one thread or of several. `weir-attach` SHALL start no runtime and no thread of its own, and SHALL run no part of a call as a blocking task of its own.

#### Scenario: A call on a runtime of one thread
- **WHEN** a caller asks for a sync token on a tokio runtime of one thread, and the Worker answers 200 with a token
- **THEN** the call gives the token

#### Scenario: The crate starts no runtime
- **WHEN** every source file under `crates/weir-attach/src` is read
- **THEN** none of them holds `Runtime::new`, `runtime::Builder`, `block_on`, `spawn_blocking`, `thread::spawn` or `thread::Builder`

### Requirement: An answer is read to 64 KiB

weir SHALL read at most 64 KiB of an answer. A longer answer SHALL fail the call, naming the limit, and SHALL not be tried again.

#### Scenario: An answer past 64 KiB
- **WHEN** the Worker answers a sync token's ask 200 with a body of 65 KiB
- **THEN** one request reached the Worker, and the call fails, saying that its answer is longer than 64 KiB

### Requirement: An ask for uploads posts a store's files on its sync token

An ask for uploads SHALL post the body `store` and `files`, each file by its `fingerprint` and `size` in the order its caller gives, to `/host/v7/file-uploads` at the `cloud_origin` of the `host.toml` at the path its caller gives, with `Authorization: Bearer <token>`, the sync token that its caller holds. The body's `store` SHALL be the token's store, and the ask SHALL carry no statement. Where no `host.toml` is at the path, weir SHALL send nothing.

#### Scenario: An ask for two files
- **WHEN** a caller holding the sync token `bds1.abc` of the store `test_atlas` asks for the uploads of two files
- **THEN** the Worker receives one POST at `/host/v7/file-uploads` with `Authorization: Bearer bds1.abc` and the body `store` `test_atlas` and `files` the two files, in the order given

#### Scenario: Uploads asked for a host that is not attached
- **WHEN** a caller asks for uploads with a path where no `host.toml` is
- **THEN** weir refuses, saying that the host is not attached, and sends nothing

### Requirement: An ask for uploads not of its version is refused before any call

weir SHALL refuse, before any call, an ask for uploads of no file, of more than 64 files, of a file whose fingerprint is not 64 lowercase hexadecimal characters, or of a file whose size is past 9007199254740991. The refusal SHALL name the body's fault and none of its values, and weir SHALL send nothing.

#### Scenario: Too many files asked
- **WHEN** a caller asks for the uploads of 65 files
- **THEN** weir refuses, naming the file uploads call's body, and no connection reaches the Worker

#### Scenario: A fingerprint in upper case asked
- **WHEN** a caller asks for the upload of one file whose fingerprint holds an upper-case letter
- **THEN** weir refuses, naming the file uploads call's body and not the fingerprint, and no connection reaches the Worker

#### Scenario: A size past what JavaScript holds asked
- **WHEN** a caller asks for the upload of one file of 9007199254740992 bytes
- **THEN** weir refuses, naming the file uploads call's body and not the size, and no connection reaches the Worker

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

### Requirement: An ask for downloads posts a store's files on its sync token

An ask for downloads SHALL post the body `store` and `files`, each file by its `fingerprint` and `size` in the order its caller gives, to `/host/v7/file-downloads` at the `cloud_origin` of the `host.toml` at the path its caller gives, with `Authorization: Bearer <token>`, the sync token that its caller holds. The body's `store` SHALL be the token's store, and the ask SHALL carry no statement. Where no `host.toml` is at the path, weir SHALL send nothing.

#### Scenario: An ask for two downloads
- **WHEN** a caller holding the sync token `bds1.abc` of the store `test_atlas` asks for the downloads of two files
- **THEN** the Worker receives one POST at `/host/v7/file-downloads` with `Authorization: Bearer bds1.abc` and the body `store` `test_atlas` and `files` the two files, in the order given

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

### Requirement: weir checks a host's statement from its fields

weir SHALL check a host's signed statement of an attach, a connect or a sync from its fields. It SHALL rebuild the call's context with the first word that its caller gives, the origin, the key's 32 bytes and each field that the call binds, as weir forms each statement, and verify the Ed25519 signature under the key. A statement that does not verify, or a field of no form, SHALL be refused, naming why.

#### Scenario: An attach's statement checked
- **WHEN** weir forms the attach's statement of RFC 8032's first test key at `https://cloud.example` with the word `example`, and checks it from its origin, its code's digest and its signature
- **THEN** the check passes

#### Scenario: A statement checked under another word
- **WHEN** weir checks that statement with the word `other`
- **THEN** the check is refused, naming that the signature does not verify

#### Scenario: A sync's statement of another store
- **WHEN** weir forms the sync token call's statement for `test_atlas`, and checks it as a statement for `test_other`
- **THEN** the check is refused, naming that the signature does not verify

#### Scenario: A nonce of no form
- **WHEN** weir checks a connect's statement whose nonce is not 16 bytes in base64url
- **THEN** the check is refused, naming the nonce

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
