# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. Each test holds the scenario whose name it
takes in snake case. A project's `test-files` task passes what follows
`--` to `cargo test -p <crate>`, so `-- <path>` runs the tests whose path
holds it, and each task leaves its crate and all its tests building.
Each doc comment says its point or names the claims it rests on, by the
names that design.md gives
(`a-code-comment-says-its-point-or-names-a-claim`). No code, doc or test
names a tool of the family: a test's Account is `acct-1`, its cloud
`https://cloud.example`
(`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`). The generated folders
`crates/weir-attach/src/bodies/` and `crates/weir-ledger/src/events/` are
written only by `weir schema gen`, never by hand.

## 1. The pin and weir-attach's version 4

- [x] 1.1 `devenv.yaml` pins `boomdrivedev/schemas` at
  `ac3cdcf11df06eff7eb14e14e7c8a3bf4425d736`, and `devenv.lock` holds it
  as `devenv update schemas` writes it (design 1).
  `crates/weir-attach/src/bodies/` holds what
  `devenv shell -- sh -c 'cargo run -q -p weir -- schema gen "$WEIR_PUBLISHED_SCHEMAS/calls/host" --calls --rust crates/weir-attach/src/bodies'`
  writes from the new pin, `v4.rs` among it. True when
  `devenv shell -- moon run attach:test-files -- tests::schema::the_committed_rust`
  and `devenv shell -- moon run root:lint-yaml` pass.
- [x] 1.2 weir-attach speaks host calls version 4 (design 2):
  `bodies.rs` takes `written::v4` in place of `written::v3`, `VERSION` is
  4, and each module that names `v3::` names `v4::`; every doc of the
  crate that names version 3 or `/host/v3/`, `bodies.rs`, `calls.rs`,
  `error.rs`, `files.rs` and `lib.rs` among them, names version 4 and
  `/host/v4/`, and `Cargo.toml`'s `description` says six calls of
  version 4. Each test that holds a call's path holds `/host/v4/<call>`:
  the scenarios "The attach's body and signature", "A forge token's
  ask", "An ask for two files", "An ask for two downloads" and "A
  follow's read". `tests/schema.rs`'s `the_schema_read` holds versions 1
  to 4 and version 4's twenty-one bodies and fifteen shared definitions,
  and `the_version_written_is_stable` holds `VERSION` 4, marked stable,
  and no version of the pinned copy newer than it; `tests/bodies.rs`
  names version 4. True when
  `devenv shell -- moon run attach:test-files` and
  `devenv shell -- moon run attach:lint attach:format root:lint-toml`
  pass.
- [x] 1.3 A refusal of `drive` or `issuer` is read as a refusal (design
  3). `tests/schema.rs` holds `the_refusals_of_a_drive_and_of_an_issuer`,
  which holds each to version 4's `Refusal`, and `tests/refusals.rs`
  holds `a_drive_refused`: the Worker answers a sync token's ask 404 with
  `{"refused": "drive", "words": "the host's account holds no drive by this id; ask for an identity of a drive of the host's account"}`,
  and the call fails as `Failure::Refused` naming 404, `drive` and the
  words, its error's text naming the sync token call, with one request
  reaching the Worker and a failure that its caller does not try again.
  True when
  `devenv shell -- moon run attach:test-files -- the_refusals_of_a_drive_and_of_an_issuer`
  and `devenv shell -- moon run attach:test-files -- tests::refusals::a_drive_refused`
  pass.

## 2. weir-ledger's version 3 and its makers

- [ ] 2.1 `crates/weir-ledger/src/events/` holds what
  `devenv shell -- sh -c 'cargo run -q -p weir -- schema gen "$WEIR_PUBLISHED_SCHEMAS/stores/ledger" --rust crates/weir-ledger/src/events'`
  writes from the new pin, with version 3's `DriveAccessGranted`,
  `DriveAccessRemoved`, `HostKeyRegistered`, as the variant
  `V3HostKeyRegistered`, and `LocalDomainJoined` (design 4). `teams.rs`
  passes over the four in the fold's match, and its `EVENTS` classes
  each as an event that carries nothing for the teams, in the generated
  list's order, each named by its generated type (design 6).
  `tests/events.rs`'s `the_team_events` holds "The team events", version
  3's nine events and no other, and `tests/teams.rs`'s
  `the_readers_classes_of_events` holds "The reader's classes of
  events": the team events are version 3's five team events, and its
  four others carry nothing for the teams. True when
  `devenv shell -- moon run ledger:test-files -- tests::events` and
  `devenv shell -- moon run ledger:test-files -- tests::teams::the_readers_classes_of_events`
  pass.
- [ ] 2.2 The opening speaks ledger versions 1, 2 and 3 (design 4):
  `SPOKEN` is `[1, 2, 3]`, and `schema()` takes the four new events,
  each with a materializer that writes nothing. The docs of `SPOKEN`,
  `spoken()` and the crate no longer say that version 3 is beta or that
  no host commits a team event for want of its version.
  `tests/opening.rs`'s `the_copy_of_an_account` holds the opening's
  events to the generated list, and `the_versions_the_cloud_speaks`
  holds `SPOKEN` to `[1, 2, 3]` and to the pinned copy's stable marks,
  and no longer holds the makers. True when
  `devenv shell -- moon run ledger:test-files -- tests::opening::the_copy_of_an_account`,
  `devenv shell -- moon run ledger:test-files -- tests::opening::the_versions_the_cloud_speaks`
  and `devenv shell -- moon run ledger:test-files -- tests::read`, whose
  copies open with `schema()`, pass.
- [ ] 2.3 The spoken ledger names each maker as the cloud does (design
  5): `spoken().makers` lists the eighteen events and fields of design
  5's table, each event by its generated type, `<v1::HeadWritten as Event>::NAME`,
  with a doc naming `an-event-that-names-its-maker-is-pushed-by-its-maker`
  and `weir-residents-commit-checks-each-event-as-the-cloud-speaks-its-store`.
  `tests/opening.rs` holds `the_makers_the_cloud_names`, which holds the
  list whole and, through `weir-schema`'s read of the pinned copy, each
  field to one that its event's schema requires; and
  `a_host_writes_no_team_event`, which opens the copy through weir's
  opening with a `host.toml` in a scratch folder, written through
  `weir-attach`, attaching the host `hst-` and 32 hex digits to `acct-1`
  at `https://cloud.example`, and a source of sync tokens that refuses
  each ask, so the copy's backend is the cloud as that host and no
  network is reached; it commits a `v3.TeamMade` that the tests' member
  signed, and holds the refusal to `Unfit::Maker` of `by` and the
  copy's log to no event. `Cargo.toml` takes `weir-attach` and
  `weir-bounded` by path among its dev-dependencies, each with its
  reason, and `Cargo.lock` takes them as `cargo` writes it. True when
  `devenv shell -- moon run ledger:test-files -- tests::opening::the_makers_the_cloud_names`,
  `devenv shell -- moon run ledger:test-files -- tests::opening::a_host_writes_no_team_event`,
  `devenv shell -- moon run ledger:test-files -- tests::names` and
  `devenv shell -- moon run ledger:lint ledger:format root:lint-toml`
  pass.
