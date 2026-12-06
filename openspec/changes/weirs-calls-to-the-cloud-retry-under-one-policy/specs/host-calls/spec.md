## MODIFIED Requirements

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

## ADDED Requirements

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
