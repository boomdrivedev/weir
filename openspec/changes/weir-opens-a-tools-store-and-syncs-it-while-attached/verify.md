# Verify

The change `weir-opens-a-tools-store-and-syncs-it-while-attached`, on
`change/weir-opens-a-tools-store-and-syncs-it-while-attached` at
`c7d47c0`, cut from `main` at `def4ff5`.

**Outcome: not archived.** The whole checks fail. `resident:test`
fails its names test, because `crates/weir-resident/src/sync.rs`
names a tool of the family. The change goes back to its code stage.

## The whole checks

`devenv shell -- check-fast` (`moon run :#check-fast`) ran once, and
exited 1.

```
resident:test | test tests::names::the_code_names_no_tool_of_the_family ... FAILED
resident:test | thread 'tests::names::the_code_names_no_tool_of_the_family' panicked at crates/weir-resident/src/tests/names.rs:68:5:
resident:test | assertion `left == right` failed
resident:test |   left: [".../crates/weir-resident/src/sync.rs: boomdrive"]
resident:test |  right: []
resident:test | test result: FAILED. 32 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
  × Task resident:test failed to run.
  ╰─▶ Process cargo failed: exit code 101
```

The cause is the module doc of `crates/weir-resident/src/sync.rs`,
line 7, which cites the claim
`(a-store-syncs-only-through-boomdrive-cloud)`. The claim's name holds
`boomdrive` as a whole word, and the crate's names test
(`weirs-code-names-no-tool-of-the-family-and-no-source`) refuses it.
The commit that wrote it is `a370c67` (task 4.1). Task 4.1's own check
runs `tests::backend` alone, so it passed there. Task 1.3's check,
`tests::names`, ran before `a370c67`, and no task's check ran the
crate's whole tests after it.

moon stopped at the first failure, so not every task of `check-fast`
reached an outcome:

- **Passed:** `adapters:format`, `adapters:test`, `adapters:typecheck`,
  `attach:format`, `attach:lint` (cached), `attach:test`,
  `branch:format`, `branch:typecheck`, `cadence:format`,
  `cadence:test`, `cadence:typecheck`, `delivery:format`,
  `delivery:test`, `delivery:typecheck`, `engine:format`,
  `engine:test`, `engine:typecheck`, `pack:typecheck`,
  `resident:typecheck`, `schema-effect:format`, `schema-effect:lint`,
  and `root:install`, which checks nothing.
- **Failed:** `resident:test`, as above.
- **Started, stopped by the failure:** `adapters:lint`, `branch:lint`,
  `branch:test`, `cadence:lint`, `delivery:lint`, `engine:lint`,
  `signals:lint`.
- **Not started:** every other task tagged `check-fast`, among them
  `root:format`, `lint-shell`, `lint-nix`, `lint-yaml`, `lint-toml`,
  `lint-json`, `hooks`, `toolchain`, `specs`, `changes` and
  `changes-cases`, `resident:format` and `resident:lint`, and each task
  of `schema`.

`resident:cloud` has no layer and is not one of the whole checks. This
stage did not run it.

## OpenSpec

- `openspec instructions apply --change weir-opens-a-tools-store-and-syncs-it-while-attached --json`:
  `state` is `all_done`. Each of the 15 tasks, 1.1 to 6.3, is done.
- `openspec validate weir-opens-a-tools-store-and-syncs-it-while-attached --strict`:
  `Change 'weir-opens-a-tools-store-and-syncs-it-while-attached' is valid`,
  exit 0.
- `openspec archive`: not run, as the whole checks fail.

## The specs against the work

Each scenario of the change's three delta specs has a test of its name
that asserts what the scenario says. The tests passed in the run
above, all but the names test, which is not a scenario's.

### tool-stores

| Requirement | Scenarios, and the tests that hold them |
|---|---|
| A store of a drive is named by its store and its drive | `a_store_of_the_drive_local`, `a_store_of_a_drive_of_the_cloud`, `a_name_the_cloud_does_not_take`, `a_drive_that_is_not_an_id` (`src/tests/ids.rs`): each refusal names its text, and makes no folder. |
| A store lies in its own folder of its tool's state | `the_folder_of_a_store` (`src/tests/folder.rs`): `<state>/stores/notes_local/` with its `eventlog.db`. |
| One leader holds a store | `a_second_opening_of_a_store` (`src/tests/folder.rs`), `a_store_opened_again_after_its_end` (`src/tests/commit.rs`). `take_lock` uses `File::try_lock` and refuses `WouldBlock` as `OpenError::Held`, naming the folder. |
| A store keeps its client id in its folder | `a_client_id_made_at_the_first_opening`, `a_client_id_kept`, `a_first_client_id_given` (`src/tests/folder.rs`): 16 random bytes as 32 lowercase hex digits, written beside the file and renamed onto it. |
| A commit returns once the leader holds its events on disk | `events_held_across_an_end`, `a_commit_to_a_stopped_leader` (`src/tests/commit.rs`). `OpenStore::commit` waits on the leader's local head or its shutdown cause, within `HELD_WITHIN`, 30 seconds. |
| A store shuts once and then lets its lock go | `a_stop_token_cancelled`, `a_store_shut_then_its_stop_token_cancelled` (`src/tests/commit.rs`). One task on the tool's `TaskTracker` waits on `stop` or `shut`, drains the session, stops the leader, and only then drops the lock. |
| A store that a tool wrote before keeps its events | `a_store_that_a_tool_opened_on_its_own` (`src/tests/commit.rs`): written under the session `example-host` and the client `atlas`, with no `client-id`. |

### store-sync

| Requirement | Scenarios, and the tests that hold them |
|---|---|
| A store's backend follows host.toml | `a_drive_that_host_toml_names`, `the_drive_local_on_an_attached_host`, `a_drive_that_host_toml_does_not_name`, `a_host_that_is_not_attached` (`src/tests/backend.rs`), each asserting no ask for a token where there is no backend. |
| A host.toml that does not read refuses the opening | `a_host_toml_of_a_later_format` (`src/tests/backend.rs`): the refusal names the file and `format`, the state folder stays empty, and no token is asked for. `backend_of` reads `host.toml` before the folder is made. |
| A store with no backend opens no connection | `a_store_of_local_open_and_committed` (`src/tests/backend.rs`): the leader has no sync backend, and no token is asked for. |
| A store syncs at the Worker's sync route | `the_address_of_a_stores_sync`, `a_cloud_served_on_this_machine`, `a_sync_over_tls` (`src/tests/sync.rs`): the upgrade's path is `/sync`, and its query `storeId=notes_<drive>&transport=ws`. |
| Each upgrade carries the store's sync token | `the_first_connection`, `a_reconnection_after_the_cloud_ends_the_socket` (`src/tests/sync.rs`): the first ask holds no token, the second holds `token-1`, and the upgrades carry `Bearer token-1`, then `Bearer token-2`. `OpenStore`'s `Debug` holds no token. |
| A store whose token cannot be had stays on the host | `a_worker_that_refuses_the_ask` (`src/tests/sync.rs`): no connection reaches the server, a commit returns, and the store stays open. |
| An opening waits on no network | `an_object_that_cannot_be_reached` (`src/tests/sync.rs`). |
| A note reaches a second host through the store's object | `a_note_reaches_a_second_host` (`tests/cloud.rs`), ignored unless named, run by `resident:cloud`. It asserts the note within 30 seconds, and no token's secret in any file of either store's folder. Commit `c7d47c0` records that `resident:cloud` passed against boomdrive-cloud's main at `d0b137d0`. This stage did not run it again. |

### host-sync-tokens

| Requirement | Where it holds |
|---|---|
| weir renews a held token before it ends, and keeps none | `crates/weir-attach/src/tokens.rs`'s module doc says that `weir-attach` keeps no token past a call, and that an open store's sync holds its token in memory. `sync::headers` holds the last `SyncToken` in a `Mutex` and gives it at each ask. The three scenarios are `weir-attach`'s, unchanged, and `attach:test` passed. |

## What the code stage must do again

- Make `devenv shell -- check-fast` pass whole: the names test of
  `weir-resident` refuses `boomdrive` in `crates/weir-resident/src/sync.rs:7`,
  the citation of the claim `a-store-syncs-only-through-boomdrive-cloud`
  in the module doc. The names test reads a claim's name as it reads
  any other text.
- The tasks that moon did not start or finish then run for the first
  time on this branch. Their outcomes are not known.
