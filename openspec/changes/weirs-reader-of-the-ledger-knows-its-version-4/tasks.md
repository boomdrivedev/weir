# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. Each test holds the scenario whose name it takes
in snake case. `ledger:test-files` and `attach:test-files` pass what
follows `--` to `cargo test -p <crate>`, so `-- <path>` runs the tests
whose path holds it. Each task leaves its crate and all its tests
building. Each doc comment says its point or names the claims it rests on,
by the names that design.md gives. No code, doc or test names a tool of
the family: a test's Account is `acct-1`. The folders
`crates/weir-ledger/src/events/` and `crates/weir-attach/src/sync_bodies/`
are written only by `weir schema gen`, never by hand.

## 1. The pin

- [ ] 1.1 `devenv.yaml` pins the published schemas at
  `798835a0f216e0868badea45c47f75fe9b0fc399`, its comment saying that the
  set holds the ledger's version 4, which staging speaks and production
  does not yet, and `devenv.lock` holds it as `devenv update schemas`
  writes it (design 1). True when `devenv shell -- moon run root:lint-yaml`
  passes and
  `devenv shell -- sh -c 'test -f "$WEIR_PUBLISHED_SCHEMAS/stores/ledger/v4/PlainKeyPolicyChanged.schema.json"'`
  succeeds.
- [ ] 1.2 `crates/weir-attach/src/sync_bodies/` holds what
  `devenv shell -- sh -c 'cargo run -q -p weir -- schema gen "$WEIR_PUBLISHED_SCHEMAS/calls/sync" --calls --rust crates/weir-attach/src/sync_bodies'`
  writes. `tests/schema.rs`'s `the_sync_version_is_stable` lists version
  1's five bodies, `ConnectedHostsAnswer`, `HostFacts`, `LedgerSnapshot`,
  `Refusal` and `SnapshotAnswer`. The module docs of `host_facts.rs`, and
  of `lib.rs` where they say the same, no longer say that the pinned copy
  holds none of these forms: they say that the types are the crate's own
  and that a test holds them to the forms' examples. True when
  `devenv shell -- moon run attach:test-files -- tests::schema::the_committed_sync_rust`,
  `devenv shell -- moon run attach:test-files -- tests::schema::the_sync_version_is_stable`
  and `devenv shell -- moon run attach:lint` pass.

## 2. Version 4's events and a member's keys

- [ ] 2.1 `crates/weir-ledger/src/events/` holds what
  `devenv shell -- sh -c 'cargo run -q -p weir -- schema gen "$WEIR_PUBLISHED_SCHEMAS/stores/ledger" --rust crates/weir-ledger/src/events'`
  writes, `v4.rs` among it. `teams.rs`'s `EVENTS` and `change_of` hold the
  eight events in the generated list's order. For this task each carries
  nothing, and 2.3, 2.4 and 3.1 make four of them key events (design 7).
  `tests/events.rs`: `the_team_events` holds versions 1 to 4,
  `version_4s_events` holds "Version 4's events", and
  `each_version_is_stable` holds "Each version is stable", its failure
  naming each version that is not marked stable and saying that `main`
  takes the pin once production speaks the version (design 1).
  `each_version_is_stable` fails at this pin, on version 4 alone; that is
  its work, and it is no check of this change's tasks. True when
  `devenv shell -- moon run ledger:test-files -- tests::events::the_committed_rust`,
  `devenv shell -- moon run ledger:test-files -- tests::events::the_team_events`
  and
  `devenv shell -- moon run ledger:test-files -- tests::events::version_4s_events`
  pass.
- [ ] 2.2 The opening takes the eight events (design 7): `schema()`,
  `MAKERS` and `IDENTIFIERS` hold them, and the docs of `spoken()` and of
  the crate say that the names are those of the pinned copy and that a
  test of its own holds its versions to stable. `tests/opening.rs`:
  `the_versions_the_cloud_speaks` holds the names to each event of the
  pinned copy, `the_makers_the_cloud_names` holds the makers of the spec,
  and `each_published_example_is_taken`, renamed
  `a_published_example_of_each_event`, holds the events with no example to
  the three that the spec names and commits each other event's examples.
  True when
  `devenv shell -- moon run ledger:test-files -- tests::opening` passes.
- [ ] 2.3 `v4.MemberKeyRegistered` and `v4.MemberKeyRevoked` are key
  events, read in one form with version 1's (design 2).
  `registered_message`, `holds_message` and `revoked_message` take that
  form. `tests/log.rs` builds each of the two for a test, a plain key's
  among them. A new module `tests/member_keys.rs` holds
  `one_message_for_both_versions` and `a_chain_over_two_versions`, whose
  version 4 key is a security key. True when
  `devenv shell -- moon run ledger:test-files -- tests::member_keys` and
  `devenv shell -- moon run ledger:test-files -- tests::examples` pass.
- [ ] 2.4 `v4.FirstKeySigned` is a key event, checked under its own key
  (design 3), by a message builder `first_key_message`. A new module
  `tests/first_key.rs` holds `a_first_key_signed_at_a_visit`,
  `a_first_key_signed_for_another_ledger`,
  `a_first_key_that_another_key_signed` and
  `a_signed_first_key_of_a_member_with_a_key`. `tests/examples.rs`'s
  `the_schemas_examples` holds both examples of `v4.FirstKeySigned` too,
  each verified under the key that the event names, in the account's
  domain, and its count of signed examples is ten. True when
  `devenv shell -- moon run ledger:test-files -- tests::first_key` and
  `devenv shell -- moon run ledger:test-files -- tests::examples` pass.

## 3. The setting of plain keys

- [ ] 3.1 `v4.PlainKeyPolicyChanged` is a key event (design 4): the key
  fold holds its `previous` to the last setting's digest, refusing a break
  with `Fault::Setting`, and its signature to a key that stands for `by`,
  by a message builder `plain_keys_message`. `Keys` takes the setting as a
  step, and `Ledger::plain_keys(at)` answers the public enum `PlainKeys`.
  `tests/log.rs` builds a setting. A new module `tests/plain_keys.rs`
  holds `a_ledger_with_no_setting`, `the_setting_at_entries`,
  `a_setting_that_names_a_wrong_previous`,
  `a_setting_signed_over_another_setting` and `the_settings_message`, and
  `tests/teams.rs`'s `the_readers_classes_of_events` holds the spec's key
  events, version 4's four among them. True when
  `devenv shell -- moon run ledger:test-files -- tests::plain_keys` and
  `devenv shell -- moon run ledger:test-files -- tests::teams::the_readers_classes_of_events`
  pass.
- [ ] 3.2 Only a touch signs a key event or a setting (design 5):
  `KeyFold::signed_by` refuses a plain key's signature, saying that no
  touch signed it, and a `possession` takes a plain key's own.
  `tests/plain_keys.rs` holds `a_plain_key_signs_a_later_key`,
  `a_plain_key_signs_the_setting` and
  `a_plain_keys_possession_that_fails`. True when
  `devenv shell -- moon run ledger:test-files -- tests::plain_keys` passes.
- [ ] 3.3 `Keys::step` refuses a member's plain key registered while the
  setting forbids it, with `Fault::PlainForbidden`, which names the key,
  the member and the setting's entry, or that no entry allows plain keys
  (design 4). `tests/plain_keys.rs` holds
  `a_plain_key_registered_while_allowed`,
  `a_plain_key_registered_with_no_setting` and
  `a_plain_key_registered_after_an_entry_that_forbids_it`. True when
  `devenv shell -- moon run ledger:test-files -- tests::plain_keys` passes.
- [ ] 3.4 `StandingKey` and `Held` hold `forbidden`, read at the entry
  asked (design 6). `tests/plain_keys.rs` holds
  `a_plain_key_under_each_setting` and
  `a_machines_plain_key_where_plain_keys_are_forbidden`. `tests/keys.rs`'s
  property `any_sequence_of_key_events` draws settings too, and security
  keys beside plain ones, and becomes `any_sequence_of_keys_and_settings`,
  which holds the scenarios "Any sequence of key events" and "Any sequence
  of keys and settings". True when
  `devenv shell -- moon run ledger:test-files -- tests::plain_keys` and
  `devenv shell -- moon run ledger:test-files -- tests::keys` pass.
- [ ] 3.5 `Ledger::counts` answers `Counted::Forbidden` (design 6).
  `tests/heads.rs` holds `plain_keys_forbidden_before_the_head`,
  `plain_keys_forbidden_after_the_head`,
  `a_machines_plain_key_and_a_ledger_with_no_setting` and
  `no_head_yet_and_a_plain_key`. True when
  `devenv shell -- moon run ledger:test-files -- tests::heads` passes.
- [ ] 3.6 The crate's docs say what the read now takes: `lib.rs`,
  `keys.rs`, `heads.rs` and `read.rs` name the signed first key, a
  member's plain key, the setting and the touch that a key event needs,
  and `lib.rs` gives `PlainKeys` out. True when
  `devenv shell -- moon run ledger:lint` and
  `devenv shell -- moon run ledger:format` pass.
