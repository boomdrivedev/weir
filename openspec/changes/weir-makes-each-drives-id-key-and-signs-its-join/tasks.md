# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. Each test holds the scenario whose name it
takes in snake case, after the prefix that its task gives. A project's
`test-files` task passes what follows `--` to `cargo test -p <crate>`,
so `-- <path>` runs the tests whose path holds it, and each task leaves
its crate and all its tests building. Each doc comment says its point or
names the claims it rests on, by the names that design.md gives. No
code, doc or test names a tool of the family: a test's Accounts are
`acct-1` and `acct-2`, its repository `example/notes`
(`weirs-code-names-no-tool-of-the-family-and-no-source`,
`weirs-test-code-names-no-tool-either`). No test holds a credential: a
test's key is RFC 8032's first or second test key or is made from random
bytes (`no-credential-in-the-repository`).

## 1. The crate weir-drive-id

- [x] 1.1 `crates/weir-drive-id` stands as design decision 1 gives it:
  its `Cargo.toml` with a `description`, the workspace's edition and
  licence, `ssh-key`, `uuid`, `zeroize` and `weir-sign` (by path) among
  its dependencies, `proptest` among its dev-dependencies,
  `doctest = false` and the workspace's lints; its `src/lib.rs` with
  `#![deny(missing_docs)]` and a crate doc naming the claims of design
  decisions 1 to 5; and `src/tests/names.rs`, as `weir-sign`'s, holding
  that no file of the crate names a tool of the family. The workspace's
  `Cargo.toml` lists it among `members`, gives it a line in its header's
  list of crates, and takes `uuid` with the `v5` feature beside `v4`,
  its comment saying that version 5 gives a host's drive's id;
  `Cargo.lock` takes it as `cargo` writes it. `crates/weir-drive-id/moon.yml`
  holds `format`, `lint`, `typecheck` and `test`, each tagged with its
  layers as `weir-sign`'s are and with the inputs
  `/crates/weir-drive-id/**/*`, `/crates/weir-sign/**/*`, `/Cargo.toml`,
  `/Cargo.lock`, `/devenv.nix`, `/devenv.lock` and `/.prototools`, and a
  `test-files` task that is no check; `.moon/workspace.yml` lists the
  project as `drive-id`. True when
  `devenv shell -- moon run drive-id:typecheck drive-id:lint root:lint-licenses root:lint-toml root:lint-yaml`
  passes and `devenv shell -- moon run drive-id:test-files -- tests::names`
  passes.
- [x] 1.2 The id key and its id, as design decisions 2 and 3 give them:
  `DriveIdKey::from_seed`, its public half, `line()`, `id()`, its
  private half as 64 lowercase hex digits and back in memory that is
  wiped, and its debug form `DriveIdKey(<id>)`; `drive_id_of`, the
  namespace `46cfbe64-2e20-4618-bea5-d19f7f1f8692` as a named constant,
  and `is_host_drive_id`. `src/tests/key.rs` holds "The line of a known
  key", "The id of a known key", the property test "Every key's id"
  over random seeds, which also holds the hex round trip, the table test
  "Ids that are no host's drive's", and "An id key's debug form", each
  test prefixed `key_`. True when
  `devenv shell -- moon run drive-id:test-files -- tests::key::key_`
  passes.
- [ ] 1.3 The act and the proof, as design decisions 4 and 5 give them:
  `act(drive, account)`, which refuses an empty Account's id and one
  that holds a NUL byte, naming it, and `DriveIdKey::sign_join(account)`,
  which gives a `JoinProof` of the drive's id, the key's line and the
  armored proof signed by `ssh-key` in the process with `\n` line ends.
  `src/tests/join.rs` holds "The act of a join", "An Account's id that
  no act holds" and "A proof read back", which reads the proof with
  `ssh_key::SshSig` and verifies it against the line's key, each test
  prefixed `join_`. True when
  `devenv shell -- moon run drive-id:test-files -- tests::join::join_`
  passes.
- [ ] 1.4 The check, as design decision 5 gives it:
  `check_join(drive, account, key, proof)` and its `Refusal`, one case
  for each check in order, the last carrying `weir_sign::Refusal` whole,
  each with words that name what fails. `src/tests/check.rs` holds the
  property test "Every proof that weir signs" over random seeds and
  Account ids, "A copied id", "A proof copied into another Account", the
  table test "Lines that are no id key" and the table test "Proofs of no
  join", whose signatures in the namespace `file` and hashed with
  SHA-256 `ssh-key` makes from the id key, each test prefixed `check_`
  and each refusal compared as its case. True when
  `devenv shell -- moon run drive-id:test-files -- tests::check::check_`
  passes and `devenv shell -- moon run drive-id:lint drive-id:format`
  passes.

## 2. weir-attach takes the crate and keeps the id key

- [ ] 2.1 `crates/weir-attach/Cargo.toml` takes `weir-drive-id` by path,
  with a comment that it gives a drive's id key, its id and its proof.
  The inputs of every task of `crates/weir-attach/moon.yml`,
  `crates/weir-resident/moon.yml` and `crates/weir-ledger/moon.yml` that
  names its crates' folders name `/crates/weir-drive-id/**/*` and
  `/crates/weir-sign/**/*` too
  (`a-test-tasks-key-changes-only-with-what-its-tests-read`). True when
  `devenv shell -- moon run attach:typecheck resident:typecheck ledger:typecheck root:lint-yaml`
  passes.
- [ ] 2.2 A new `src/id_key.rs` holds `IdKeyName::of(path, drive)`, the
  trait `IdKeyStore` and `IdKeyError`, as design decisions 6 and 10 give
  them, and `src/lib.rs` exports them. `src/tests/id_key.rs`, listed in
  `src/tests/mod.rs`, holds "The names of an id key" and "Names that are
  refused", each test prefixed `name_`. True when
  `devenv shell -- moon run attach:test-files -- tests::id_key::name_`
  passes.
- [ ] 2.3 `Keychain` implements `IdKeyStore` through `/usr/bin/security`
  alone, as design decision 6 gives it: the keep's line on the standard
  input of `security -i`, the read, and the delete by
  `delete-generic-password`, exit 44 read as no key. `src/tests/keychain.rs`
  holds "The id key on no command line" and, on macOS alone, over a
  keychain made for the test, "An id key kept, read back and deleted"
  and "A delete of no key", each test prefixed `id_key_`. True when
  `devenv shell -- moon run attach:test-files -- tests::keychain::id_key_`
  passes.
- [ ] 2.4 `SystemdCreds` implements `IdKeyStore`, as design decision 6
  gives it: the credential `weir-drive-key.<drive id>` in
  `credstore.encrypted` beside the host's own `host.toml`, kept and read
  by the host's key's runs, and deleted by removing its file, a file not
  found read as no key. `src/tests/systemd.rs` holds, over its script
  that stands in for `systemd-creds`, "An id key kept, read back and
  deleted", "The id key on no command line and in no clear file" and "A
  delete of no key", each test prefixed `id_key_`. True when
  `devenv shell -- moon run attach:test-files -- tests::systemd::id_key_`
  passes.
- [ ] 2.5 `id_key_store()` and `id_key_store_for(os)` give the keychain
  for `macos`, open `SystemdCreds::for_user` for `linux`, and refuse any
  other operating system with the words of `KeyError::NoStore`, and
  `src/lib.rs` exports both. `src/tests/id_key.rs` holds "Another
  operating system", which asks for `freebsd`'s store in a scratch folder
  and finds no file written, prefixed `store_`. True when
  `devenv shell -- moon run attach:test-files -- tests::id_key::store_`
  passes.

## 3. weir-attach makes a host's drive

- [ ] 3.1 A new `src/make.rs` holds `make_drive(folder, name,
  repositories, store)`, as design decision 7 gives it, and `src/lib.rs`
  exports it. `src/tests/mod.rs` gains an `IdKeyStore` of the tests' own
  that keeps keys in memory, records each ask, and can be told to give
  another key back. `src/tests/make.rs` holds "A drive made in an empty
  folder", "A drive made beside the file's own text", "Makes at once",
  eight threads in one folder, "A file that does not read", "A name that
  a listed drive has", "A store that does not give the key back" and "A
  file that cannot be written", whose folder the test sets to mode 0500,
  each test prefixed `make_`. True when
  `devenv shell -- moon run attach:test-files -- tests::make::make_`
  passes.

## 4. weir-attach signs each join and deletes a joined drive's key

- [ ] 4.1 A new `src/joins.rs` holds `join_proofs(folder, account,
  store)` and `DriveJoin`, as design decision 8 gives them, and
  `src/lib.rs` exports them. `src/tests/joins.rs` holds "Two drives of
  the host", which holds each proof to `weir_drive_id::check_join`,
  "Drives that cannot join", "A drive that an account holds" and "Asks
  that are refused", each test prefixed `proofs_`. True when
  `devenv shell -- moon run attach:test-files -- tests::joins::proofs_`
  passes.
- [ ] 4.2 `src/joins.rs` holds `forget_joined_id_keys(folder, store)`, as
  design decision 9 gives it, and `src/lib.rs` exports it.
  `src/tests/joins.rs` holds "A joined drive", "A drive that the cloud
  made" and "A second delete", each test prefixed `forget_`. True when
  `devenv shell -- moon run attach:test-files -- tests::joins::forget_`
  passes.
- [ ] 4.3 The docs say that weir keeps each drive's id key, makes a
  host's drive, signs each drive's join at the attach and deletes a
  joined drive's key: the crate doc of `src/lib.rs`, the docs of
  `src/id_key.rs`, `src/make.rs`, `src/joins.rs`, `src/keychain.rs` and
  `src/systemd.rs`, each naming the claims it rests on, the `description`
  of `crates/weir-attach/Cargo.toml`, and the line for `weir-attach` in
  the header of the workspace's `Cargo.toml`. True when
  `devenv shell -- moon run attach:test-files -- tests::names` passes
  and `devenv shell -- moon run attach:lint attach:format root:lint-toml`
  passes.

## Workflow follow-up

- Archive the change with `openspec archive`, so that
  `openspec/specs/drive-id` and `openspec/specs/drive-id-key` hold its
  requirements.
