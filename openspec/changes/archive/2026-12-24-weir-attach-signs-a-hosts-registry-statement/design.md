# Design

## Context

See proposal.md for why. The claims were read in Boom at entry 8869:

| Claim | Version |
|---|---|
| `a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach` | `47e68fef4e8d` |
| `a-host-signs-in-to-the-registry-with-its-key-and-a-job-with-githubs-token` | `9d7a14e6380c` |
| `weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller` | `e0594a4578d6` |
| `a-hosts-key-is-kept-under-the-path-of-its-host-toml` | `cb2db88bb6cb` |
| `a-hosts-attachment-lies-in-flumes-configuration-folder` | `cdb7ec246e1f` |
| `residents-speak-json-lines-over-a-unix-socket` | `e206fd1f4f9f` |
| `no-wait-on-another-tool-holds-a-resident-past-its-bounds` | `0e646af9467f` |
| `each-process-a-tool-starts-goes-through-weir-residents-child-call` | `b238a3f99eb0` |
| `no-crate-keeps-state-or-outlives-its-call` | `b1554fa01d59` |
| `no-record-of-weirs-holds-a-secret` | `7e353b9f1b8d` |
| `weirs-code-names-no-tool-of-the-family-and-no-source` | `3e9d1926a474` |

The form is the cloud's: `registry-tokens` in boomdrive-cloud's main at
`5702f0dbd6`, "A host's statement is the host's key's signature of the
time". Its code, `registryStatementContext` in
`workers/control-plane/src/host-signing.ts`, signs the origin that the
call reached, the key's 32 bytes and the time's digits, in that order.

What stands in weir:

- `statement.rs` holds `context`, the one form of the signed bytes, and
  `header`, which puts a nonce in each statement of a call.
- `socket.rs` gives the socket's upgrade from a path, a key store, a time
  and a halt. The registry statement takes the same shape.
- `weir-resident` opens no socket. Each tool's own socket code calls its
  parts, as `run` answers a client's ask that the socket read.

## Goals / Non-Goals

**Goals:**

- One owner of the statement's bytes, beside every other statement.
- A tool's resident answers an ask with one call.

**Non-Goals:**

- No call to the cloud's token service. The program that holds the
  statement sends it.
- No socket in weir-resident, and no wire form of the ask or its answer
  (decision 4).
- No credential helper, and no sign-in of a job or of a person.
- No check of a registry statement in `check_statement`, which checks the
  statements that a ledger's entry carries. None carries this one.

## Decisions

### 1. The statement is formed in `statement.rs`, with no nonce

`statement.rs` gains the constant `REGISTRY`, `registry`, and one
function that forms the whole text through `context`. The cloud takes one
statement for each ask within 300 seconds, since a client uses one
answer for several asks, so the form holds no nonce.

The text's first part, `host`, is a fixed part of the form, like the
`.v1` of the context. The auth scheme in `CallLabels` plays no part. The
first word comes from the caller's `CallLabels`, so weir's code names no
tool.

- Not taken: `header` with an optional nonce. The two texts share no
  part but the key's and the signature's encoding.

### 2. The caller gives the origin, as an `Origin`

`registry_statement.rs` in weir-attach holds:

```rust
pub async fn registry_statement(
    labels: &CallLabels,
    path: &Path,
    store: &dyn KeyStore,
    origin: &Origin,
    now: OffsetDateTime,
    halt: &Halt,
) -> Result<RegistryStatement, CallError>
```

The cloud checks the origin that the call reached. The registry's token
service has an address of its own, which need not be the `cloud_origin`
of `host.toml`, so the file's origin would be refused there. An `Origin`
holds only what weir reads as one, so no text of another form is signed,
and a tool turns an address into one with `Origin::of_address`.

- Not taken: the file's `cloud_origin`, as the socket's upgrade takes it.

`RegistryStatement` has `as_str()`, the text, with `origin()` and
`time()`. Its debug form shows the last two alone. The errors are
`CallError`'s, as the upgrade's are: `NotAttached`, `Attachment`, `Key`.

### 3. The path of `host.toml` picks the account

A key is kept for each `host.toml`, and a host attached to two accounts
has two. The cloud finds the account by the key, so the path decides
which account's drives the statement reaches. The tool names the path,
as in every other call. weir picks none.

### 4. weir-resident gives a call, and the tool's socket carries it

`registry_statement.rs` in weir-resident holds `RegistryStatements`, made with the
resident's key store and the calls' labels, as `AttachedTokens` is. Its
one method takes the path, the origin and a halt, and answers with
weir-attach's `RegistryStatement`. The tool's socket code reads the ask,
calls the method and writes the answer.

This keeps the crate's own line: the socket and its `hello` stay each
tool's, and each tool writes the schema of its own documents
(`residents-speak-json-lines-over-a-unix-socket`). A test holds the whole
path over a Unix socket, with a line of its own form.

- Not taken: a socket in weir-resident for this one ask. A host's tool
  would then serve two sockets, or give up its own.
- Not taken: the method takes an account's id and forms the path. The
  tool has the path from weir-attach's `HostFolder` already.

### 5. Each ask signs at the system clock's time and keeps nothing

The method reads `OffsetDateTime::now_utc()`, as `AttachedTokens` does.
The resident's `Clock` advances with tokio's, which can stand still while
the machine sleeps, and a time more than 300 seconds off is refused. An
inner form takes the time, for the tests.

It keeps no statement for a next ask. A kept one would give the asker
less than its 300 seconds, and would stand after the host is attached
anew. The cost is one read of the key for each ask, tens of milliseconds,
through the resident's children where the tool made its store with them.

### 6. The tests hold the exact text

Ed25519 gives one signature for one key and one message, and the form
holds no nonce, so a test compares the whole statement. The text in the
spec was made outside weir, by another implementation of Ed25519, over
the bytes that the cloud's code builds, with the word `example`. The
tests of weir-resident compare its answer with weir-attach's statement
for the same key, origin and time.

- Not taken: a test at the cloud's local stage. It runs in no gate, and
  the exact bytes prove the form.

## Risks / Trade-offs

- [A captured statement signs in as the host for up to 300 seconds, at
  its one origin] → It lies in memory alone, and no error or debug form
  holds it. The cloud bounds the rest.
- [A program that reaches the resident's socket gets a statement for any
  origin that it names] → The socket is the host user's own, and that
  user's programs can ask the resident already. A statement is good at
  the origin it names and at no other.
- [A statement's text is a plain `String`, not wiped] → It is what the
  socket's upgrade does. The key itself stays in memory that is wiped.
