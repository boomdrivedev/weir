# Verify

The change `weir-opens-a-tools-store-and-syncs-it-while-attached`, on
`change/weir-opens-a-tools-store-and-syncs-it-while-attached` at
`8dd7e91`, cut from `main` at `def4ff5`.

**Outcome: the work holds.** The whole checks pass, every task is done,
the change validates strictly, and each requirement and scenario of its
three delta specs is met by the work. The change is archived with
`openspec archive weir-opens-a-tools-store-and-syncs-it-while-attached --yes`.

## The whole checks

`devenv shell -- check-fast` (`moon run :#check-fast`) ran once, and
exited 0: `Tasks: 77 completed (69 cached)`, in 3 seconds. A cached task
replays a run that passed on this host with the same inputs.

- **root:** `format` (`formatted 622 files (0 changed)`), `lint-shell`,
  `lint-nix`, `lint-yaml`, `lint-toml`, `lint-json`, `hooks`,
  `toolchain`, `specs` (`Totals: 40 passed, 0 failed`), `changes`
  (`changes: 1 open, each valid under openspec validate --strict and
  archiving to specs that are`) and `changes-cases` (`changes-cases:
  every case holds`) passed.
- **Each crate's `format`, `lint`, `typecheck` and `test`:** `adapters`,
  `attach`, `bounded`, `branch`, `cadence`, `capture`, `delivery`,
  `engine`, `kinds`, `pack`, `policy`, `resident`, `schema`, `signals`
  and `weir` passed, and `schema-effect`'s `format`, `lint`,
  `typecheck`, `bundle` and `test`.
- **resident:test:** `34 passed; 0 failed`, ran fresh, among them
  `tests::backend::the_drive_local_beside_a_host_toml_that_does_not_read`
  and `tests::names::the_code_names_no_tool_of_the_family`, and
  `tests/cloud.rs`'s one test ignored, as its task says: `ignored, needs
  the cloud's Worker in its local stage: cloud.sh runs it`.

`resident:cloud` has no layer and is not one of the whole checks. This
stage did not run it. Commit `c7d47c0` records that it passed against
boomdrive-cloud's main at `d0b137d0`. Since then, `78bb269` changed a
module doc and `tasks.md`, and `8dd7e91` changed `backend_of`'s doc
comment, `src/tests/backend.rs`, the change's design, its `store-sync`
delta and `tasks.md`; no code that `tests/cloud.rs` runs changed.

## OpenSpec

- `openspec instructions apply --change weir-opens-a-tools-store-and-syncs-it-while-attached --json`:
  `state` is `all_done`, `progress` `{ total: 17, complete: 17,
  remaining: 0 }`. Each task, 1.1 to 6.3, is done.
- `openspec validate weir-opens-a-tools-store-and-syncs-it-while-attached --strict`:
  `Change 'weir-opens-a-tools-store-and-syncs-it-while-attached' is valid`,
  exit 0.

## The specs against the work

Each scenario of the three delta specs has a test of its name that
asserts what the scenario says, and each passed above.

### tool-stores

| Requirement | Scenarios, and the tests that hold them |
|---|---|
| A store of a drive is named by its store and its drive | `a_store_of_the_drive_local`, `a_store_of_a_drive_of_the_cloud`, `a_name_the_cloud_does_not_take`, `a_drive_that_is_not_an_id` (`src/tests/ids.rs`): each refusal names its text and leaves the state folder empty. |
| A store lies in its own folder of its tool's state | `the_folder_of_a_store` (`src/tests/folder.rs`): `<state>/stores/notes_local/`, with `leader.lock` and `eventlog.db`. |
| One leader holds a store | `a_second_opening_of_a_store` (`src/tests/folder.rs`), `a_store_opened_again_after_its_end` (`src/tests/commit.rs`). `take_lock` uses `File::try_lock`, and refuses `WouldBlock` as `OpenError::Held`, naming the folder. |
| A store keeps its client id in its folder | `a_client_id_made_at_the_first_opening`, `a_client_id_kept`, `a_first_client_id_given` (`src/tests/folder.rs`). |
| A commit returns once the leader holds its events on disk | `events_held_across_an_end`, `a_commit_to_a_stopped_leader` (`src/tests/commit.rs`). `OpenStore::commit` waits on the leader's local head or its shutdown cause, within `HELD_WITHIN`, 30 seconds. |
| A store shuts once and then lets its lock go | `a_stop_token_cancelled`, `a_store_shut_then_its_stop_token_cancelled` (`src/tests/commit.rs`). |
| A store that a tool wrote before keeps its events | `a_store_that_a_tool_opened_on_its_own` (`src/tests/commit.rs`). |

### store-sync

| Requirement | Scenarios, and the tests that hold them |
|---|---|
| A store's backend follows host.toml | `a_drive_that_host_toml_names`, `the_drive_local_on_an_attached_host`, `a_drive_that_host_toml_does_not_name`, `a_host_that_is_not_attached` (`src/tests/backend.rs`), each asserting no ask for a token where there is no backend. |
| A host.toml that does not read refuses the opening | `a_host_toml_of_a_later_format` opens `notes_<drive>` of a drive of the cloud beside a `host.toml` of `weir-attachment/2`, and asserts `AttachmentError::Refused` naming the file and the key `format`, an empty state folder and no ask. `the_drive_local_beside_a_host_toml_that_does_not_read` opens `notes_local` beside the same file, naming a drive of the cloud and then `local`, and asserts `Backend::None` and no ask (`src/tests/backend.rs`). `backend_of` (`src/sync.rs:136`) answers `Backend::None` for the drive `local` before it reads `host.toml`, as the requirement and design 5 say. |
| A store with no backend opens no connection | `a_store_of_local_open_and_committed` (`src/tests/backend.rs`). |
| A store syncs at the Worker's sync route | `the_address_of_a_stores_sync`, `a_cloud_served_on_this_machine`, `a_sync_over_tls` (`src/tests/sync.rs`). |
| Each upgrade carries the store's sync token | `the_first_connection`, `a_reconnection_after_the_cloud_ends_the_socket` (`src/tests/sync.rs`). `OpenStore`'s `Debug` holds no token. |
| A store whose token cannot be had stays on the host | `a_worker_that_refuses_the_ask` (`src/tests/sync.rs`). |
| An opening waits on no network | `an_object_that_cannot_be_reached` (`src/tests/sync.rs`). |
| A note reaches a second host through the store's object | `a_note_reaches_a_second_host` (`tests/cloud.rs`), run by `resident:cloud`, which passed at `c7d47c0`. |

### host-sync-tokens

| Requirement | Where it holds |
|---|---|
| weir renews a held token before it ends, and keeps none | `a_held_token_not_due`, `a_held_token_due`, `a_held_token_of_another_store` (`crates/weir-attach/src/tests/tokens.rs`), unchanged, passed in `attach:test`. `crates/weir-attach/src/tokens.rs`'s module doc says that `weir-attach` keeps no token past a call, and that an open store's sync holds its token in memory. The sync's header provider holds the last `SyncToken` in an `Arc<Mutex<Option<SyncToken>>>` (`src/sync.rs:219`) and gives it at each ask. |

## The archive

`openspec archive weir-opens-a-tools-store-and-syncs-it-while-attached --yes`
exited 0: `Task status: ✓ Complete`; `host-sync-tokens: update`
(`~ 1 modified`), `store-sync: create` (`+ 8 added`) and `tool-stores:
create` (`+ 7 added`); `Totals: + 15, ~ 1, - 0, → 0`; `Specs updated
successfully.` It archived the change as
`2026-12-01-weir-opens-a-tools-store-and-syncs-it-while-attached`, with
one non-blocking warning: `Consider splitting changes with more than 10
deltas`. `openspec validate --specs --strict` then gave `Totals: 42
passed, 0 failed`.
