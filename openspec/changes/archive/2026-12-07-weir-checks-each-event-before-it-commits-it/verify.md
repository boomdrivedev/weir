# Verify

The change `weir-checks-each-event-before-it-commits-it`, on
`change/weir-checks-each-event-before-it-commits-it` at `67aece6`, cut
from `bolt/weir-checks-the-events-it-commits`.

## The whole checks

Each ran once, through the shell, as CLAUDE.md names them.

| command | outcome |
|---|---|
| `devenv shell -- moon run :#check-static` | passed: 58 tasks completed (51 cached), exit 0 |
| `devenv shell -- check-fast` | passed: 81 tasks completed (51 cached), exit 0 |

In check-fast, `resident:test` passed 91, 35 and 0 tests, ignoring
`a_note_reaches_a_second_host` (it needs the cloud's local stage, which
`cloud.sh` runs) and the two helpers that their own tests run. Every
other crate's tests passed. `root:specs` passed 47 of 47.
`root:changes` found one open change, valid under
`openspec validate --strict` and archiving to specs that pass it.
`root:changes-cases` passed every case. The only warnings were pnpm's
unset `NODE_AUTH_TOKEN` in `.npmrc`, which fails no task.

## OpenSpec

- `openspec instructions apply --change weir-checks-each-event-before-it-commits-it --json`:
  state `all_done`, 7 of 7 tasks done.
- `openspec validate weir-checks-each-event-before-it-commits-it --strict`:
  the change is valid.

## The tasks against the work

- 1.1: `Cargo.toml` takes `weir-instance` and `serde_json` as
  dependencies, each commented. `moon.yml`'s comment names the check
  through weir-instance. `src/check.rs` holds `Spoken`, `Unfit` and
  `check` as design decisions 2 and 4 give them: the size of the
  `PullResponse` that carries the event alone, at its longest, plus the
  `_id` of the longer encoding; then the version; then the maker.
  `src/lib.rs` declares `pub mod check` and names
  `a-refused-push-waits-on-its-copy-and-is-shown`. `src/tests/mod.rs`
  gives `spoken()` and `test_store_spoken()`, and `src/tests/check.rs`
  is under the feature `kit` with the table `the_events_refused`.
  `Unfit` also derives `Eq` beside `Debug`, `Clone` and `PartialEq`.
- 1.2: `an_event_at_the_cap` and `one_event_checked_twice`.
- 2.1: `Backend::Cloud { origin, host }`, documented with
  `an-agent-acts-as-a-principal-of-its-own`. `backend_of` fills it from
  `host_id`. The tests that write `Backend::Cloud` in
  `src/tests/sync.rs`, `src/tests/backend.rs` and `tests/cloud.rs` give
  the host.
- 3.1: `Opening` holds `spoken`, and `Opening::new` takes it after the
  schema. `OpenStore` keeps `spoken` and `principal`. `commit` checks
  each event after the shut store's refusal and before LiveStore's
  `commit`, and refuses with `CommitError::Unfit` at the first failure.
  `Kit::store` takes `Spoken` after the schema. Every opening in the
  tests gives its `Spoken`, and `tests/cloud.rs` gives the test store's
  generated `VERSIONS` and `check`.
- 3.2: the four tests in `src/tests/commit.rs`'s module `the_test_store`,
  under `kit`.
- 3.3: the three tests in `src/tests/backend.rs`, and
  `the_value_kept_out` in `src/tests/check.rs`.
- 3.4: the README's row of `weir-resident` and the crate's
  `description` say that the crate checks each event of a commit. Added
  lines name no tool of the family.

## The specs against the work

Every scenario has a test of its name, or a case of that name in a table,
and the test passed in check-fast.

### commit-checks (added)

| requirement | scenario | held by |
|---|---|---|
| A commit is checked whole | A commit refused whole | `tests::commit::the_test_store::a_commit_refused_whole` |
| | A commit that passes | `tests::commit::the_test_store::a_commit_that_passes` |
| An event is checked in the object's order | An event too large of a version not spoken | `tests::check::the_events_refused`, its case of that name |
| An event fits in one message | An event past the cap | `the_events_refused`, its case (900,417 bytes, cap 900,000) |
| | An event at the cap | `tests::check::an_event_at_the_cap` |
| A version the cloud speaks | A version the cloud does not speak | `the_events_refused`, its case |
| | A name of no version | `the_events_refused`, its case |
| | Arguments the version refuses | `the_events_refused`, its case (`/id`, `pattern`) |
| | An event the version does not hold | `the_events_refused`, its case (`Refused::Unknown`) |
| An event that names its maker | An event made by its host | `tests::backend::an_event_made_by_its_host` |
| | An event made by another | `tests::backend::an_event_made_by_another`, and its case in `the_events_refused` |
| | An event with no maker | `the_events_refused`, its case |
| | A store with no backend checks no maker | `tests::backend::a_store_with_no_backend_checks_no_maker` |
| A refused commit names its event | The place and the name of the event | `tests::commit::the_test_store::the_place_and_the_name_of_the_event` |
| | The value kept out | `tests::check::the_value_kept_out` |
| The check is a function of its inputs | One event checked twice | `tests::check::one_event_checked_twice`. `check` reads only its arguments and constants, and does no I/O |

### tool-stores

| requirement | scenario | held by |
|---|---|---|
| A tool opens its store with the store as the cloud speaks it (added) | The test store as the cloud speaks it | `tests::commit::the_test_store::the_test_store_as_the_cloud_speaks_it` |
| A commit returns once the leader holds its events (modified) | Events held across an end | `tests::commit::events_held_across_an_end` |
| | A commit to a stopped leader | `tests::commit::a_commit_to_a_stopped_leader` |

### store-sync (modified)

| scenario | held by |
|---|---|
| A drive that host.toml names | `tests::backend::a_drive_that_host_toml_names`, comparing `host` |
| The drive local, a drive host.toml does not name, a host that is not attached | `tests::backend`'s tests, which are unchanged and pass |

### resident-test-kit (modified)

| scenario | held by |
|---|---|
| A test store and a wait on it | `tests::wait::until::returns_once_a_commit_makes_the_fact_hold` and `tests::kit::store::opens_a_store_that_never_syncs`, each opening through `Kit::store` with `test_store_spoken()` |

## Outcome

The whole checks pass, every task is done, the change is valid under
`--strict`, and the work meets every requirement and scenario of its
specs. The change is ready to archive.
