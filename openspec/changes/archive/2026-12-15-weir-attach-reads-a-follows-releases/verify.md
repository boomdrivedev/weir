# Verify

The verification of `weir-attach-reads-a-follows-releases` on
`change/weir-attach-reads-a-follows-releases` at `ff838d25`, cut from
`bolt/weir-reads-a-follows-releases-for-the-host`.

The work holds. The checks pass, OpenSpec validates the change, every
task is done and its check passes, and the work meets every requirement
and scenario of the change's four specs.

## The gate's checks

`sluice exec bolt/weir-reads-a-follows-releases-for-the-host`, run once
with no command: **passed, 62 tasks** (63 completed). These are the
checks that the repository names for the projects that the branch
touches, each project's format, lint and typecheck among them
(`attach:lint` runs `cargo clippy -p weir-attach --all-targets`, so the
crate's tests build and lint clean), with `weir:lint`, `sign:lint`,
`signals:lint`, `schema-effect:typecheck` and
`schema-effect:lint-licenses`. sluice recorded 62 results under their
keys for `ff838d2`.

## OpenSpec

- `openspec validate weir-attach-reads-a-follows-releases --strict`:
  `Change 'weir-attach-reads-a-follows-releases' is valid`.
- `openspec instructions apply --change weir-attach-reads-a-follows-releases --json`:
  `state: all_done`, "All tracked tasks are complete." All 15 tasks are
  ticked.

## Each task's check

Each task's check, run as the task names it, through
`devenv shell -- moon run …`:

| task | check | outcome |
|---|---|---|
| 1.1 | `attach:test-files -- the_committed_rust` | pass, 1 test |
| 1.2 | `attach:test-files -- tests::names` | pass, 3 tests |
| 2.1 | `attach:test-files -- tests::bodies` | pass, 1 test |
| 2.2 | `attach:test-files -- tests::attach` | pass, 24 tests |
| 2.3 | `attach:test-files -- tests::schema` | pass, 29 tests |
| 2.4 | `attach:test` | pass, 245 tests; the 5 of `tests/cloud.rs` ignored, as they are without the cloud's local stage |
| 3.1 | `attach:test-files -- tests::statement` | pass, 7 tests |
| 3.2 | `attach:test-files -- tests::follows` | pass, 17 tests |
| 3.3 | `attach:test-files -- the_reads_refused_before_any_call` | pass, 1 test |
| 3.4 | `attach:test-files -- tests::follows` | pass, 17 tests |
| 3.5 | `attach:test-files -- tests::follows` | pass, 17 tests |
| 3.6 | `attach:test-files -- tests::retry` | pass, 15 tests |
| 3.7 | `attach:test-files -- tests::follows` | pass, 17 tests |
| 3.8 | `attach:test-files -- tests::schema` | pass, 29 tests |
| 3.9 | `root:lint-toml` | pass |

## The specs against the work

### follow-releases

- **The read posts the follow's drive, its id and the repository.**
  `follow_releases_within` in `src/follows.rs` reads the `host.toml` at
  the path through `attached`, which refuses `CallError::NotAttached`,
  takes the key kept for it, and `ask_follow_releases` in `src/calls.rs`
  posts `v3::FollowReleasesRequest` to `/host/v3/follow-releases` at
  the file's `cloud_origin`. The tests are `a_follows_read` and
  `a_read_for_a_host_that_is_not_attached`, which asserts that no
  connection reached the Worker.
- **The read's statement signs the drive, the follow and the
  repository.** `statement` in `src/statement.rs` takes the fields as
  pairs, refuses an empty one or one with a NUL byte by name, and signs
  them in order after the nonce; `Call::FollowReleases` names the
  context `follow releases`. The tests are `the_reads_statement`, which
  asserts the header's prefix for RFC 8032's first test key at
  1796000000 and a nonce of zeros and verifies the signature over the
  context, and `a_read_signed_by_the_key_of_its_host_toml`.
- **A read not of its version is refused before any call.** The request
  is held to `FollowReleasesRequest` in `Ask::new` before any try, and
  fails `CallError::Given` in words that name the field's place.
  `the_reads_refused_before_any_call` reads the three cases, a follow in
  upper case, a drive with a space and the repository `app`, asserts
  that the words name the case's field and no other, and that no
  connection reached the Worker.
- **The answer gives each component's head, moves and versions.**
  `FollowReleases::of_answer` gives the repository, the channel and each
  component in the answer's order, in `ComponentReleases`, `Head`,
  `Move`, `Release` and `Notes`. The tests are
  `a_followed_repositorys_releases`, over the published example with
  the channel `stable`, and `a_channel_that_no_promotion_moved`, over
  the published example of `edge`.
- **weir gives each move whole and checks none.** `Move::envelope` is
  the answer's text, and no code checks a signature, a predecessor or a
  head. Each type keeps its answer only as its caller holds it. The
  test is `an_envelope_that_no_key_signed`.
- **An answer that does not answer the read fails it.** `of_answer`
  refuses another repository, compared in any ASCII case, and
  `release_of` a publish time that does not read as RFC 3339; the
  generic answer check refuses a body the schema does not take. Each is
  `Failure::Unreadable`, not tried again. The tests are
  `another_repository_named`, `the_repository_in_another_case`,
  `an_answer_of_another_form` and `a_publish_time_not_in_rfc_3339`, each
  failure asserting one request and `is_tried_again` false.
- **A refusal of the read comes back in its own words.** `read_answer`
  reads a non-200 answer as `v3::Refusal`, which takes `follow`,
  `repository`, `unreachable` and `behind`. The tests are
  `a_follow_that_does_not_stand`, `a_repository_that_the_follow_does_not_read`
  and `a_removed_hosts_read`, each asserting `Failure::Refused` with the
  status, the `refused` and the words, one request, and
  `is_tried_again` false.
- **The read tries again under the token calls' policy.** The read goes
  through `asked` with the call's `Policy`, and each try signs a
  statement of its own at the time with the run added. The tests are
  `releases_not_ready`, two requests whose nonces differ and each
  verify under the host's key, and
  `a_forge_that_does_not_answer_to_the_end`, three requests and
  `Failure::Busy` 502 with its three tries and `is_tried_again` true.
- **The read runs to the family's limit and its caller's halt.**
  `follow_releases` gives `TRY_FOR` and the default policy, and `asked`
  reads the halt before each try. The test is `a_halted_read`, which
  asserts `weir_bounded::halted`'s words and no connection.
- **No word of the read holds its credential.** The test is
  `a_refused_reads_error`, which asserts that the error's text and debug
  form hold neither the nonce nor the signature of the header the
  Worker received, nor their first 12 characters.

### host-calls

- **The caller gives the calls' first word and scheme.** Unchanged in
  code; the docs of `src/statement.rs`, `src/calls.rs` and
  `src/error.rs` say that the statement keeps its form, version 1, at
  every version of the calls. Its test is
  `labels_of_the_wrong_form_are_refused`.
- **An attach sends the code, the key, the machine and the key's
  signature.** The attach posts `v3::AttachRequest` to
  `/host/v3/attach`. The tests are `the_attachs_body_and_signature` and
  `a_code_that_cannot_be_sent`.
- **An attach's answer is the host's attachment.** The attach gives
  each drive `stores: Some(...)` in the answer's order, an empty list
  where the answer lists none. The tests are `an_attach_answered`, with
  `atlas` holding `notes` and `ledger` and `boreas` none, and
  `another_host_named`.
- **The sync token and forge token calls send their one field.** Each
  posts to `/host/v3/<call>` under a statement of its one field. The
  tests are `a_forge_tokens_ask`, `a_forge_token_given` and the token
  tests of `src/tests/tokens.rs`.
- **An ask for uploads / for downloads posts a store's files on its
  sync token.** Each posts to `/host/v3/file-uploads` or
  `/host/v3/file-downloads` with no statement. The tests are
  `an_ask_for_two_files`, `uploads_asked_for_a_host_that_is_not_attached`,
  `an_ask_for_two_downloads` and
  `downloads_asked_for_a_host_that_is_not_attached`.

### host-calls-schema

- **Each body holds the fields of its call and no other.** The tests
  are `a_field_the_version_does_not_name`, `a_drive_with_no_name`, with
  the drive's `stores`, and `a_drive_with_no_stores`.
- **The bodies hold the limits that the Worker checks.** The tests are
  `an_empty_machine`, `a_refusal_of_no_check`,
  `the_refusals_of_a_token_and_of_a_removed_host`,
  `the_refusals_of_a_follows_read` and `a_stores_name_in_upper_case`.
- **The calls' bodies are the published schema of calls that weir
  pins.** `devenv.yaml` names `boomdrivedev/schemas` at
  `24b8acb5260d2cf1b58c520474f6976efd4f6529`, `flake: false`, and
  `devenv.lock` holds that revision with its hash. `src/bodies/` holds
  `mod.rs`, `v1.rs`, `v2.rs` and `v3.rs`, and `the_committed_rust`
  holds them to the generator's output. The test is `the_schema_read`,
  with versions 1, 2 and 3, version 3's fifteen bodies and eleven
  shared definitions, each body's every example taken.
- **weir-attach writes only a version that the pinned copy marks
  stable.** `bodies::VERSION` is 3, and no hand-written file names `v1`
  or `v2` of the generated modules. The test is
  `the_version_written_is_stable`.
- **The follow's read's bodies hold a follow and a channel's
  releases.** The tests are `a_move_with_no_predecessor`,
  `a_version_with_no_notes_field`, `a_follows_id_in_upper_case` and
  `a_digest_of_another_form`, over the published examples, and
  `the_body_of_a_follows_read`, which holds the captured body to
  `FollowReleasesRequest`.
- **The crate's test of tool names leaves out the generator's Rust.**
  `src/tests/names.rs` walks the crate but `src/bodies`, and its doc
  names `weirs-code-names-no-tool-of-the-family-and-no-source@3e9d1926a474`.
  The test is `the_crates_files_read_for_tool_names`.

### host-attachment

- **host.toml names the host, its account, the cloud, its drives and
  their stores.** `write_attachment` writes each drive's `stores` after
  its `name` where it is given. The tests are
  `the_file_of_an_attached_host`, `a_drive_written_with_no_name`,
  `stores_written_with_a_drive` and
  `the_attach_writes_each_drives_stores`, which asserts
  `stores = ["notes", "ledger"]` for `atlas` and `stores = []` for
  `boreas` in the file written.
- **A drive with no stores holds every store.** Unchanged in code. Its
  test is `stores_a_drive_holds`, over a drive that names its stores,
  one that names none and one whose stores are empty.

## What waits on the person

The tasks' workflow follow-up leaves two claims for the person to
accept or reject in Boom:
`weirs-code-names-no-tool-of-the-family-and-no-source@3e9d1926a474`,
on which the test of tool names rests, and
`a-drive-that-gives-no-stores-holds-every-store@eefb06e8a205`.
