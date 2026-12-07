# Verify

The verify stage's report on `change/each-store-reports-its-sync-health`
at `19f8cf7`, against this change. The work holds: the whole checks
pass, every task is done, the change validates strictly, and each
requirement and scenario of `store-sync-health` is met by the code and
by a test named for the scenario.

## The whole checks

`devenv shell -- check-fast`, run once (`moon run :#check-fast`, which
holds every `check-static` task too): exit 0, `Tasks: 77 completed (3
cached)` in 3m 51s. Among them:

- `root:format`, `lint-shell`, `lint-nix`, `lint-yaml`, `lint-toml`,
  `lint-json`, `hooks`, `toolchain`: pass.
- `root:specs`: `Totals: 46 passed, 0 failed (46 items)`.
- `root:changes`: 1 open change, valid under `openspec validate --strict`
  and archiving to specs that validate. `root:changes-cases`: every case
  holds.
- `resident:format`, `resident:lint`, `resident:typecheck`: pass.
  `resident:test`: 92 passed, 0 failed; 35 passed, 0 failed, 2 ignored;
  0 passed, 1 ignored.
- Every other crate's format, lint, typecheck and test: pass, 0 failed.

## OpenSpec

- `openspec instructions apply --change each-store-reports-its-sync-health --json`:
  `state: all_done`, each of the 12 tasks `done: true`.
- `openspec validate each-store-reports-its-sync-health --strict`:
  `Change 'each-store-reports-its-sync-health' is valid`.

## Requirements and scenarios

Each test ran and passed in `resident:test` above.

| Requirement | Where the code meets it | Scenario: test |
|---|---|---|
| An open store answers its sync health | `OpenStore::health` (`src/store.rs`) reads the leader's `is_connected` and `sync_state` receivers and the memory (`src/health.rs`), with no call to the network | A store whose backend takes each event: `tests::health::a_store_whose_backend_takes_each_event` |
| A store's health says whether it is connected | `connected` is the leader's `is_connected`, which the watch passes through from the backend | A backend that falls and comes back: `tests::health::a_backend_that_falls_and_comes_back` |
| A store's health counts the events that wait to go | `waiting` is the length of `SyncState::pending` | Two notes the backend does not take: `tests::health::two_notes_the_backend_does_not_take` |
| A store's health keeps its sync's last error | `Watched` (`src/sync.rs`) keeps each failure of `connect`, of a pull's item, of `push` but `PushError::ServerAhead`, and of `ping`; the header provider keeps each failed token ask; `Memory::failed` replaces the one before, at the store's clock | A push that fails: `tests::health::a_push_that_fails`; A pull that fails: `tests::health::a_pull_that_fails`; A server that is ahead: `tests::health::a_server_that_is_ahead`; A failure that the sync gets past: `tests::health::a_failure_that_the_sync_gets_past` |
| A store's health names its token refusal | The header provider keeps the refusal in the memory where `CallError::is_tried_again` refuses the failure, and reads it before each ask; a memory lives one opening | A cloud that refuses the host's key: `tests::sync::a_cloud_that_refuses_the_hosts_key`; A token ask that reaches no cloud: `tests::sync::a_token_ask_that_reaches_no_cloud` |
| No part of a token is in a store's health | The provider's words name the store and the failure, never the token; LiveStore's errors name a header, never its value | A token given, and its upgrade refused: `tests::sync::a_token_given_and_its_upgrade_refused` |
| A store with no backend answers that it has none | `health` answers `SyncHealth::NoBackend` where the store has no health sources | A store of the drive local: `tests::health::a_store_of_the_drive_local` |
| A shut store answers that it is not connected | `connected` is false once `shut` is cancelled; the halt, set before the leader stops, makes the memory keep nothing more; the `sync_state` receiver keeps the count at the shut | A store shut with an event that waits: `tests::health::a_store_shut_with_an_event_that_waits` |

The design's decision rests on
`a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend@198bced1ed5c`,
proposed in Boom from this change's design, and the code's docs name it.
