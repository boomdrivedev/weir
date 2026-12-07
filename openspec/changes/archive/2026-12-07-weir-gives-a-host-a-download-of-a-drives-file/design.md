# Design

## Context

See proposal.md, "Why". The tree as it stands:

- `crates/weir-attach/schema/v1/` holds nine bodies and the shared
  definitions `repository`, `expires_at`, `fingerprint` and `size`, the
  last with a `maximum` of 9007199254740991. `src/bodies/` is what
  `weir schema gen crates/weir-attach/schema --calls --rust
  crates/weir-attach/src/bodies` writes from it, and
  `src/tests/schema.rs`'s `the_committed_rust` fails where the two
  differ. `src/bodies.rs` builds each body into the crate as a `Body`,
  and `check` holds a value to it. The generator gives the shared
  definitions one Rust type each, `v1::Fingerprint` and `v1::Size`, which
  every body that names a file shares.
- `src/uploads.rs` holds the file uploads call: `FILES_PER_ASK`,
  `StoreFile`, `FileUploads`, `FileUpload`, `Upload`, `file_uploads`,
  `file_uploads_within`, the request of an ask, which refuses a size past
  `i64::MAX` naming the file's place, and the reading of an answer, which
  checks the store, the count of files and each file's fingerprint and
  size at its place before it reads what is particular to an upload.
  `src/calls.rs` holds `ask_file_uploads`, which posts through `asked`
  with `Authorization: Bearer <token>` under the token calls' `Policy`.
  `Call::FileUploads` has the words `the file uploads call`, the path
  `file-uploads` and no context name.
- The cloud's Worker answers `POST /host/v1/file-downloads` under
  `Authorization: Bearer bds1.<secret>`, a sync token of the store the
  body names, whose end has not passed. Its body is that of
  `file-uploads`: `store`, and from 1 to 64 files by `fingerprint` and
  `size`. For each file that R2 holds under the store's drive at its
  size and with its checksum, it answers `held` true, a presigned GET of
  the file's key, which signs `host` alone, and `expires_at`, the sync
  token's end; each other file it answers `held` false with no URL. It
  refuses a token not of the store 401 `token`, a store whose events
  list no files 404 `store`, and a body not of its version 400 `body`,
  and adds no refusal to `Refusal`.
- The cloud's bodies stand in `workers/control-plane/src/host-api/v1.ts`
  of boomdrivedev/boomdrive-cloud at `53924671`, on its main:
  `FileDownloadsRequest` and `FileDownloadsAnswer` there are what this
  change writes into weir's schema.

The claims this design relies on, as `boom query --path weir:<file>`
gives them for the files it touches:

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
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`
- `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`
  and `weirs-test-code-names-no-tool-either@eefaa714b65f`
- `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`
  and `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`

The design departs from none of them.

## Goals / Non-Goals

**Goals:**

- weir's schema of calls holds every body that the cloud's version 1
  speaks, the file downloads call's among them, so the cloud can pin it
  and generate its `host-api/v1.ts` from it.
- A tool asks for its store's downloads through `weir-attach`, under the
  family's one limit, halt and retry policy, as it asks for its uploads.
- The two file calls name a file, bound an ask and check an answer's
  files by one piece of code.

**Non-Goals:**

- Fetching a file's bytes. The tool that needs the file gets it by the
  URL weir gives. weir starts no transfer, reads no file and writes none.
- Renewing the sync token for the ask. The tool holds its store's token
  already (`a-store-syncs-with-its-object-while-host-toml-names-its-drive`)
  and gets it from `sync_token`.
- The cloud's pin of weir's schema, and a test of `tests/cloud.rs`
  against the cloud's local stage for the call. The cloud's own tests
  prove its side, its local stage's download among them; weir's unit
  tests prove weir's against a Worker served on 127.0.0.1, as for the
  file uploads call.
- A change to the file uploads call's behaviour or words. Its tests pass
  unchanged.

## Decisions

### 1. The call's bodies are version 1, as the cloud wrote them

`v1/FileDownloadsRequest.schema.json` and
`v1/FileDownloadsAnswer.schema.json` hold the cloud's two bodies, field
for field, with its descriptions:

```json
{ "store": "test_7c9e6679-7425-40de-944b-e07fc1f90ae7",
  "files": [ { "fingerprint": "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824", "size": 5 } ] }
```

```json
{ "store": "test_7c9e6679-7425-40de-944b-e07fc1f90ae7",
  "files": [ { "fingerprint": "2cf2…9824", "size": 5, "held": true,
               "url": "https://files.example/drives/7c9e…/files/2cf2…9824?X-Amz-Expires=900&X-Amz-Signature=feedface",
               "expires_at": "2026-12-01T10:15:00Z" } ] }
```

The request is `FileUploadsRequest`'s form under its own name and
descriptions: `store`, and `files` of `minItems` 1 and `maxItems` 64,
each a closed object of `fingerprint` and `size` by `$ref` to
`shared.schema.json`. In the answer, `fingerprint`, `size` and `held`
are required, and `url` and `expires_at` are not: JSON Schema of both
sides' keywords cannot say that a held file carries both, so weir's
reading says it (decision 4). The answer's file has no `headers`, since
a GET sends none of its own, and its closed object refuses one. Each
description is the cloud's in `host-api/v1.ts`, word for word. Each body
gives examples, as every body of the version does, whose store is
`test_<drive>` and which name no tool: the request's two files, and the
answer's a file held and a file not held.

The call joins version 1, as the file uploads call did. The cloud speaks
it under `/host/v1/`, and it changes no body that a weir of an earlier
revision sends or reads. It needs no refusal of its own: the cloud
refuses it `token`, `store` and `body`, each of which `Refusal` holds.

- Not taken: one shared definition of a request's files, which both
  requests `$ref`. The cloud wrote each request whole, and the
  TypeScript that weir's generator writes for the cloud's pin would
  differ from its file.
- Not taken: `headers` in the answer, empty or optional, so the two
  answers have one form. The cloud's answer has none, and the pin
  compares the two.

### 2. The two file calls share one module of what they have alike

A new `src/files.rs` holds what both file calls read: `StoreFile` and
`FILES_PER_ASK`, moved there from `src/uploads.rs`, the files of a
request as the generated `v1::Fingerprint` and `v1::Size`, refusing a
size past `i64::MAX` naming the call and the file's place, and the check
that an answer gives the store asked and, at each place, the file asked
there, by fingerprint and size, in words that name the call's answers
(`uploads` or `downloads`) and no URL. `src/uploads.rs` keeps what is
an upload's alone, `src/downloads.rs` holds what is a download's alone,
and each reads `src/files.rs`. `src/lib.rs` exports `StoreFile` and
`FILES_PER_ASK` from their new module, so every public path of the
crate stays as it is.

`FILES_PER_ASK`'s doc says that it bounds an ask for uploads and an ask
for downloads, the bound the Worker checks for each and each request's
schema holds. The words of the file uploads call stay as they are, so
its tests pass unchanged.

- Not taken: `src/downloads.rs` reading `StoreFile` and `FILES_PER_ASK`
  from `src/uploads.rs`, and checking its answer's files by a copy of
  the uploads' check. Two checks of one pairing would drift, and the
  bound would be documented as the uploads' alone.
- Not taken: one generic call over both, with a trait of its bodies.
  The two answers read different fields, and the generated types share
  no trait; a trait would be the crate's own code over the generator's.

### 3. `file_downloads` asks on the store's sync token, under the token calls' policy

`weir_attach::file_downloads(path, token, files, halt)` is async on its
caller's runtime, as every call is. It reads the `host.toml` at `path`
for its `cloud_origin`, refuses `CallError::NotAttached` where none is
there, and reads no key. It posts `FileDownloadsRequest`, whose `store`
is `token.store()` and whose `files` are the caller's `StoreFile`s in
the order given, to `<origin>/host/v1/file-downloads` with
`Authorization: Bearer <token>`. `file_downloads_within` takes a try
limit and a `Policy` beside them, as `file_uploads_within` does, so a
test can use shorter ones. The ask itself is `ask_file_downloads` in
`src/calls.rs`, beside `ask_file_uploads`.

`Call` gains `FileDownloads`, whose words are `the file downloads call`
and whose path is `file-downloads`; `Call::context_name` gives it none,
since it signs no statement, and `answer_of` gives
`Body::FileDownloadsAnswer`. `Body` gains `FileDownloadsRequest` and
`FileDownloadsAnswer`, and `Body::ALL` holds the eleven bodies.

The call runs through `asked` with `Policy::default()`, the policy of
the other token calls: it tries again after a try that reached no
Worker, a try at its limit and a busy answer, each try sending the same
token, since the cloud takes the token again and keeps no nonce for the
ask. A refusal ends it at once: a caller refused `token` asks
`sync_token` again with no held token and then asks again, and a caller
refused `store` asks no more, since its store's events list no files.

The request's schema holds the bound of 64, the fingerprint's form and
the size's `maximum`, so `Ask::new` refuses an ask of no file, of 65
files, of a fingerprint in upper case or of a size past
9007199254740991 before any call, naming the place and the keyword that
failed and none of the values.

- Not taken: a statement that the host's key signs. The cloud takes the
  sync token for this call, and the tool that fetches holds the token,
  not the key.
- Not taken: weir cutting a long list into asks of 64 itself, for the
  reason the file uploads call does not: a caller would get one answer
  from several calls, each of which can fail on its own.

### 4. weir reads the answer as the files it asked, in order

A 200 answer passes `FileDownloadsAnswer`'s schema first, as every
answer does. weir then reads it as `FileDownloads`: the store, and one
`FileDownload` for each file asked, in the order asked, each
`FileDownload::Download(Download)` or `FileDownload::NotHeld(StoreFile)`,
a `Download` holding the file, its URL and its end parsed from
RFC 3339. `FileDownload::file` gives the file asked either way.

weir fails the call `Failure::Unreadable`, naming it, where the answer
does not answer what was asked: another store, another count of files,
or a file whose fingerprint or size is not that of the file asked at
its place, by decision 2's one check; a held file that lacks its URL or
its end; a file not held that carries a URL; or an end not in
RFC 3339. weir does not judge the URL: R2 refuses a GET whose signature
does not match it.

The variant that carries a URL is named for what the caller does with
it, as `FileUpload::Upload` is; the other names what the cloud said.

- Not taken: the answer's files given as the Worker spelled them, with
  `url` an `Option`. Each caller would check the same pairing and the
  same two fields itself.

### 5. Neither the token nor a URL enters weir's words

A presigned GET is a credential until it ends: whoever holds it can
read the file. So `Download`'s, `FileDownload`'s and `FileDownloads`'
debug forms show the store and each file's fingerprint, size, whether
it is held and its end, and never a URL, and `Download::url` is the one
way to read it. The token is sent as a sensitive header, as the other
calls' credentials are, and no error holds it
(`no-record-of-weirs-holds-a-secret`). weir keeps neither past the call
(`no-crate-keeps-state-or-outlives-its-call`).

### 6. Tests are units against the Worker on 127.0.0.1

Each scenario of the two deltas is a unit test of `weir-attach`
(`logic-is-tested-as-units-and-few-tests-run-the-binary`), named for
its scenario: the schema's in `src/tests/schema.rs`, the call's in a new
`src/tests/downloads.rs` against `src/tests/worker.rs`'s Worker, and the
two refusals that end the call in `src/tests/retry.rs`. The asks
refused before any call are one test that reads a table of cases, the
download requests that the schema refuses another, and the answers
refused a third (`wrong-input-is-one-table-of-cases-for-each-input`):
each case names the scenario it holds, where a scenario names one. "A
download given and not fetched" serves a second Worker that answers
nothing, names its origin in the URL, and asserts that no connection
reached it. No test names a tool (`weirs-test-code-names-no-tool-either`).
The tests of `src/tests/uploads.rs` stay as they are, and prove that the
move of decision 2 left the file uploads call as it was.

## Risks / Trade-offs

- [The TypeScript that weir's generator writes from these bodies
  differs from the cloud's hand-written file] → the bodies copy the
  cloud's fields, limits and descriptions; the cloud's pin then writes
  its file from weir's schema, and its gate holds the two equal. The
  one difference that stands, `size`'s `maximum`, stood already for the
  file uploads call, and refuses nothing that the cloud's TypeScript
  takes.
- [`Call` gains a variant, so a caller that matches `Call` whole no
  longer builds] → each caller takes weir by revision and adds the arm
  when it takes this one. No crate of weir's matches `Call` outside
  `weir-attach`.
- [A download's URL ends with the token, which may be minutes away] →
  the caller asks with a token that `sync_token` has just given or
  renewed, which lasts at least five minutes
  (`a-sync-token-is-renewed-five-minutes-before-its-end`), and asks
  again on a fresh token where a download's URL has ended.
- [The move of decision 2 changes the file uploads call by mistake] →
  its tests stand unchanged, its words among them, and run in the same
  task as the move.
