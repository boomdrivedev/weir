# Verify: weirs-host-calls-hold-the-file-uploads-call

The branch `change/weirs-host-calls-hold-the-file-uploads-call` at
`7d52085`, checked on 2026-12-06. The work holds: each check passes,
each task is done, the change validates, and a passing test holds each
requirement and scenario of both delta specs.

## The whole checks

Each layer ran once, through the shell, as CLAUDE.md names them.

| Command | Outcome |
|---|---|
| `devenv shell -- moon run :#check-static` | passed, exit 0: 55 tasks completed (44 cached) |
| `devenv shell -- check-fast` | passed, exit 0: 77 tasks completed (44 cached) |

In `check-fast`, every crate's `cargo test` reports `0 failed`.
`attach:test` passed 119 tests, and its 5 ignored tests are the live
tier's (`tests/cloud.rs`). `specs`, `changes` and `changes-cases`
passed: the change archives cleanly.

## OpenSpec

| Command | Outcome |
|---|---|
| `openspec instructions apply --change weirs-host-calls-hold-the-file-uploads-call --json` | `state: all_done`: 10 of 10 tasks done (1.1 to 1.3, 2.1 to 2.7) |
| `openspec validate weirs-host-calls-hold-the-file-uploads-call --strict` | `Change 'weirs-host-calls-hold-the-file-uploads-call' is valid` |

## host-calls-schema

| Requirement | Scenario | Held by |
|---|---|---|
| The file uploads call's bodies hold a store's files and their uploads | A file not held | `tests::schema::a_file_not_held` |
| | A file held | `tests::schema::a_file_held` |
| | A header the version does not name | `tests::schema::a_header_the_version_does_not_name` |
| A file is named by its fingerprint and its size | A fingerprint in upper case | `tests::schema::a_fingerprint_in_upper_case` |
| | A negative size | `tests::schema::a_negative_size` |
| | Too many files | `tests::schema::too_many_files` (65 refused, 64 taken) |
| | No file | `tests::schema::no_file` |
| The calls' bodies are a schema of calls in weir's tree | The schema read | `tests::schema::the_schema_read`: nine bodies and the four definitions `expires_at`, `fingerprint`, `repository` and `size` |
| The bodies hold the limits that the Worker checks | An empty machine, A refusal of no check | existing tests, unchanged |
| | The refusals of a token and of a removed host | `tests::schema::the_refusals_of_a_token_and_of_a_removed_host` |
| Each body weir sends and reads passes its schema | The bodies of the three calls | existing test, unchanged |
| | The body of an ask for uploads | `tests::uploads::the_body_of_an_ask_for_uploads` |
| | An uploads answer of another form | `tests::uploads::an_uploads_answer_of_another_form` |

`schema/v1/` holds `FileUploadsRequest.schema.json` and
`FileUploadsAnswer.schema.json` as design decision 1 gives them:
closed objects, `files` of 1 to 64 in the request, `headers` closed
with both headers required, and examples whose store is
`test_7c9e6679-7425-40de-944b-e07fc1f90ae7`. `shared.schema.json`
defines `fingerprint` (`^[0-9a-f]{64}$`) and `size` (an integer with
`minimum` 0). In `Refusal.schema.json`, `refused` ends with
`forge-failed`, `token`, `removed`, and the schema has an example of
each. `the_committed_rust` passes, so `src/bodies/v1.rs` is what the
generator writes. `Body::ALL` holds the nine bodies.

## host-calls

| Requirement | Scenario | Held by |
|---|---|---|
| An ask for uploads posts a store's files on its sync token | An ask for two files | `tests::uploads::an_ask_for_two_files`: one POST at `/host/v1/file-uploads` with `Bearer bds1.abc` and the files in the order given |
| | Uploads asked for a host that is not attached | `tests::uploads::uploads_asked_for_a_host_that_is_not_attached`: `NotAttached`, and no connection |
| An ask for uploads not of its version is refused before any call | Too many files asked, A fingerprint in upper case asked | `tests::uploads::the_asks_for_uploads_refused`, a table of cases: no file, 65 files, upper case, a size past `i64::MAX`. Each is `Given`, names the body and none of the values, and makes no connection |
| An uploads answer gives each file held or its upload, in the order asked | A file not held | `tests::uploads::a_file_not_held`: the URL, the two headers and the end |
| | A file held | `tests::uploads::a_file_held` |
| | Files answered in another order, A file not held with no URL | `tests::uploads::the_uploads_answers_refused`, a table of nine cases (each fault that the requirement lists). Each is `Unreadable`, names the call, makes one request and holds no URL |
| weir sends no file's bytes | An upload given and not made | `tests::uploads::an_upload_given_and_not_made`: the second server gets no connection |
| The file uploads call tries again under the token calls' policy | A busy Worker asked for uploads | `tests::retry::a_busy_worker_asked_for_uploads`: two requests with the same `Authorization` |
| No word of an upload holds its credential | An uploads answer's debug form | `tests::uploads::an_uploads_answers_debug_form`: the fingerprint, the store and the end are in it, and no part of the URL |
| | A refused ask's error | `tests::uploads::a_refused_asks_error`: no `secret`, `bds1.` or `Bearer` in its text or its debug form |
| A refused call names the Worker's check | A statement refused, An answer of another form | existing tests, unchanged |
| | A removed host's ask | `tests::refusals::a_removed_hosts_ask` |
| An answer that refuses the call is never tried again | A refusal tried once, A server's error tried once | existing tests, unchanged |
| | A token refused | `tests::retry::a_token_refused`: one request, `Refused` 401 `token`, and `is_tried_again` false |

The code does what design decisions 3 to 5 say:

- `ask_file_uploads` posts through `asked` with `Policy::default()`.
  It sends `Authorization: Bearer <token>` through the header that
  `calls.rs` marks sensitive, and it signs no statement.
- `Call::FileUploads` has no `context_name`, so `statement` refuses
  to form one for it.
- `FILES_PER_ASK` is 64.
- `FileUploads`, `FileUpload` and `Upload` implement `Debug` by hand
  and show no URL. `Upload::url` is the one way to read a URL.
- `lib.rs` exports `file_uploads`, `FileUpload`, `FileUploads`,
  `StoreFile`, `Upload` and `FILES_PER_ASK`.
- The docs of `lib.rs`, `calls.rs` and `uploads.rs`, and the crate's
  `Cargo.toml` description, say that the crate makes four calls.
  Each doc names the claims it rests on.

## Observation outside the change

The doc of `crates/weir-attach/src/policy.rs` names `sluice` ("every
call that sluice makes to a remote runs under"). That text is older
than this change, which only rewrapped the line. The crate's
`tests::names` test passes because its `RULED_OUT` list leaves out
`sluice`. Whether
`weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da`
covers the merge queue is a question about that list, not about this
change. The change added no tool name, so this does not block it.
