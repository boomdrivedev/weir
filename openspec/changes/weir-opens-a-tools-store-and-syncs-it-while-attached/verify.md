# Verify

The change `weir-opens-a-tools-store-and-syncs-it-while-attached`, on
`change/weir-opens-a-tools-store-and-syncs-it-while-attached` at
`78bb269`, cut from `main` at `def4ff5`.

**Outcome: not archived.** The whole checks pass, every task is done,
and the change validates strictly. One requirement of the `store-sync`
delta is not met by the work: "A host.toml that does not read refuses
the opening" holds for a drive of the cloud, but not for the drive
`local`, which opens with no backend and never reads `host.toml`. The
change goes back to its code stage.

## The whole checks

`devenv shell -- check-fast` (`moon run :#check-fast`) ran once, and
exited 0: `Tasks: 77 completed (16 cached)`, in 1 minute 18 seconds.

- **root:** `format`, `lint-shell` (cached), `lint-nix`, `lint-yaml`,
  `lint-toml`, `lint-json` (cached), `hooks`, `toolchain`, `specs`
  (`Totals: 40 passed, 0 failed`), `changes` and `changes-cases`
  (`changes-cases: every case holds`) passed.
- **Each crate's `format`, `lint`, `typecheck` and `test`:** `adapters`,
  `attach`, `bounded`, `branch`, `cadence`, `capture`, `delivery`,
  `engine`, `kinds`, `pack`, `policy`, `resident`, `schema`, `signals`
  and `weir` passed, and `schema-effect`'s `format`, `lint`,
  `typecheck`, `bundle` and `test`.
- **resident:test:** `33 passed; 0 failed`, among them
  `tests::names::the_code_names_no_tool_of_the_family`, and
  `tests/cloud.rs`'s one test ignored, as its task says: `ignored,
  needs the cloud's Worker in its local stage: cloud.sh runs it`.

`resident:cloud` has no layer and is not one of the whole checks. This
stage did not run it. Commit `c7d47c0` records that it passed against
boomdrive-cloud's main at `d0b137d0`, and the one commit since,
`78bb269`, changes a module doc and `tasks.md` alone.

## OpenSpec

- `openspec instructions apply --change weir-opens-a-tools-store-and-syncs-it-while-attached --json`:
  `state` is `all_done`. Each of the 16 tasks, 1.1 to 6.3 with 4.2, is
  done.
- `openspec validate weir-opens-a-tools-store-and-syncs-it-while-attached --strict`:
  `Change 'weir-opens-a-tools-store-and-syncs-it-while-attached' is valid`,
  exit 0.
- `openspec archive`: not run, as the work does not meet one
  requirement.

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
| A host.toml that does not read refuses the opening | **Not met for the drive `local`.** Its scenario, `a_host_toml_of_a_later_format`, opens `notes_<drive>` of a cloud drive, and passes. See below. |
| A store with no backend opens no connection | `a_store_of_local_open_and_committed` (`src/tests/backend.rs`). |
| A store syncs at the Worker's sync route | `the_address_of_a_stores_sync`, `a_cloud_served_on_this_machine`, `a_sync_over_tls` (`src/tests/sync.rs`). |
| Each upgrade carries the store's sync token | `the_first_connection`, `a_reconnection_after_the_cloud_ends_the_socket` (`src/tests/sync.rs`). `OpenStore`'s `Debug` holds no token. |
| A store whose token cannot be had stays on the host | `a_worker_that_refuses_the_ask` (`src/tests/sync.rs`). |
| An opening waits on no network | `an_object_that_cannot_be_reached` (`src/tests/sync.rs`). |
| A note reaches a second host through the store's object | `a_note_reaches_a_second_host` (`tests/cloud.rs`), run by `resident:cloud`, which passed at `c7d47c0`. |

### host-sync-tokens

| Requirement | Where it holds |
|---|---|
| weir renews a held token before it ends, and keeps none | `crates/weir-attach/src/tokens.rs`'s module doc says that `weir-attach` keeps no token past a call, and that an open store's sync holds its token in memory. `sync::headers` holds the last `SyncToken` in a `Mutex` and gives it at each ask. The three scenarios are `weir-attach`'s, unchanged, and `attach:test` passed. |

### The requirement not met

The `store-sync` requirement "A host.toml that does not read refuses
the opening" says: "Where a `host.toml` is at the path the tool gives
and weir cannot read it as an attachment, weir SHALL refuse to open the
store, naming the file and each refusal, and SHALL make no folder and
take no lock." It names no drive that it leaves out.

`crates/weir-resident/src/sync.rs:138`, in `backend_of`, answers
`Backend::None` for the drive `local` before it reads `host.toml`:

```rust
let Some(attached) = attached.filter(|_| !drive.is_local()) else {
    return Ok(Backend::None);
};
```

So a tool that opens `notes_local` with the path of a `host.toml` that
does not read, of the format `weir-attachment/2` for one, gets the
store open, its folder made and its lock taken, where the requirement
says the opening is refused. No test opens the drive `local` with a
`host.toml` that does not read.

The code follows design 5, whose table says "The drive is `local`:
none, and `host.toml` is not read". The delta spec does not say the
same. Archived as it stands, `openspec/specs/store-sync/spec.md` would
hold a requirement that the code does not keep.

## What the code stage must do again

Make the requirement "A host.toml that does not read refuses the
opening" and the work agree for the drive `local`, one way or the
other:

- Where design 5 holds, as the code does, the requirement says that it
  holds for a store of a drive other than `local`, whose opening never
  reads `host.toml`, in the change's `store-sync` delta.
- Where the requirement holds as written, `backend_of` reads
  `host.toml` for the drive `local` too, refuses one that does not
  read, and still gives `local` no backend, with a test that opens
  `notes_local` with a `host.toml` of a later format; design 5's table
  then says so.
