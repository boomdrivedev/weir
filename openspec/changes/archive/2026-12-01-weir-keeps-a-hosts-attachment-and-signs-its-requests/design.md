# Design

## Context

See proposal.md for why. This section holds what shapes the approach.

**The Worker's calls.** boomdrive-cloud's main holds C2's calls, in its
specs `host-calls`, `host-attachment`, `host-sync-tokens` and
`host-forge-tokens`, and its hand-written `src/host-calls/v1.ts`:

- `POST /host/v1/attach`, with `Authorization: Bearer <code>` and the
  body `key`, `machine` and `signature`. The signature is the key's
  Ed25519 signature over `<word>.v1 attach`, then the origin, `sha256:`
  and the hex of the code's digest, and the key's 32 bytes, each after a
  NUL byte. The answer is `{ host, account, drives }`, the host
  `hst-` and the first 32 hex digits of the SHA-256 digest of the key's
  bytes. An attach resent with its code and key is answered as first,
  and a host whose `host.toml` was lost attaches again with its key and a
  new code.
- `POST /host/v1/sync-token`, the body `store`, and
  `POST /host/v1/forge-token`, the body `repository`, each under
  `Authorization: <scheme> <key>.<time>.<nonce>.<signature>`. The
  statement's time is within 300 seconds of the Worker's clock, its nonce
  is taken once, and its signature is over `<word>.v1 <name>`, then the
  origin, the key's bytes, the time's digits, the nonce's bytes and the
  store id or the repository. A sync token is `bds1.<secret>` and ends
  fifteen minutes after its issue. A refusal is `{ refused, words }`.
- Each body is closed: a field its version does not name is refused.

The word is `boomdrive` and the scheme `BoomdriveHost`. weir's code
names neither (decision 1).

**The family's claims.** The person accepted these in entry 2621, with
the narrative `the-familys-domains-and-their-stores`, and this design
builds on each:

- `a-host-has-no-runner`: each tool reads `host.toml` through one weir
  crate, signs a request with the host's key for a short-lived sync
  token, and asks the Worker for a forge token by a signed request.
- `a-hosts-attachment-is-host-toml-alone`,
  `each-key-of-host-toml-names-what-it-holds`,
  `flume-host-attach-writes-only-host-toml`: what `host.toml` is, its
  keys, and when it is written (decision 3).
- `a-hosts-identity-is-a-key-pair-made-on-the-host`,
  `the-hosts-key-is-kept-only-in-the-hosts-credential-store`,
  `the-hosts-key-is-read-through-macos-own-security`: the key (decisions
  4, 5).
- `an-enrollment-checks-the-host-before-it-sends-the-token`: the checks
  that come before an attach spends its code (decisions 3, 4).
- `each-account-takes-its-work-from-the-control-plane-it-names`: a host
  serves several accounts, each through its own syncs (decision 4).
- `a-tool-reaches-the-cloud-only-through-its-store-and-the-workers-calls`,
  `nothing-leaves-a-host-but-the-tools-syncs-and-calls-git-forge-calls-and-otlp`,
  `no-connection-comes-in-to-a-host`: the crate makes the tool's calls
  to the Worker, each outgoing.
- `an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff`: the
  tool's own backoff, which the crate's errors let it choose (decision 7).
- `each-stores-events-have-one-schema-and-one-generator`,
  `each-stores-schema-is-closed-json-schema-one-folder-per-version`: the
  calls' bodies take a store's form, and each end checks each body
  against its version (decisions 8, 9).
- `the-shared-framework-is-livestore-and-effect`: no other framework
  (decision 10).

**weir's rules.** `boom query --path weir:<file>` gives weir's rules for
each file this change touches, with no context of their own. These shape
the crate:

- `no-crate-keeps-state-or-outlives-its-call`: no static, thread, timer
  or server. A child runs for one call and ends with it. The crate reads
  no environment variable, setting or machine's name: its caller gives
  the path of `host.toml`, the machine's name, the calls' words and the
  time.
- `weirs-code-names-no-tool-of-the-family-and-no-source`,
  `weirs-test-code-names-no-tool-either`: the crate and its tests name
  no tool. The crate holds a names test, as each crate does.
- `no-credential-in-the-repository`, `no-record-of-weirs-holds-a-secret`:
  the tests make each key at run time, or take RFC 8032's published test
  key, which attaches no host. No key is passed on a command line.
- `no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit`,
  `weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote`: the
  limit and the halt (decision 7).
- `records-are-recutils-at-rest-and-json-in-flight`,
  `every-record-names-its-format-and-major`: weir's records are recutils.
  `host.toml` is the host's attachment file, which `a-host-has-no-runner`
  names as TOML, so it stays TOML. It names its format and major as a
  record does.
- `each-part-is-a-moon-project`, `one-task-per-check`,
  `each-tracked-file-has-a-formatter`,
  `every-gate-task-leaves-out-what-git-ignores`,
  `logic-is-tested-as-units-and-few-tests-run-the-binary`: the crate's
  project and tests.

## Goals / Non-Goals

**Goals:**

- One crate, `weir-attach`, that every tool takes to read `host.toml`,
  keep and read the host's key, and make the calls of version 1.
- A sync token for a store of an attached host's drive, renewed before
  its end, with the caller holding it.
- The calls' bodies as one public schema in weir, which the cloud pins.

**Non-Goals:**

- `flume host attach` (F2), and where `host.toml` lies on a host. The
  crate takes the path from its caller.
- The one way that a tool opens its store and syncs it (W3), and the
  WebSocket that carries a sync token to `/sync`.
- Keeping the key in an encrypted systemd credential on Linux. On any
  operating system but macOS the crate refuses to keep or read a key, so
  no key is kept anywhere else.
- Detaching a host, and revoking its key.
- A tool's backoff between tries, and its lines about the cloud.
- A command of `weir`'s that attaches a host or takes a token.

## Decisions

### 1. The caller gives the calls' first word and scheme

The Worker's contexts begin with `boomdrive.v1`, and its statements are
`BoomdriveHost`. `weirs-code-names-no-tool-of-the-family-and-no-source`
rules the name out of weir's code. The design role ruled on this stage's
question: the crate takes the statement's first word and the header's
scheme from its caller, as part of each call, and names no tool. They
are a fixed part of host calls version 1, so each tool passes the same
two words. No rule changes, and the cloud stays as it is.

Each call takes `Words { word, scheme }`. The crate checks their form
before any call: the word is lowercase letters and digits starting with
a letter, and the scheme letters and digits starting with a letter. The
crate writes `<word>.v1 <name>` and `<scheme> <statement>` from them. Its
tests use `example` and `ExampleHost`. The same ruling gives the caller
the path of `host.toml` and the machine's name. This design proposes the
ruling to Boom as the decision
`weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller`.

Alternatives: a new version of the names rule that allows the crate's
contexts, which the ruling declined. A cloud change that removes the name
from the contexts, which the store's sync and the runner sign as well.

### 2. One crate, `weir-attach`, and what it holds

`crates/weir-attach` holds:

- `attachment`: `host.toml`, read and written (decision 3).
- `key`: the host's key and its id, and the store seam with the macOS
  keychain (decisions 4, 5).
- `statement`: the contexts and the statement (decision 6).
- `calls`: the attach, the sync token and the forge token over HTTP, the
  limit and the halt, and the errors (decision 7).
- `tokens`: the sync token and its renewal (decision 11).
- `bodies`: the calls' Rust, written by weir's generator from the
  crate's `schema` folder, and the check of each body against it
  (decisions 8, 9).

The crate is named for what it keeps, a host's attachment. Its capability
names keep C2's, `host-calls` and `host-sync-tokens`, so a reader matches
the two sides. In weir's capture contract a host is a program that
takes offers. In this crate a host is a machine attached to the cloud, as
the family's claims use the word, and each spec's purpose says so.

### 3. `host.toml`: closed TOML, at the caller's path, written whole

```toml
# Written by the host's attach: attach again to change it.
format = "weir-attachment/1"
host_id = "hst-21fe31dfa154a261626bf854046fd227"
account_id = "acct-1"
cloud_origin = "https://cloud.example"

[[drives]]
id = "7c9e6679-7425-40de-944b-e07fc1f90ae7"
name = "atlas"
```

The keys are those `a-host-has-no-runner` names: the host's id, its
account, the cloud's address and the drives it serves. Each names what it
holds (`each-key-of-host-toml-names-what-it-holds`). The host's public
key is not a key of the file: its id is the key's digest, so a call
checks the kept key against `host_id` (decision 4). `cloud_origin` is the
origin of the address the attach was given, through `url`'s parse: the
scheme, the host in lowercase and a port that is not the scheme's own.
Plain HTTP is taken only for `localhost`, `127.0.0.1` and `[::1]`, the
cloud's local stage. Anywhere else a sync token would cross the network
in the clear.

The reader is serde over `toml`, then weir's own checks of each value. It
gives every refusal at once, each naming the file and the key. A missing
file is the answer "not attached", and no error: a tool on such a host
keeps its stores on the host.

weir owns `format`, `host_id`, `account_id`, `cloud_origin` and `drives`,
and a drive is closed. Every other top-level key is a tool's own:
`flume-host-keeps-one-vs-code-workspace-for-each-drive-where-asked` puts
a tool's ask in `host.toml`. The attachment carries those keys as a
`toml::Table`, flattened, which the reader gives as written and the
writer writes after weir's keys. So the crate stays the file's one reader,
a tool reads its own key from what the crate gives, and an attach that
writes the file again keeps the ask, where its caller passes on what it
read.

The writer writes only where no file is at the path, or the file begins
with the attach's line (`flume-host-attach-writes-only-host-toml`). A
file that a person or a host's configuration wrote does not begin with
that line, and the writer leaves it as it was. `can_write` answers the
same question and writes nothing, for the check before an attach. The
file is written whole: a `tempfile` in the same folder, written, synced,
and persisted onto the path. A failed write drops the temporary file. The
file holds no secret, and its mode is the user's default.

Alternatives: a marker key, such as `written_by`. A person who copies the
file keeps the key as readily as the comment, and a key is one more thing
that the cloud would seem to ask for. A digest of the body in the first
line, so that an edited file reads as a person's. It turns a hand fix of
a drive's name into a file that no attach writes again.

### 4. One key for each `host.toml`, named by its path

The crate makes a key from 32 bytes of `getrandom`, as an
`ed25519_dalek::SigningKey`. The host's id is `hst-` and the first 32
hex digits of the SHA-256 digest of the public key's bytes, as the
Worker derives it, so the crate knows the id before it attaches.

The store keeps one key for each `host.toml`: the service `weir-attach`,
and the account that is the lowercase hex SHA-256 digest of the absolute
path's bytes. So every tool that reads one `host.toml` reads one key,
with nothing more than the path. A host whose `host.toml` was lost finds
its key again at the same path and attaches again with it, as the Worker
expects. A machine that serves two accounts holds two attachments, each
in its own `host.toml` at the path its callers give, and so two keys and
two hosts in the cloud (`each-account-takes-its-work-from-the-control-plane-it-names`).
C2's design left the choice of key for each account to this change; this
is the choice, proposed as the decision
`a-hosts-key-is-kept-under-the-path-of-its-host-toml`.

For an attach, `key_for_attach(path, store, new)` takes the kept key, or
makes and keeps one where none is kept, or where the caller asks for a
new one: after `another-account`, the Worker's words ask for a new key.
It then reads the key back, and refuses where the store gives another key
or none. So a store that does not work is found before the code is spent
(`an-enrollment-checks-the-host-before-it-sends-the-token`).

For a call, `key_of(path, attachment, store)` reads the kept key, and
refuses where none is kept or where its id is not `host_id`, naming the
path and the id it found.

The store is a seam, `trait KeyStore { keep, read }`, so a test keeps a
key in memory. `credential_store()` gives the macOS keychain on macOS,
and on any other operating system refuses, naming it. Its test takes the
operating system's name as an argument. A key's debug form shows its id
alone, and the key's bytes are wiped when it drops (`zeroize`, through
`ed25519-dalek`).

Alternatives: a key named by the host's id. A host whose `host.toml` was
lost could not find it. A name that the caller gives. Each tool would
then name the key alike by a rule of its own. One key for the machine.
The Worker refuses a key that another account holds, so a machine of two
accounts could not attach to both.

### 5. The macOS keychain, through `/usr/bin/security` alone

`the-hosts-key-is-read-through-macos-own-security` fixes the tool: the
keychain's access list trusts the program that made an item. An item that
`/usr/bin/security` made is read again by `/usr/bin/security` with no ask,
whatever version of a tool runs it. A tool that called the Security
framework itself, through `security-framework` or `keyring`, would be
asked again at each update of its binary.

- To keep a key, the crate runs `/usr/bin/security -i` and writes one
  command on its standard input:
  `add-generic-password -U -s weir-attach -a <account> -w <64 hex digits>`,
  with the keychain's path where a test gives one. The key never stands on
  a command line (`no-record-of-weirs-holds-a-secret`). The input is far
  less than a pipe holds, so the crate writes it, closes the pipe, and
  waits for the end, with no thread.
- To read a key, it runs
  `/usr/bin/security find-generic-password -s weir-attach -a <account> -w`
  and reads the hex digits from standard output into memory that
  `zeroize` wipes. Exit 44 is the answer "no key kept".
- Every run is waited on to its end
  (`no-crate-keeps-state-or-outlives-its-call`), and an error names the
  run and its exit, and never its input or output.

The unit tests check the command line and the input that the crate forms.
On macOS, one test makes a keychain in a scratch folder with a random
password, given through `security -i` too, keeps a key in it, reads it
back, reads a name with no item, and deletes the keychain. It never
touches the login keychain.

### 6. The statement

`statement::context(word, name, fields)` is the bytes
`<word>.v1 <name>` and each field after a NUL byte. The sync token's
fields are the origin, the key's 32 bytes, the time's digits, the
nonce's 16 bytes and the store id; the forge token's are the same with
the repository. The attach's are the origin, `sha256:` and the hex of the
code's digest, and the key's bytes. The nonce is 16 bytes of `getrandom`,
fresh for each statement. The header is
`<scheme> <key>.<time>.<nonce>.<signature>`, each byte field in base64url
with no padding (`base64`). The time is the caller's, in whole Unix
seconds: the crate reads no clock.

A store id or a repository that is empty or holds a NUL byte is refused
before any call, so no field can end a context early. A code that is
empty, or holds a space or a control character, is refused before the
attach, since no header could carry it.

The tests hold a statement to fixed bytes: RFC 8032's first test key, the
origin `https://cloud.example`, the time 1796000000, a nonce of 16 zero
bytes and the store `test_atlas`. Each verifies its signature with
`ed25519-dalek`'s strict check.

### 7. The calls: one try each, to `TRY_FOR`, over `ureq`

Each call posts its body as JSON to `<origin>/host/v1/<call>` through a
`ureq` agent made for the call. The agent's whole timeout is
`weir_bounded::TRY_FOR`. It follows no redirect, and it reads a status
other than 200 as an answer, not as an error, so the crate reads the
refusal's body. It reads at most 64 KiB of an answer. The call makes one
try and never repeats it.

A call fails with an error that names the call and the origin, and one of:

- `Halted`: the caller's `weir_bounded::Halt` was set, and nothing was
  sent. The words are `weir_bounded::halted`.
- `Stopped`: the try passed its limit. The words are
  `weir_bounded::stopped`.
- `Unreached`: no connection was made, or it broke before an answer.
- `Refused`: the status, and `refused` and `words` where the body is a
  refusal.
- `Unreadable`: a 200 answer that its schema refuses or that does not
  read, or another status whose body is no refusal.

A tool tries `Halted`, `Stopped` and `Unreached` again on its own backoff
(`an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff`).
No error and no debug form holds a code, a statement, a signature or a
token, and the crate writes no line.

The tests run a small HTTP server of their own on `127.0.0.1`, in the
test, which records each request and gives a fixed answer. They read the
requests the crate sends, verify the signatures, and give it refusals,
answers of the wrong form, and a connection that never answers. A test
gives the try a limit of 300 ms through the crate's inner call, as
`weir-bounded`'s rule allows a unit test.

**How the rule on a call's limit holds here.**
`no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit` holds: no
try runs past `TRY_FOR`, and the limit, the halt and a stopped call's
words are `weir-bounded`'s. Its body is written for a call that runs a
process, in a group that is ended at the limit or at the caller's halt.
An HTTP call in the crate's own process runs no process, so no group is
ended. The crate reads the halt before the try, and a try in flight ends
at its limit, not at the halt. This departs from the body's "A try ends
too at a halt that its caller holds, whichever comes first". The reason:
watching the halt during a blocking read needs a thread or an async
runtime, which `no-crate-keeps-state-or-outlives-its-call` rules out. The
rule's point still holds. A halt exists so that nothing a try started
outlives its caller. An in-process try starts nothing, and it ends with
its process when a resident exits. This design proposes the decision
`an-in-process-call-to-a-remote-reads-its-halt-before-its-try`, which
changes that rule, and the person decides.

Alternatives: `curl` run through `weir_bounded::output`, which ends at the
halt as git does. The code and each token would pass through a pipe and
the unnamed files where `weir-bounded` keeps a run's output, and the host
would need `curl` on its `PATH`. `reqwest`'s blocking client, which runs a
runtime on a thread of its own.

### 8. The calls' bodies: a schema of calls in weir, which the cloud pins

`each-stores-events-have-one-schema-and-one-generator` gives each tool's
calls to the Worker the same form as a store's events. C2 wrote its
TypeScript by hand until weir held the calls' schema. The schema is
weir's because weir makes the calls for every tool. It lies at
`crates/weir-attach/schema`, version 1 in `v1/`: `AttachRequest`,
`AttachAnswer`, `SyncTokenRequest`, `SyncTokenAnswer`,
`ForgeTokenRequest`, `ForgeTokenAnswer` and `Refusal`, with `repository`
and `expires_at` in `shared.schema.json`. The names and the fields are
C2's `v1.ts`, so the generated TypeScript takes the place of the
hand-written file with the same names. Each body is closed, each field is
required but a drive's `name`, and the limits are the Worker's: `machine`
1 to 255 characters, `repository`'s pattern, and the twelve refusals.

The cloud pins this schema as it pins a store's
(`each-stores-schema-is-pinned-from-its-tools-repository`): it pins
weir's revision, writes its TypeScript with `weir schema gen --calls`, and
its gate fails where the two differ (C3). The cloud speaks version 1
already, so the schema follows the cloud. A new version is a new folder,
which the cloud speaks before a tool's release offers it. This design
proposes the decision `a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins`.

The crate's Rust is `weir schema gen crates/weir-attach/schema --calls
--rust crates/weir-attach/src/bodies`, committed. The crate declares
`#[rustfmt::skip] mod bodies;`, and `treefmt.nix` leaves the folder out,
since the generator lays it out with prettyplease and a test compares it
byte for byte. That test calls `weir_schema::check` from the crate's
tests, a dev-dependency.

Each end checks each body against its version before it reads it
(`each-stores-schema-is-closed-json-schema-one-folder-per-version`). The
crate carries the schema's files by `include_str!` and checks each body
it sends and each answer it reads with `jsonschema`, with
`shared.schema.json` given as a resource, so nothing is fetched. The Rust
types carry no limit, so this check is where a limit holds.

### 9. weir's generator reads a schema of calls

A schema of calls has a store's schema's form: the version folders, one
file `<Name>.schema.json` for each body, `shared.schema.json`, closed
JSON Schema of draft 2020-12, the same keywords, types and references.
A body names no permission. So `check_schema` takes the form as an
argument, `Form::Store` or `Form::Calls`. For calls, `x-permission` is
outside the keyword set, so the same refusal names it.

- The Rust: typify's types of each version, as for a store, with no
  `Event` derive and no `SchemaType` impl. Each body is a serde struct
  that refuses an unknown field, and needs serde alone.
- The document: each version's document holds `form: "calls"` and
  `bodies` in place of `events`, and no `permissions`.
- The TypeScript: the emitter imports `Schema` from `effect`, defines the
  shared definitions, and exports each body as `export const <Name> =
  <its Effect Schema>;`. It writes no `events` and no `permissions`.
- Each file's first comment says that `weir schema gen` wrote it from
  that version of a schema of calls.
- `weir schema gen` and `weir schema check` take `--calls`.

The test schema of calls is `crates/weir-schema/tests/fixtures/greetings`:
version 1 with `GreetRequest`, `GreetAnswer` and a shared definition,
with examples and refused instances, and its Rust committed beside it.
Its documents and TypeScript are committed under
`packages/schema-effect/test/greetings/`, and the emitter's tests decode
each instance and type-check the file against `effect`. The bundle is
written again.

Alternatives: a schema of calls whose bodies each name a permission, so
that the store's form held unchanged. A permission would mean nothing for
a call. A second generator for calls. The decision names one generator.

### 10. Libraries

Each is maintained, and each is the one the crate takes for its job. No
framework is added: the TypeScript stays Effect, as
`the-shared-framework-is-livestore-and-effect` asks.

| Job | Library | Why |
|---|---|---|
| Key and signature | `ed25519-dalek` 2 | Pure Rust Ed25519 of the dalek project: a key from 32 bytes, signing, strict verifying, and its key wiped on drop. `ring` and `aws-lc-rs` build C and assembly for one signature. |
| Random bytes | `getrandom` 0.3 | The operating system's random source, for the key and each nonce, with nothing else. |
| Base64url | `base64` 0.22 | The URL-safe alphabet with no padding, as the Worker reads it. |
| Digests | `sha2`, the workspace's | The host's id, the code's digest and the key's name. |
| Credential store | macOS's `/usr/bin/security` | Fixed by `the-hosts-key-is-read-through-macos-own-security` (decision 5). |
| HTTP | `ureq` 3, with rustls | A blocking client with no async runtime and no thread of its own, whose whole timeout is `TRY_FOR`. |
| An origin | `url` 2 | The WHATWG parse that the Worker's own `URL` makes, so both sides write one origin alike. |
| Wiping the key's text | `zeroize` 1 | The hex digits read from `security` are wiped. |
| `host.toml` | `toml` and `serde`, the workspace's | The file's TOML, closed. |
| Times | `time`, the workspace's | `expires_at` in RFC 3339, and the caller's time. |
| Checking a body | `jsonschema`, the workspace's | Each body against its version, nothing fetched. |
| Writing whole | `tempfile`, the workspace's | The temporary file that is moved onto `host.toml`. |
| The limit and the halt | `weir-bounded` | `TRY_FOR`, `Halt` and a stopped call's words. |

This design proposes the decision
`weir-attach-builds-on-ed25519-dalek-ureq-and-macos-security`.

### 11. A sync token: the caller holds it, and weir renews it

`SyncToken` holds the token, its store and its end. Its debug form shows
the store and the end alone. It is a plain value, so a caller makes one
from what it held.

A token is due for renewal from five minutes before its end, by the time
the caller gives. Five minutes is a third of the token's life, and the
statement's window: a host whose clock is off by more than 300 seconds
gets no statement taken, and one within it renews before the Worker's
clock reaches the end. This design proposes the decision
`a-sync-token-is-renewed-five-minutes-before-its-end`.

`sync_token(words, path, store, store_id, held, now, halt)` reads
`host.toml` at the path and the key kept for it. Where `held` is for the
store and not due, it gives `held` back and calls nothing. Otherwise it
asks the Worker for a new token. It keeps no token past the call. A
caller that syncs holds its token and calls again before each connection
and when it is due. A revoked host's renewal is refused, and its sync
ends at its token's end, as `a-host-has-no-runner` says.

`forge_token(words, path, store, repository, now, halt)` asks for a
forge token the same way, and gives it to its caller, which keeps it for
that call alone.

### 12. The proof against the Worker: its local stage, run by a moon task

The brief asks for a sync token proven against C2's calls, by a test
that runs the cloud's Worker locally or by C2's own test script. This
change takes the first. C2's script is the cloud's own client in
JavaScript, so it would prove the cloud and not this crate.

`crates/weir-attach/cloud.sh` and the moon task `attach:cloud` run it:

1. The script takes a checkout of boomdrive-cloud from
   `WEIR_ATTACH_CLOUD_TREE`, and the calls' word and scheme from
   `WEIR_ATTACH_WORD` and `WEIR_ATTACH_SCHEME`, so the script names no
   tool.
2. It picks a free port, makes a scratch folder, and runs the cloud's
   own `moon run control-plane:preview` in the checkout's devenv shell,
   with `SLUICE_TMP` the scratch folder, `SLUICE_PORT_CONTROL_PLANE` the
   port and `ALCHEMY_TELEMETRY_DISABLED=1`, as `sluice preview` runs it.
   The task serves the Worker by `alchemy dev` in the checkout's local
   stage, with the stand-in sign-in and its seeded member, waits until it
   answers, and exits. It needs no credential and makes nothing in a
   cloud (`preview-the-control-plane-locally-with-a-stand-in-sign-in-and-the-hosts-own-tools`).
3. It runs `cargo test -p weir-attach --test cloud -- --ignored` with
   `WEIR_ATTACH_ORIGIN` the stage's origin.
4. On exit, whether the test passed or not, it runs the stop script that
   the preview wrote, which ends the server's group, and removes the
   scratch folder.

`tests/cloud.rs`, ignored unless named, makes a drive and takes an
attach code as the stand-in member, through the Worker's own routes
`/api/account/drives` and `/api/account/attach-codes`, as C2's
`test-store-sync.test.ts` does. It keeps a key in a store in memory,
attaches, writes `host.toml` in a scratch folder, takes a sync token for
`test_<drive>`, takes it again while held, renews a held token four
minutes from its end, attaches again with the same code, asks for a store
of no drive of the account, and asks for a forge token of a repository
that no drive registers. The specs' scenario "Attached, given and
renewed" and its neighbours name each step.

`attach:cloud` has no layer, is never cached and never runs in CI, as
the cloud's own `preview` task: it needs a checkout of a private
repository and serves a stage. The merge queue's gate does not run it.
The tasks run it once, after the calls and the tokens are built.

## Risks / Trade-offs

- [The Worker changes a call's form] → The cloud leads each version, and
  its gate holds its TypeScript to this schema once it pins it. Until
  then, `attach:cloud` runs against the cloud's main.
- [`attach:cloud` depends on the cloud's preview task and its scripts] →
  It runs the task that `sluice preview` runs, the cloud's supported way
  to serve a local stage for a host's tools. Where that task changes, the
  script's one line changes with it.
- [A keychain test on a host where `security` asks a person] → The test
  makes its own keychain and unlocks it at its making. Where a host still
  asks, the test fails, naming `security` and its exit.
- [A halt does not end a try in flight] → A try ends at `TRY_FOR`, and an
  in-process try leaves nothing when its process exits (decision 7).
- [Linux hosts keep no key] → The crate refuses, naming the operating
  system, and no key is kept elsewhere.
- [The comment that marks `host.toml` is copied by hand] → The file is
  then the attach's, and an attach writes it again. A person who keeps
  their own file writes it with no such line.
- [RFC 8032's test key reads as a key in the tree] → It is the RFC's
  published test vector. It signs nothing that a Worker takes.

## Migration Plan

Nothing migrates. The crate is new, and no tool takes it in this change.
F2 and W3 take it by weir's revision. The cloud pins the calls' schema in
C3, after which its generated `v1.ts` takes the place of the hand-written
one.
