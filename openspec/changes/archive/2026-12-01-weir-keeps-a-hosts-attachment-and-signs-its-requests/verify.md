# Verify: weir-keeps-a-hosts-attachment-and-signs-its-requests

Verified on `change/weir-keeps-a-hosts-attachment-and-signs-its-requests`
at `04ecfef`, cut from `main`, on 2026-11-30.

**Verdict: the work holds.** The whole checks pass, OpenSpec reads every
task done and the change valid, and the work meets every requirement and
scenario of the change's seven specs.

## The whole checks

`devenv shell -- check-fast` (`moon run :#check-fast`), run once. Every
task of the repository is tagged `check-fast`, so this is the whole
checks.

- Exit 0. `Tasks: 73 completed (2 cached)`, in 1m 20s.
- Every project ran its checks: `root` (format, lint-shell, lint-nix,
  lint-yaml, lint-toml, lint-json, hooks, toolchain, specs, changes,
  changes-cases), `schema-effect` (format, lint, typecheck, test, bundle),
  and each crate's format, lint, typecheck and test, `attach` among them.
- `attach:test`: 72 passed, and 4 ignored. The 4 ignored tests are
  `tests/cloud.rs`, which need the cloud's Worker in its local stage and
  run only by `attach:cloud` (see "The proof against the cloud's Worker"
  below).
- The checks print one warning, `Failed to replace env in config:
  ${NODE_AUTH_TOKEN} in .npmrc`, from `root:install`,
  `schema-effect:typecheck` and `schema-effect:bundle`. It fails no task.

## OpenSpec

- `openspec instructions apply --change weir-keeps-a-hosts-attachment-and-signs-its-requests --json`:
  `state: all_done`, 33 of 33 tasks complete, 0 remaining.
- `openspec validate weir-keeps-a-hosts-attachment-and-signs-its-requests --strict`:
  `Change 'weir-keeps-a-hosts-attachment-and-signs-its-requests' is valid`,
  exit 0.

## The proof against the cloud's Worker

The requirement "A tool on an attached host gets a sync token from the
cloud's Worker" is held by `tests/cloud.rs`, which no gate runs. It was
run once for this report as task 10.2 gives it:
`WEIR_ATTACH_CLOUD_TREE` a scratch worktree of boomdrive-cloud's `main`
(`bed03131`), made from the host's clone and removed afterwards,
`WEIR_ATTACH_WORD=boomdrive`, `WEIR_ATTACH_SCHEME=BoomdriveHost`, then
`devenv shell -- moon run attach:cloud`.

- Exit 0. The cloud's `control-plane:preview` served its local stage, and
  `cargo test -p weir-attach --test cloud -- --ignored` gave 4 passed:
  `attached_given_and_renewed`, `an_attach_resent`,
  `a_store_of_no_drive_of_the_account` and
  `a_forge_tokens_statement_taken`.
- The script's stop ran on exit: nothing listened on the stage's port
  afterwards.

## Requirements and scenarios

Each scenario has a test of its name, and each of those passed in the
run above. The code was also read against each requirement's text.

### call-schema

| Requirement | Scenarios, and the tests that hold them | Holds |
|---|---|---|
| A schema of calls has a store's schema's form, with no permission | A body read (`schema:tests::calls::a_body_read`); A body that names a permission (`a_body_that_names_a_permission`); A store's schema read as a schema of calls (`a_stores_schema_read_as_a_schema_of_calls`) | yes |
| Each body is a plain Rust type | A body in Rust (`tests/greetings.rs`, `a_body_reads_its_example_and_writes_it_back`, and `the_rust_of_calls_names_no_livestore_item`); An unknown field in a body (`an_unknown_field_in_a_body_is_refused`) | yes |
| Each body is an Effect Schema in TypeScript | A body in TypeScript ("writes each body as an Effect Schema"); The bodies' instances ("decodes each body's example and refuses each refused instance"); The generated TypeScript of calls is typed (`schema-effect:typecheck`) | yes |
| A file of calls says what wrote it | The comment of a file of calls (`the_rust_of_calls_begins_each_file_with_its_comment`, "begins each file of calls with its comment"); Two folders, one schema of calls (`two_folders_one_schema_of_calls`) | yes |
| The check holds a schema of calls as it holds a store's | The committed Rust of calls (`check_passes_where_the_rust_of_calls_is_alike`) | yes |

### weir-command

| Requirement | Scenarios, and the tests that hold them | Holds |
|---|---|---|
| The schema commands take a schema of calls | A schema of calls written (`weir:schema::schema_calls_gen_writes_both_sides`); A schema of calls checked (`schema_calls_check_passes_where_alike`); A schema of calls read as a store's (`schema_calls_read_as_a_stores_is_refused`) | yes |

### host-calls-schema

| Requirement | Scenarios, and the tests that hold them | Holds |
|---|---|---|
| The calls' bodies are a schema of calls in weir's tree | The schema read (`attach:tests::schema::the_schema_read`) | yes |
| Each body holds the fields of its call and no other | A field the version does not name (`a_field_the_version_does_not_name`); A drive with no name (`a_drive_with_no_name`) | yes |
| The bodies hold the limits that the Worker checks | An empty machine (`an_empty_machine`); A refusal of no check (`a_refusal_of_no_check`) | yes |
| Each body weir sends and reads passes its schema | The bodies of the three calls (`tests::calls::the_bodies_of_the_three_calls`); `post` holds each request to its schema before the halt and the try, and each 200 answer before it reads it | yes |
| The calls' Rust is what weir's generator writes | The committed Rust (`the_committed_rust`) | yes |

The schema's files were read against the requirement's text: each body is
closed, each field required but a drive's `name`, `machine` 1 to 255
characters, `repository` the pattern given, and `refused` the twelve
checks given.

### host-attachment

| Requirement | Scenarios, and the tests that hold them | Holds |
|---|---|---|
| host.toml names the host, its account, the cloud and its drives | The file of an attached host (`the_file_of_an_attached_host`); A drive with no name (`a_drive_written_with_no_name`) | yes |
| weir reads host.toml at the path its caller gives | No file (`no_file`); A file weir wrote (`a_file_weir_wrote`) | yes |
| weir reads host.toml whole and refuses a file it cannot read | A key in a drive that weir does not name (`a_key_in_a_drive_that_weir_does_not_name`); A later format (`a_later_format`); Two refusals at once (`two_refusals_at_once`), with `a_file_that_is_not_toml` and `a_value_of_another_type` beside them | yes |
| A tool's own keys in host.toml are kept as given | A tool's ask read (`a_tools_ask_read`); A tool's ask written again (`a_tools_ask_written_again`) | yes |
| The cloud's origin is an origin, and plain HTTP is for this machine alone | An origin of this machine over HTTP; Another machine over HTTP; An address with a path (`tests::origin`) | yes |
| weir writes host.toml only where it is missing or the attach wrote it | A file a person wrote (`a_file_a_person_wrote`); A file the attach wrote (`a_file_the_attach_wrote`); The check before an attach (`the_check_before_an_attach`) | yes |
| A reader never sees a part of host.toml | The folder after a write (`the_folder_after_a_write`); `write_attachment` writes a temporary file in the same folder, syncs it and persists it onto the path | yes |

### host-key

| Requirement | Scenarios, and the tests that hold them | Holds |
|---|---|---|
| A host's key is an Ed25519 key pair made on the host | The id of a known key (`the_id_of_a_known_key`, `hst-21fe31dfa154a261626bf854046fd227`); Two keys made (`two_keys_made`) | yes |
| The key is named in the store by its host.toml's path | The account of a path (`the_account_of_a_path`, `453ff9fd…b405`); A relative path (`a_relative_path`) | yes |
| On macOS the key is kept and read through /usr/bin/security alone | A key kept and read back, and No key kept under a name (each run on this macOS host against a keychain made in a scratch folder); The key on no command line (`the_key_on_no_command_line`) | yes |
| A host with no credential store weir can use keeps no key | Another operating system (`another_operating_system`) | yes |
| An attach takes the kept key, or a new one only on the caller's ask | A host whose host.toml was lost; A new key asked for; A store that does not give the key back (`tests::key`) | yes |
| A call takes the key of its host.toml's host | A key of another host (`a_key_of_another_host`) | yes |
| No word of weir's holds the key | A key's debug form (`a_keys_debug_form`) | yes |

### host-calls

| Requirement | Scenarios, and the tests that hold them | Holds |
|---|---|---|
| The caller gives the calls' first word and scheme | A word with a space (`a_word_with_a_space`) | yes |
| A statement is the key's signature over the call's context | A sync token's statement (`a_sync_tokens_statement`, the header's prefix exact and the signature verified strictly); A forge token's context (`a_forge_tokens_context`); A fresh nonce for each statement (`a_fresh_nonce_for_each_statement`) | yes |
| No field of a context holds a NUL byte | A store id with a NUL byte (`a_store_id_with_a_nul_byte`) | yes |
| An attach sends the code, the key, the machine and the key's signature | The attach's body and signature (`the_attachs_body_and_signature`, the code's digest `sha256:cedec921…a348`); A code that cannot be sent (`a_code_that_cannot_be_sent`) | yes |
| An attach's answer is the host's attachment | An attach answered (`an_attach_answered`); Another host named (`another_host_named`) | yes |
| The sync token and forge token calls send their one field | A forge token's ask (`a_forge_tokens_ask`); A forge token given (`a_forge_token_given`) | yes |
| A refused call names the Worker's check | A statement refused (`a_statement_refused`); An answer of another form (`an_answer_of_another_form`), with `a_redirect_is_not_followed`, `an_answer_past_64_kib` and `another_status_with_no_refusal` beside them | yes |
| Each try runs to the family's limit and its caller's halt | A Worker that never answers (`a_worker_that_never_answers`, stopped at 300 ms, one connection); A halted call (`a_halted_call`, no connection); No Worker at the origin (`no_worker_at_the_origin`) | yes |
| No word of a call holds a credential | A refused attach's error (`a_refused_attachs_error`); the schema check names each place and keyword and no part of the value | yes |

### host-sync-tokens

| Requirement | Scenarios, and the tests that hold them | Holds |
|---|---|---|
| A sync token is the Worker's token, its store and its end | A token given (`a_token_given`); A token of another store (`a_token_of_another_store`) | yes |
| A sync token is due for renewal five minutes before its end | Six minutes left (`six_minutes_left`); Five minutes left (`five_minutes_left`) | yes |
| weir renews a held token before it ends, and keeps none | A held token not due; A held token due; A held token of another store (`tests::tokens`) | yes |
| A sync token is asked for under the attachment of host.toml | A host that is not attached (`a_host_that_is_not_attached`) | yes |
| A tool on an attached host gets a sync token from the cloud's Worker | Attached, given and renewed; An attach resent; A store of no drive of the account; A forge token's statement taken (`tests/cloud.rs`, passed by `attach:cloud` above) | yes |

## Notes

These hold the specs, and need no work before the archive.

- A tool's own key whose value is not a table, such as `foo = 1`, is
  written after `cloud_origin` and before the `[[drives]]` tables. TOML
  cannot hold a plain key after a table at its root. The requirement's
  scenario is a table, which is written after the drives, and either form
  reads back as the same attachment.
- `attach:cloud` has no layer and runs in no gate, as its moon comment
  says, so the run above is this report's own, and no gate repeats it.
