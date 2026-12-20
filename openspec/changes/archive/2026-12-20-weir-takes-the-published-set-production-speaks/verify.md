# Verify

The change `weir-takes-the-published-set-production-speaks`, on
`change/weir-takes-the-published-set-production-speaks` at `3476abd6`,
against `bolt/a-host-takes-only-a-ledger-head-that-extends-its-last` at
`ebe20357`. The work holds, and the change archives.

## The gate

`sluice exec bolt/a-host-takes-only-a-ledger-head-that-extends-its-last`,
run once, with no command after it, ran the checks that the head's
changes affect since `ebe20357`: each crate's `format`, `lint`,
`typecheck` and `test`, `drive-id:build-wasm`, the `schema-effect`
project's checks, and the root's `format`, `lint-shell`, `lint-nix`,
`lint-yaml`, `lint-toml`, `lint-json`, `lint-licenses`,
`lint-licenses-cases`, `hooks`, `toolchain`, `specs`, `changes`,
`changes-cases`, `release` and `release-cases`.

    Tasks: 100 completed
    passed: 99 tasks
    recorded 99 results under their keys for 3476abd

It exited 0. `attach:test` passed 274 tests and `ledger:test` 31, with
none failed.

## OpenSpec

- `openspec validate weir-takes-the-published-set-production-speaks --strict`:
  `Change 'weir-takes-the-published-set-production-speaks' is valid`.
- `openspec instructions apply --change weir-takes-the-published-set-production-speaks --json`:
  `state` `all_done`, 6 of 6 tasks complete, none remaining.

## The tasks

| Task | Held by | Outcome |
|---|---|---|
| 1.1 The pin at `ac3cdcf1` | `devenv.yaml` and `devenv.lock` name `ac3cdcf11df06eff7eb14e14e7c8a3bf4425d736`; `src/bodies/` holds `v4.rs`; `tests::schema::the_committed_rust`, `root:lint-yaml` | pass |
| 1.2 Host calls version 4 | `VERSION` 4, `written::v4`, every module on `v4::`, no `v3` or `/host/v3/` left in the crate outside the generated `src/bodies/`, `Cargo.toml` says six calls of version 4; `the_schema_read`, `the_version_written_is_stable`, each call's path test; `attach:lint`, `attach:format`, `root:lint-toml` | pass |
| 1.3 The refusals of `drive` and `issuer` | `tests::schema::the_refusals_of_a_drive_and_of_an_issuer`, `tests::refusals::a_drive_refused` | pass |
| 2.1 Ledger version 3's four new events | the generated `src/events/` with `V3HostKeyRegistered`; `teams.rs`'s fold and `EVENTS`; `tests::events::the_team_events`, `tests::teams::the_readers_classes_of_events`, `tests::events::the_committed_rust` | pass |
| 2.2 The opening speaks 1, 2 and 3 | `SPOKEN` `[1, 2, 3]`, the four events in `schema()`, no doc that says version 3 is beta; `tests::opening::the_copy_of_an_account`, `tests::opening::the_versions_the_cloud_speaks`, `tests::read` | pass |
| 2.3 The makers the cloud names | `MAKERS`, eighteen events by generated type with the doc naming both claims; `weir-attach` and `weir-bounded` among the dev-dependencies, each with its reason, and in `Cargo.lock`; `tests::opening::the_makers_the_cloud_names`, `tests::opening::a_host_writes_no_team_event`, `tests::names`; `ledger:lint`, `ledger:format`, `root:lint-toml` | pass |

## The specs

Each requirement and scenario of the four delta specs is met by the
work and held by a test that the gate ran.

- `host-calls`: each call posts to `/host/v4/<call>` (the attach, the
  sync token, the forge token, the uploads and the downloads tests),
  and "A drive refused" is `a_drive_refused`: a 404 `drive` refusal
  fails as `Failure::Refused` naming the sync token call, 404, `drive`
  and the words, after one request, and is not tried again.
- `host-calls-schema`: `the_schema_read` holds versions 1 to 4, version
  4's twenty-one bodies and fifteen shared definitions;
  `the_refusals_of_a_drive_and_of_an_issuer` holds both to `Refusal`;
  `the_version_written_is_stable` holds `VERSION` 4, stable, and no
  newer version in the copy.
- `follow-releases`: the read posts to `/host/v4/follow-releases`, and
  its request and answer are checked against version 4's bodies.
- `ledger-teams`: `the_team_events` holds version 3's nine events;
  `the_versions_the_cloud_speaks` holds `SPOKEN` to `[1, 2, 3]` and the
  stable marks; `the_makers_the_cloud_names` holds the list whole and
  each field to one its event's schema requires;
  `a_host_writes_no_team_event` opens the copy with a `host.toml` that
  attaches `hst-21fe31dfa154a261626bf854046fd227` to `acct-1` at
  `https://cloud.example` and a source of tokens that refuses each ask,
  asserts the backend is the cloud as that host, and holds a member's
  `v3.TeamMade` to `Unfit::Maker` of `by`, its words naming `by` and
  not the host, with no event in the log; `the_readers_classes_of_events`
  holds the team events to the five team events and the four others to
  `Class::Nothing`.

## Choices of the apply stage

- `crates/weir-ledger/moon.yml`'s comment on the `test` task says that
  one test opens the copy with a `host.toml` and a refusing source of
  tokens. Its inputs already held `weir-attach` and `weir-bounded`, the
  crates weir-resident builds on, so no input changed.
- The test's source of tokens refuses each ask with a 401 `key`
  refusal, as the cloud refuses a revoked host's key, so the copy's
  sync reaches no network.
