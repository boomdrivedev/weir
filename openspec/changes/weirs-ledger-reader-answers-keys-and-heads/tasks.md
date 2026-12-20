# Tasks

One agent works these in order, after reading this change: its
proposal, its design and its specs. Each task names the tests that hold
its scenarios. A project's `test-files` task passes what follows `--` to
`cargo test -p <crate>`, so `-- <path>` runs the tests whose path holds
it. Each task leaves its crate and all its tests building. Each doc
comment says its point or names the claims it rests on, by the names
that design.md gives (`a-code-comment-says-its-point-or-names-a-claim`).

No code, doc or test of weir names a tool of the family
(`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`):

- a test's account is `acct-1`;
- its fake cloud's origin is a local server's;
- the domain of its heads is `example.dev`, and the word of the key's
  address and the calls' first word are `example`;
- the store of its acts is `notes`.

The generated folder `crates/weir-ledger/src/events/` is written only by
`weir schema gen`, and this change does not touch it.

## 1. weir-sign's software keys

- [x] 1.1 `crates/weir-sign/src/tests/soft.rs` moves to `src/soft.rs`,
  item for item, as `pub mod soft` under `#[cfg(feature = "soft")]`
  (design 9):
  - `Cargo.toml` gains the feature `soft`, which takes `ed25519-dalek`
    as an optional dependency, with its reason;
  - weir-sign's own tests take the module from `crate::soft`;
  - the project `sign`'s `lint`, `typecheck`, `test` and `test-files`
    run with `--all-features`.
  True when `devenv shell -- moon run sign:lint` and
  `devenv shell -- moon run sign:typecheck` pass.
- [x] 1.2 A test of the module holds "A software key's signature taken
  by the check" (`a_software_keys_signature_taken_by_the_check`): the
  `sk-ecdsa-sha2-nistp256` key of seed 1 signs an act in `timber-key`
  with its person present, and `verify` takes it with a touch. True when
  `devenv shell -- moon run sign:test-files -- a_software_keys_signature_taken_by_the_check`
  passes.

## 2. weir-attach's check of a host's statement

- [x] 2.1 `statement.rs` gives `check_statement(labels, key, statement, signature)`
  over `Statement::{Attach, Connect, Sync}`. It rebuilds the context
  through the same `context` that the signing calls use, decodes the
  nonce and the signature from base64url, verifies under the key with
  `ed25519-dalek`'s strict verify, and refuses a field of no form,
  naming it (design 10). The crate exports `Statement`,
  `StatementRefused` and `check_statement`. True when
  `devenv shell -- moon run attach:lint` passes.
- [x] 2.2 `src/tests/statement.rs` holds four scenarios, each through
  the statements that weir forms of RFC 8032's first test key:
  - "An attach's statement checked" (`an_attachs_statement_checked`);
  - "A statement checked under another word"
    (`a_statement_checked_under_another_word`);
  - "A sync's statement of another store"
    (`a_syncs_statement_of_another_store`);
  - "A nonce of no form" (`a_nonce_of_no_form`).
  True when `devenv shell -- moon run attach:test-files -- tests::statement`
  passes.

## 3. weir-resident's fake cloud and its reads of the head

- [x] 3.1 `src/tests/object.rs` moves to `src/kit/cloud.rs` as
  `kit::Cloud`, under the feature `kit`, item for item, with `pub` in
  place of `pub(crate)` and a doc for each (design 11). `SEED`,
  `OTHER_SEED`, `DOMAIN`, `head_note` and `signed` move with it.
  - `Cargo.toml` moves `signed_note`, `ed25519-dalek` and `base64` into
    optional dependencies that the feature `kit` takes, each with its
    reason.
  - Every test of the crate that took `tests::object` takes `kit::Cloud`.
  True when `devenv shell -- moon run resident:lint` and
  `devenv shell -- moon run resident:test-files -- tests::ledger_head`
  pass.
- [x] 3.2 `Cloud::write(name, args)` appends an event of the fake's own
  client and session after its head, and sends it to each live pull.
  `Cloud::attached(folder, account)` writes the `host.toml` that
  attaches a host to `account` at the fake's origin, and gives the
  `Attached` with a source of tokens that the fake takes (design 11).
  `src/tests/kit.rs` holds "A copy of a fake cloud's own events"
  (`a_copy_of_a_fake_clouds_own_events`). True when
  `devenv shell -- moon run resident:test-files -- tests::kit::a_copy_of_a_fake_clouds_own_events`
  passes.
- [x] 3.3 `OpenStore::ledger_head(words)` reads the last head taken
  through `kept_head`, and refuses a store that is not a ledger copy
  whose backend is the cloud's object (design 2).
  `src/tests/ledger_head.rs` holds four scenarios:
  - "The head that a copy took" (`the_head_that_a_copy_took`);
  - "A copy that has taken no head" (`a_copy_that_has_taken_no_head`);
  - "A kept head that does not read", for the read
    (`a_kept_head_that_does_not_read_for_the_read`);
  - "A store that is not a ledger copy"
    (`a_store_that_is_not_a_ledger_copy`).
  True when `devenv shell -- moon run resident:test-files -- tests::ledger_head`
  passes.
- [x] 3.4 `OpenStore::under_ledger_head(words)` answers
  `UnderHead { head, events }`: the kept head, and
  `synced_events(head.size())` held to the head's size and to its root
  through `roots_of`. It refuses otherwise with
  `HeadError::Unproduced`, naming the head and the root that the events
  give (design 2). The crate exports `UnderHead`.
  `src/tests/ledger_head.rs` holds three scenarios:
  - "The events under the head" (`the_events_under_the_head`);
  - "An event of the host's own under no head"
    (`an_event_of_the_hosts_own_under_no_head`);
  - "A kept head that the copy's events do not give"
    (`a_kept_head_that_the_copys_events_do_not_give`).
  True when `devenv shell -- moon run resident:test-files -- tests::ledger_head`
  passes.
- [x] 3.5 The docs of the kit, of `ledger_head.rs` and of `store.rs`
  name the fake cloud, the two reads and the claims they rest on. True
  when `devenv shell -- moon run resident:test-files -- tests::names`
  and `devenv shell -- moon run resident:lint` pass.
- [x] 3.6 The tests of a restored history, which the base gives, take
  `kit::Cloud` and `kit::cloud::Asked` in place of `tests::object`. The
  fake cloud's record of each upgrade, pull and push, its refusal of a
  client's upgrades and its event taken in place, which come with them,
  are `pub`, `Asked` and each of its fields with a doc (design 11). True
  when `devenv shell -- moon run resident:lint` and
  `devenv shell -- moon run resident:test-files -- tests::restored`
  pass.

## 4. weir-ledger's one read

- [x] 4.1 weir-ledger takes `weir-tree`, `weir-sign`, `weir-attach` and
  `ssh-key` as dependencies, and `weir-resident` with the feature `kit`
  and `weir-sign` with the feature `soft` as dev-dependencies, each with
  its reason. Its package description names the keys and the store
  heads beside the teams. True when
  `devenv shell -- moon run ledger:typecheck` passes.
- [x] 4.2 `EVENTS` classes each generated event as `Team`, `Key`, `Head`
  or `Nothing`, as design 5's table gives, and `change_of` becomes a
  match over every variant, with no wildcard, that answers each class's
  step. `the_readers_classes_of_events` holds "The reader's classes of
  events" with the key and head classes. True when
  `devenv shell -- moon run ledger:test-files -- tests::teams::the_readers_classes_of_events`
  passes.
- [x] 4.3 `Words::new(head, calls)` and `Ledger::read(copy, words)` read
  the copy as design 1 gives:
  - steps 1 and 2: `Unread::NoBackend`, `Unread::NoHead` and
    `Unread::Head`;
  - step 3's walk, which reads each event through `Event::read` and
    stops at the first name that the generated list lacks, `Stop`
    (design 4);
  - `Unread::Entry` at the first fault.
  `Teams::read` is removed, and `Ledger::teams()`, `Ledger::head()` and
  `Ledger::stop()` give the teams and the read's boundary. The test
  helpers in `src/tests/mod.rs` open a copy through
  `weir_ledger::opening` with `Cloud::attached`, write the events with
  `Cloud::write`, take the head with the words `example.dev` and
  `example`, and read (design 12). `src/tests/read.rs` holds four
  scenarios:
  - "A synced copy with no head" (`a_synced_copy_with_no_head`);
  - "A copy opened with no host.toml" (`a_copy_opened_with_no_host_toml`);
  - "A kept head that the copy's events do not give", for the read
    (`a_kept_head_that_the_copys_events_do_not_give`);
  - "A copy that is shut" (`a_copy_that_is_shut`), kept.
  True when `devenv shell -- moon run ledger:test-files -- tests::read`
  passes.
- [x] 4.4 The teams come from the read alone. `src/tests/read.rs`'s
  tests of the teams open their copies on the fake cloud, and hold four
  scenarios:
  - "A copy opened through weir's opening"
    (`a_copy_opened_through_weirs_opening`);
  - "A copy opened with a schema of the tool's own"
    (`a_copy_opened_with_a_schema_of_the_tools_own`);
  - "A copy with no team event" (`a_copy_with_no_team_event`);
  - "A team event past the head" (`a_team_event_past_the_head`).
  `src/tests/teams.rs`'s fold tests and property test stay as they
  are, and hold the team faults of "A copy whose events do not fold is
  refused whole": "An event that fails its check"
  (`an_event_that_fails_its_check`), "An event of a team never made"
  (`an_event_of_a_team_never_made`), "A team made twice"
  (`a_team_made_twice`), "A name that another team holds"
  (`a_name_that_another_team_holds`), "An event of a removed team"
  (`an_event_of_a_removed_team`), "A member added twice"
  (`a_member_added_twice`) and "A member removed who is not on the
  team" (`a_member_removed_who_is_not_on_the_team`).
  True when `devenv shell -- moon run ledger:test-files -- tests::read`
  and `devenv shell -- moon run ledger:test-files -- tests::teams` pass.

## 5. weir-ledger's keys

- [x] 5.1 The key fold of design 6 keeps each principal's registrations
  and revocations as key steps, each event's digest through
  `weir_tree::leaf`, and the domain's digest. `Ledger::domain`,
  `Ledger::id`, `Ledger::keys` and `Ledger::holder` answer from them as
  design 7 gives. Each is an `Answer` that names the head, with `Behind`
  past it and `stale` past a stop (design 3, design 4). The test events
  are signed with weir-sign's soft keys in `timber-key`.
  `src/tests/keys.rs` holds four scenarios:
  - "The digests of a copy" (`the_digests_of_a_copy`);
  - "Keys at entries" (`keys_at_entries`);
  - "Holders of the keys at entries" (`holders_of_the_keys_at_entries`);
  - "Any sequence of key events" (`any_sequence_of_key_events`), one
    property test over generated steps.
  `src/tests/read.rs` holds three scenarios:
  - "Entries pulled past the head" (`entries_pulled_past_the_head`);
  - "A key event of the host's own" (`a_key_event_of_the_hosts_own`);
  - "Keys asked past the head" (`keys_asked_past_the_head`).
  True when `devenv shell -- moon run ledger:test-files -- tests::keys`
  and `devenv shell -- moon run ledger:test-files -- tests::read` pass.
- [x] 5.2 The fold checks each key event's order (design 6): the chain,
  no key twice, a revocation's key, and the machine's `size` and `head`.
  Each fault is a `Fault` variant, whose text names ids, keys and
  digests and never a signature. `src/tests/keys.rs` holds seven
  scenarios:
  - "A wrong previous" (`a_wrong_previous`);
  - "A second first key" (`a_second_first_key`);
  - "A key registered for a second member"
    (`a_key_registered_for_a_second_member`);
  - "A revocation of a key never held"
    (`a_revocation_of_a_key_never_held`);
  - "A machine's keys" (`a_machines_keys`);
  - "A head that is not its entry's digest"
    (`a_head_that_is_not_its_entrys_digest`);
  - "A size that does not come before its event"
    (`a_size_that_does_not_come_before_its_event`).
  True when `devenv shell -- moon run ledger:test-files -- tests::keys`
  passes.
- [x] 5.3 Each `timber-key` signature is checked over its message, as
  design 6's table lists it, under a key that stands for its signer
  before the event. The carried key is read with `signing_key`, held to
  the signer's standing keys, and verified with `verify`. A member's
  host removal is signed, and a reset's is not. `src/tests/keys.rs`
  holds four scenarios:
  - "A signature that fails" (`a_signature_that_fails`);
  - "A signature by another member's key"
    (`a_signature_by_another_members_key`);
  - "A host removed by a member with no signature"
    (`a_host_removed_by_a_member_with_no_signature`);
  - "A possession that fails" (`a_possession_that_fails`).
  `src/tests/read.rs` holds "A key event that does not fold refuses the
  teams" (`a_key_event_that_does_not_fold_refuses_the_teams`). True when
  `devenv shell -- moon run ledger:test-files -- tests::keys` and
  `devenv shell -- moon run ledger:test-files -- tests::read::a_key_event_that_does_not_fold_refuses_the_teams`
  pass.
- [x] 5.4 `src/tests/examples.rs` holds "The schema's examples"
  (`the_schemas_examples`). It reads the examples of
  `v1.MemberKeyRegistered`, `v1.MemberKeyRevoked`, `v1.HostKeyRevoked`,
  `v2.MachineKeyRegistered` and `v2.MachineKeyRevoked` from the pinned
  copy, each with its domain from its version's shared `$comment`. It
  builds each message through the fold's own builder, and verifies each
  signature and possession under the key that it carries. True when
  `devenv shell -- moon run ledger:test-files -- tests::examples`
  passes.
- [x] 5.5 A `v3.HostKeyRegistered`'s `signed` is checked with
  `check_statement`, under the event's key and `Words`' calls' first
  word (design 6). `src/tests/keys.rs` holds two scenarios, each
  signed by RFC 8032's first test key under the word `example`:
  - "A host's signed registration of its key"
    (`a_hosts_signed_registration_of_its_key`);
  - "A statement signed by another key"
    (`a_statement_signed_by_another_key`).
  True when `devenv shell -- moon run ledger:test-files -- tests::keys`
  passes.
- [x] 5.6 `src/tests/stop.rs` holds two scenarios, each with a
  `v3.DriveRetired` that the fake cloud writes and the copy pulls:
  - "An event that weir's definition lacks"
    (`an_event_that_weirs_definition_lacks`);
  - "Teams past the stop" (`teams_past_the_stop`).
  True when `devenv shell -- moon run ledger:test-files -- tests::stop`
  passes.

## 6. weir-ledger's store heads

- [x] 6.1 Each head event under the head is a `StoreHead`, as written,
  and `Ledger::holding(act)` answers the first head that holds an act,
  of `host` alone for the drive `local` (design 8). `src/tests/heads.rs`
  holds four scenarios:
  - "A store's two heads" (`a_stores_two_heads`);
  - "A head that holds an act" (`a_head_that_holds_an_act`);
  - "An act that no head holds yet" (`an_act_that_no_head_holds_yet`);
  - "A host's own store" (`a_hosts_own_store`).
  True when `devenv shell -- moon run ledger:test-files -- tests::heads`
  passes.
- [x] 6.2 `Ledger::counts(key, principal, act)` answers `ForGood`,
  `Revoked`, `HostOnly` or `NeverHeld`, as design 8 gives.
  `src/tests/heads.rs` holds five scenarios:
  - "A key revoked before the head" (`a_key_revoked_before_the_head`);
  - "A key revoked after the head" (`a_key_revoked_after_the_head`);
  - "A key that the member never held"
    (`a_key_that_the_member_never_held`);
  - "No head yet and a standing key" (`no_head_yet_and_a_standing_key`);
  - "No head yet and a revoked key" (`no_head_yet_and_a_revoked_key`).
  True when `devenv shell -- moon run ledger:test-files -- tests::heads`
  passes.
- [x] 6.3 The docs of weir-ledger's crate and of each module name the
  one read, its boundary, the keys, the store heads and the claims they
  rest on. `src/tests/names.rs` passes over every new file. True when
  `devenv shell -- moon run ledger:test-files -- tests::names` and
  `devenv shell -- moon run ledger:lint` pass.

## Workflow follow-up

- The verify stage runs the gate once, after every task is done.
- Archive the change with `openspec archive`, so that `ledger-read`,
  `ledger-keys`, `ledger-store-heads`, `ledger-teams`, `ledger-heads`,
  `resident-test-kit`, `host-calls` and `person-signature` hold its
  requirements.
