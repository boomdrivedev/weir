# Verify

The change `weir-syncs-a-store-with-a-sync-token-it-is-given`, verified
on the branch `change/weir-syncs-a-store-with-a-sync-token-it-is-given`
at `02644fba`, on 2026-12-10. The work holds, and the change archives.

## The whole checks

`devenv shell -- check-fast`, run once. The tag `check-fast` holds each
task of `check-static`, the gate's tag, and the tests besides, so this
one run is the whole of the repository's checks.

- Outcome: exit 0. `Tasks: 81 completed (52 cached)`, in 2m 7s. A
  cached task replays a run that passed with the same inputs, as
  `.moon/workspace.yml` says.
- Each task of `resident`, the crate this change touches, ran fresh:
  `resident:format`, `resident:lint` (clippy), `resident:typecheck` and
  `resident:test` passed. `resident:test` ran 129, 0 and 35 tests in its
  three targets, with no failure. The crate's names test,
  `tests::names::the_code_names_no_tool_of_the_family`, passed.
- `root:specs` passed, 49 items, 0 failed. `root:changes` passed: one
  open change, valid under `openspec validate --strict`, archiving to
  specs that pass. `root:changes-cases`, `root:format`, `root:hooks`,
  `root:toolchain` and each linter of the root passed.
- Every other crate's tests passed, with no failure.

## OpenSpec

- `openspec instructions apply --change weir-syncs-a-store-with-a-sync-token-it-is-given --json`:
  `state` is `all_done`, and each of the 11 tasks is `done: true`.
- `openspec validate weir-syncs-a-store-with-a-sync-token-it-is-given --strict`:
  `Change 'weir-syncs-a-store-with-a-sync-token-it-is-given' is valid`,
  exit 0.

## Requirements and scenarios

Each scenario has the test of its name, and each test passed in the run
above.

### store-sync

| Requirement | Scenario | Test | Held by |
|---|---|---|---|
| A store's backend follows host.toml (modified) | the four scenarios, unchanged | the existing tests of `tests/backend.rs` | `backend_of`: with no `given`, the path of `host.toml` decides as before; neither gives `Backend::None` |
| The cloud's refusal of a store's token is kept for an hour (modified) | A tool's source whose ask the cloud refuses | `tests::sync::a_tools_source_whose_ask_the_cloud_refuses` | `headers` over `GivenTokens`: a `Failure::Refused` under 500 from either source is kept by `refused_by_the_cloud`, one rule |
| A store syncs as its tool gives | A drive given a sync | `tests::backend::a_drive_given_a_sync` | `backend_of` gives `Backend::Given { origin, principal }` and returns before `read_attachment`, so no `host.toml` and no key is read |
| | The drive local given a sync | `tests::backend::the_drive_local_given_a_sync` | `local` gives `Backend::None`, so `leader_sync` makes no backend and no source is asked |
| An opening gives host.toml or a sync, never both | An opening that gives both | `tests::backend::an_opening_that_gives_both` | `backend_of` refuses with `OpenError::AttachedAndGiven` before `open_with` makes a folder or takes a lock; the words name the path and the origin |
| weir asks the tool for a token only when the one it holds is due | A given token not due | `tests::sync::a_given_token_not_due` | `GivenTokens` gives back the held token while it is for the store and not `due` at `OffsetDateTime::now_utc()` |
| | A given token due | `tests::sync::a_given_token_due` | a held token due asks the tool's source, giving it the held token |
| A token of another store fails its connection | A given token of another store | `tests::sync::a_given_token_of_another_store` | `GivenTokens` fails the ask with `CallError::Given`, naming both stores and no part of the token; the provider holds no token and keeps no refusal |

### commit-checks

| Requirement | Scenario | Test | Held by |
|---|---|---|---|
| An event that names its maker names the store's principal (modified) | the four scenarios of a host, unchanged | the existing tests of `tests/backend.rs` | `open_with` takes the principal from `Backend::Cloud`'s host |
| | An event made by the principal given | `tests::backend::an_event_made_by_the_principal_given` | `open_with` takes the principal from `Backend::Given`'s principal |
| | An event made by another than the principal given | `tests::backend::an_event_made_by_another_than_the_principal_given` | the refusal names the field `text` and not the value |

## Notes

- The docs of the new items name the claim
  `a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity`, as
  task 1.1 asks. A claim's name is how a comment names a rule
  (`a-code-comment-says-its-point-or-names-a-claim`), and the crate's
  names test passes.
- The work departs from the accepted
  `a-store-syncs-with-its-object-while-host-toml-names-its-drive@2edddd294d83`
  ("has no backend otherwise"), as the design says, by the accepted
  cause `a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity@2972bac5a375`.
  The decision that changes it, `a-store-syncs-with-the-sync-its-tool-gives@735a11b42414`,
  is proposed in Boom and waits for the person to accept it.
