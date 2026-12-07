# Design

## Context

See proposal.md, "Why". The tree as it stands:

- `crates/weir-attach/schema/v1/` holds seven bodies and the shared
  definitions `repository` and `expires_at`. `src/bodies/v1.rs` is what
  `weir schema gen crates/weir-attach/schema --calls --rust
  crates/weir-attach/src/bodies` writes from it, and
  `src/tests/schema.rs`'s `the_committed_rust` fails where the two
  differ. `src/bodies.rs` builds each body's schema into the crate as a
  `Body`, and `check` holds a value to it.
- `src/calls.rs` makes each call through one `Ask`, its body checked
  against its schema before it is sent, and `asked`, which reads the
  halt before each try, runs the call against `Halt::wait`, and, given
  a `Policy`, tries again under `backon`. A non-200 answer is a refusal
  only where `Refusal`'s schema takes it; any other body fails the call
  as an answer with no refusal.
- The cloud's Worker answers `POST /host/v1/file-uploads` under
  `Authorization: Bearer bds1.<secret>`, a sync token of the store the
  body names, whose end has not passed. It refuses any other token 401
  with `token`, a store whose events list no files 404 with `store`, and
  a body not of its version 400 with `body`. Each URL it answers is a
  presigned PUT of the file's key, which signs the file's size and its
  SHA-256 and ends at the token's end. Its `Refusal` lists `removed`
  too: it refuses a removed host's sync token and forge token asks 401
  with `removed`, which weir today reads as an answer with no refusal.
- The cloud's bodies stand in `workers/control-plane/src/host-api/v1.ts`
  at `508855da`, the landed tip of
  `bolt/the-cloud-keeps-each-drives-boom-store`: `FileUploadsRequest`,
  `FileUploadsAnswer` and `Refusal` there are what this change writes
  into weir's schema.

The claims this design relies on:

- `a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins@ba7d2c17c5b7`
- `files-go-to-r2-by-presigned-url-and-logs-stay-on-the-host@120fff8ac52a`,
  the cloud's
- `each-stores-schema-is-closed-json-schema-one-folder-per-version@88a1a1859a0b`
- `weir-schema-gen-builds-on-typify-and-effects-own-json-schema-import@09c7b915409a`
- `weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy@b57e81d39f71`
- `weirs-retry-policy-is-the-familys-backon@07c99c918ce4`
- `no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit@a058456263de`
- `an-in-process-call-to-a-remote-reads-its-halt-before-its-try@328c7f7f8e7b`
- `a-sync-token-is-renewed-five-minutes-before-its-end@194b6af68fe9`
- `a-store-syncs-with-its-object-while-host-toml-names-its-drive@2edddd294d83`
- `weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller@e531de022714`
- `no-record-of-weirs-holds-a-secret@7e353b9f1b8d`
- `no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1`
- `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`
  and `weirs-test-code-names-no-tool-either@eefaa714b65f`
- `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`
  and `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`

## Goals / Non-Goals

**Goals:**

- weir's schema of calls holds every body and every refusal that the
  cloud's version 1 speaks, so the cloud can pin it and generate its
  `host-api/v1.ts` from it.
- A tool asks for its store's uploads through `weir-attach`, under the
  family's one limit, halt and retry policy, as it asks for its tokens.

**Non-Goals:**

- Sending a file's bytes. The tool that keeps the file puts it by the
  URL and the headers weir gives. weir starts no transfer and reads no
  file.
- Renewing the sync token for the ask. The tool holds its store's token
  already (`a-store-syncs-with-its-object-while-host-toml-names-its-drive`)
  and gets it from `sync_token`.
- A download of a file that a host's copy lacks. The cloud has no host
  call for it yet.
- The cloud's pin of weir's schema, and a test of `tests/cloud.rs`
  against the cloud's local stage for the call. The cloud's own tests
  prove its side of the call; weir's unit tests prove weir's against a
  Worker served on 127.0.0.1.

## Decisions

### 1. The call's bodies are version 1, as the cloud wrote them

`v1/FileUploadsRequest.schema.json` and `v1/FileUploadsAnswer.schema.json`
hold the cloud's two bodies, field for field, with its descriptions:

```json
{ "store": "test_7c9e6679-7425-40de-944b-e07fc1f90ae7",
  "files": [ { "fingerprint": "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824", "size": 5 } ] }
```

```json
{ "store": "test_7c9e6679-7425-40de-944b-e07fc1f90ae7",
  "files": [ { "fingerprint": "2cf2…9824", "size": 5, "held": false,
               "url": "https://files.example/drives/d-1/files/2cf2…9824?X-Amz-Signature=…",
               "headers": { "content-length": "5",
                            "x-amz-checksum-sha256": "LPJNul+wow4m6DsqxbninhsWHlwfp0JecwQzYpOLmCQ=" },
               "expires_at": "2026-12-01T10:15:00Z" } ] }
```

`shared.schema.json` defines `fingerprint`, a text of
`^[0-9a-f]{64}$`, and `size`, an integer with `minimum` 0, since both
bodies name a file by them, as `repository` and `expires_at` are
shared. `files` in the request takes `minItems` 1 and `maxItems` 64.
In the answer, `fingerprint`, `size` and `held` are required, and
`url`, `headers` and `expires_at` are not: JSON Schema of both sides'
keywords cannot say that a file not held carries all three, so weir's
reading says it (decision 4). `headers` is a closed object of its two
headers, both required. Each body gives examples, as every body of the
version does, and the examples name no tool: their store is
`test_<drive>`.

The call and its refusal join version 1 rather than a version 2
folder. The cloud speaks them under `/host/v1/`, and they change no
body that a weir of an earlier revision sends or reads. Such a weir
reads a `token` or a `removed` refusal as an answer with no refusal,
which fails its call as it does today. A version 2 folder is for a
body whose form changes
(`a-hosts-calls-have-one-schema-in-weir-that-the-cloud-pins`), and none
does.

- Not taken: `fingerprint` and `size` written in each body. The two
  bodies would hold the same limit twice, and the generated code two
  types for one value.
- Not taken: a `oneOf` of a held file and a file not held. The cloud
  wrote one object with optional fields, and the TypeScript that weir's
  generator writes for its pin would differ from it.

### 2. The refusal takes `token` and `removed`

`Refusal`'s `refused` lists the cloud's fourteen names in the cloud's
order: the twelve that weir's schema holds, then `token` and `removed`. `token` is the
file uploads call's refusal. `removed` is the refusal of a removed
host's token asks, which the cloud's `Refusal` already lists. The pin
compares the whole `Refusal`, so a schema without `removed` would make
the cloud's generated TypeScript refuse a refusal that its own Worker
sends, and weir would go on reading that refusal as no refusal.

- Not taken: `token` alone, and `removed` in a change of its own. The
  schema would still differ from the cloud's `Refusal`, and the cloud's
  pin would fail on it.

### 3. `file_uploads` asks on the store's sync token, under the token calls' policy

`weir_attach::file_uploads(path, token, files, halt)` is async on its
caller's runtime, as every call is. It reads the `host.toml` at `path`
for its `cloud_origin`, refuses `CallError::NotAttached` where none is
there, and reads no key. It posts `FileUploadsRequest`, whose `store` is
`token.store()` and whose `files` are the caller's `StoreFile`s, each a
fingerprint and a `u64` size, in the order given, to
`<origin>/host/v1/file-uploads` with `Authorization: Bearer <token>`.
`file_uploads_within` takes a try limit and a `Policy` beside them, as
`sync_token_within` does, so a test can use shorter ones. The ask itself
is `ask_file_uploads` in `src/calls.rs`, beside the two token asks, and
the types and the reading of the answer are a new `src/uploads.rs`.

`Bearer` is the HTTP scheme of a bearer token, the scheme the attach
sends with its code and the store's sync sends with this same token,
and it names no tool. The scheme that a caller gives
(`weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller`)
is the scheme of a statement, and this call signs none: the token is
its credential. `Call` gains `FileUploads`, whose words are `the file
uploads call` and whose path is `file-uploads`. No statement is formed
for it, so `Call::context_name` never names it.

The call runs through `asked` with `Policy::default()`, the policy of
the sync token and forge token calls: it tries again after a try that
reached no Worker, a try at its limit and a busy answer, each try
sending the same token, since the cloud takes the token again and keeps
no nonce for the ask. A refusal, `token` among them, ends it at once.
A caller refused `token` asks `sync_token` again with no held token,
then asks for its uploads again.

`pub const FILES_PER_ASK: usize = 64` names the Worker's bound, so a
caller cuts its files into asks of that many. The request's schema
holds the bound and the fingerprint's form, so `Ask::new` refuses an
ask of no file, of 65 files or of a fingerprint in upper case before
any call, naming the place and the keyword that failed and none of the
values. A size past `i64::MAX` is refused before any call too, naming
the file's place in the ask.

- Not taken: a statement that the host's key signs, as the token asks
  carry. The cloud takes the sync token for this call, and the tool that
  pushes holds the token, not the key.
- Not taken: one try, as the attach makes. The ask spends nothing that
  works once, so a lost answer is safely asked again.
- Not taken: weir cutting a long list into asks of 64 itself. A caller
  would get one answer from several calls, each of which can fail on
  its own, and could not tell which files were answered.

### 4. weir reads the answer as the files it asked, in order

A 200 answer passes `FileUploadsAnswer`'s schema first, as every answer
does. weir then reads it as `FileUploads`: the store, and one
`FileUpload` for each file asked, in the order asked, each
`FileUpload::Held(StoreFile)` or `FileUpload::Upload(Upload)`, an
`Upload` holding the file, its URL, its two headers in the cloud's
order, and its end parsed from RFC 3339. `Upload::headers` gives the
headers as `(name, value)` pairs, so the caller sends them as given.

weir fails the call `Failure::Unreadable`, naming it, where the answer
does not answer what was asked: another store; another count of files,
or a file whose fingerprint or size is not that of the file asked at its
place; a file not held that lacks its URL, its headers or its end; a
file held that carries a URL; or an end not in RFC 3339. This is how
the attach refuses an answer of another host and a token ask an answer
of another store. weir does not judge the headers' values: they are the
signature's, and R2 refuses an upload whose bytes they do not match.

- Not taken: the answer's files given as the Worker spelled them, with
  `url` an `Option`. Each caller would check the same pairing and the
  same three fields itself.

### 5. Neither the token nor a URL enters weir's words

A presigned URL is a credential until it ends: whoever holds it can put
the file. So `Upload`'s and `FileUploads`' debug forms show the store
and each file's fingerprint, size, whether it is held and its end, and
never a URL, and `Upload::url` is the one way to read it. The token is
sent as a sensitive header, as the other calls' credentials are, and no
error holds it (`no-record-of-weirs-holds-a-secret`). weir keeps neither
past the call (`no-crate-keeps-state-or-outlives-its-call`).

### 6. Tests are units against the Worker on 127.0.0.1

Each scenario of the two deltas is a unit test of `weir-attach`
(`logic-is-tested-as-units-and-few-tests-run-the-binary`): the schema's
in `src/tests/schema.rs`, and the call's in a new `src/tests/uploads.rs`
against `src/tests/worker.rs`'s Worker. The asks refused before any
call are one test that reads a table of cases, and the answers refused
are another (`wrong-input-is-one-table-of-cases-for-each-input`): each
case names the scenario it holds, where a scenario names one. "An
upload given and not made" serves a second Worker that answers nothing,
names its origin in the URL, and asserts that no connection reached it.
No test names a tool (`weirs-test-code-names-no-tool-either`).

## Risks / Trade-offs

- [The TypeScript that weir's generator writes from these bodies
  differs in words from the cloud's hand-written file] → the cloud's
  pin writes its file from weir's schema, and its gate holds the two
  equal from then on. This change copies the cloud's descriptions for
  the new bodies, so the bodies' shapes and limits match.
- [`Call` gains a variant, so a caller that matches `Call` whole no
  longer builds] → each caller takes weir by revision and adds the arm
  when it takes this one. No crate of weir's matches `Call` outside
  `weir-attach`.
- [An upload's URL ends with the token, which may be minutes away] →
  the caller asks with a token that `sync_token` has just given or
  renewed, which lasts at least five minutes
  (`a-sync-token-is-renewed-five-minutes-before-its-end`), and asks
  again on a fresh token where an upload's URL has ended.
