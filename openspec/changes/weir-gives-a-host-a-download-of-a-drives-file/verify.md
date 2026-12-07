# Verify

The change `weir-gives-a-host-a-download-of-a-drives-file`, on
`change/weir-gives-a-host-a-download-of-a-drives-file` at `d7360397`,
cut from `bolt/a-host-downloads-a-drives-files-through-weir` at
`e1109212`. The work holds: the whole checks pass, every task is done,
the change validates strictly, and every requirement and scenario of
its two delta specs is met by a test of its name.

## The whole checks

`devenv shell -- moon run :#check-static :#check-fast`, run once: exit
0, 81 tasks completed (47 replayed from the cache), in 2 m 35 s.

- `check-static`: each project's `format`, `lint` and `typecheck`,
  `attach`'s among them, pass.
- `check-fast`: `root:format`, `lint-shell`, `lint-nix`, `lint-yaml`,
  `lint-toml`, `lint-json`, `hooks`, `toolchain`, `specs` (49 passed,
  0 failed), `changes` (1 open, valid under `openspec validate
  --strict` and archiving to specs that validate) and `changes-cases`
  (every case holds) pass, and each crate's tests pass with none
  failed.
- `attach:test`: 144 unit tests passed, none failed. The 5 tests of
  `tests/cloud.rs` are ignored, as each says, since they need the
  cloud in its local stage; the design leaves that tier out of this
  change.

## OpenSpec

- `openspec instructions apply --change
  weir-gives-a-host-a-download-of-a-drives-file --json`: state
  `all_done`, the 11 tasks 1.1 to 3.8 each done.
- `openspec validate weir-gives-a-host-a-download-of-a-drives-file
  --strict`: the change is valid.

## The specs against the work

Each scenario below is a test of its name in `crates/weir-attach`, and
each passed in the run above.

### host-calls-schema

| Requirement | Scenario | Test |
|---|---|---|
| The file downloads call's bodies hold a store's files and their downloads (added) | A downloads answer of a held file | `tests::schema::a_downloads_answer_of_a_held_file` |
| | A downloads answer of a file not held | `tests::schema::a_downloads_answer_of_a_file_not_held` |
| | A downloads answer with headers | `tests::schema::a_downloads_answer_with_headers` |
| The calls' bodies are a schema of calls in weir's tree (modified) | The schema read | `tests::schema::the_schema_read`: eleven bodies, four shared definitions |
| Each body weir sends and reads passes its schema (modified) | The bodies of the three calls | `tests::calls::the_bodies_of_the_three_calls` |
| | The body of an ask for uploads | `tests::uploads::the_body_of_an_ask_for_uploads` |
| | An uploads answer of another form | `tests::uploads::an_uploads_answer_of_another_form` |
| | The body of an ask for downloads | `tests::downloads::the_body_of_an_ask_for_downloads` |
| | A downloads answer of another form | `tests::downloads::a_downloads_answer_of_another_form` |
| A file is named by its fingerprint and its size (modified) | A fingerprint in upper case | `tests::schema::a_fingerprint_in_upper_case` |
| | A negative size | `tests::schema::a_negative_size` |
| | A size past what JavaScript holds | `tests::schema::a_size_past_what_javascript_holds` |
| | Too many files | `tests::schema::too_many_files` |
| | No file | `tests::schema::no_file` |
| | Download requests of another form | `tests::schema::download_requests_of_another_form`, a table of the five requests refused and one of 64 files taken |

The two new bodies, `schema/v1/FileDownloadsRequest.schema.json` and
`FileDownloadsAnswer.schema.json`, are closed objects of the fields the
requirement names, each file's `fingerprint` and `size` a `$ref` to
`shared.schema.json`. Each description is the cloud's in
`workers/control-plane/src/host-api/v1.ts` at `53924671`, word for
word, read from boomdrivedev/boomdrive-cloud at that commit.
`the_committed_rust` holds `src/bodies/` to what the generator writes.

### host-calls

| Requirement | Scenario | Test |
|---|---|---|
| An ask for downloads posts a store's files on its sync token (added) | An ask for two downloads | `tests::downloads::an_ask_for_two_downloads` |
| | Downloads asked for a host that is not attached | `tests::downloads::downloads_asked_for_a_host_that_is_not_attached` |
| An ask for downloads not of its version is refused before any call (added) | Too many downloads asked | `tests::downloads::the_asks_for_downloads_refused`, its case of that name |
| | A download's fingerprint in upper case asked | the same test, its case of that name |
| A downloads answer gives each file's download or not held, in the order asked (added) | A file given for download | `tests::downloads::a_file_given_for_download` |
| | A file not held for download | `tests::downloads::a_file_not_held_for_download` |
| | Downloads answered in another order | `tests::downloads::the_downloads_answers_refused`, its case of that name |
| | A held file with no URL | the same test, its case of that name |
| weir fetches no file's bytes (added) | A download given and not fetched | `tests::downloads::a_download_given_and_not_fetched` |
| The file downloads call tries again under the token calls' policy (added) | A busy Worker asked for downloads | `tests::retry::a_busy_worker_asked_for_downloads` |
| No word of a download holds its credential (added) | A downloads answer's debug form | `tests::downloads::a_downloads_answers_debug_form` |
| | A refused download ask's error | `tests::downloads::a_refused_download_asks_error` |
| An answer that refuses the call is never tried again (modified) | A refusal tried once | `tests::retry::a_refusal_tried_once` |
| | A server's error tried once | `tests::retry::a_servers_error_tried_once` |
| | A token refused | `tests::retry::a_token_refused` |
| | A download's token refused | `tests::retry::a_downloads_token_refused` |
| | A store refused downloads | `tests::retry::a_store_refused_downloads` |

The code meets each requirement's text as well as its scenarios:

- `calls::ask_file_downloads` posts `downloads::request(token.store(),
  files)` through `asked` with `Authorization: Bearer <token>` and the
  call's `Policy`, and signs no statement (`Call::FileDownloads` has no
  context name). `file_downloads_within` reads the `cloud_origin` of
  `host.toml` first and fails `NotAttached` with nothing sent where none
  is.
- The request is checked against `FileDownloadsRequest` before any
  try, and `files::requested` refuses a size past `i64::MAX`. Both
  refusals name a place and a keyword and no value, so they hold no
  fingerprint, size, store or token.
- `FileDownloads::of_answer` checks the store, the count, and each
  place's fingerprint and size through `files::answered`. `download_of`
  then refuses a held file without its URL or its end, a file not held
  that carries a URL, and an end not in RFC 3339. Each refusal is
  `Failure::Unreadable`, and its words name no URL.
- The `Debug` of `FileDownloads`, `FileDownload` and `Download` is
  written by hand. It shows the store, each file's fingerprint and
  size, its variant (`Download` or `NotHeld`) and its end, and never
  the URL. `Download::url` is the one way to read the URL. No code
  path makes a request to a download's URL.
- `StoreFile` and `FILES_PER_ASK` moved to `src/files.rs` and are
  exported from `lib.rs` as before. No test in
  `src/tests/uploads.rs` changed in the branch.

## Outcome

The whole checks pass and the work holds. The change is archived with
`openspec archive weir-gives-a-host-a-download-of-a-drives-file --yes`.
