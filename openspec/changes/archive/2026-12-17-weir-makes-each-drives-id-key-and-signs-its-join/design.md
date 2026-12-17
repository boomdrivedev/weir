# Design

## Context

See proposal.md for why. What stands at the change's base, `7f6a3467`:

- `weir-attach` reads the host's own `host.toml`, `weir-host-drives/1`,
  and lists every drive that the host keeps from the folder its caller
  gives (`read_own_drives`, `read_host_drives`). It writes an account's
  `host.toml` (`write_attachment`) and never the host's own. No code of
  weir or of any tool makes a host's drive.
- `weir-attach` keeps the host's key, an Ed25519 key kept as 64 hex
  digits, through `KeyStore`, and a tool's secret through `SecretStore`.
  `Keychain` runs `/usr/bin/security`, and `SystemdCreds` runs
  `systemd-creds --user` in `credstore.encrypted` beside a `host.toml`.
  Neither store deletes. Seven tools implement `KeyStore` in their own
  code, to wrap `credential_store` or to fake a store in a test.
- `weir-sign` checks an armored SSH signature of a plain `ssh-ed25519`
  key, in its caller's namespace, with `ssh-key` 0.6.7 and no OpenSSH
  (`verify`).
- The cloud's join route takes a path that is a lower-case UUID of any
  version but 8, and hands the drive's id, the caller's Account id and
  the body's `key` and `proof` to `checkIdKeyProof`, which refuses every
  join until weir's check stands there (boomdrive-cloud's archived change
  `a-drives-join-is-taken-only-with-its-id-keys-proof`).

The design rests on these claims:

- `a-drive-keeps-the-id-it-was-made-with-for-life@1e0c9793abe5`: the id
  key, the id from it by a one-way function, the proof over the drive's
  id and the Account's id signed at the attach, and the delete of the key
  once the Account's `host.toml` lists the drive. This change names the
  function, the key's form and the signature's namespace, as it says.
- `the-first-run-offers-to-join-each-drive-the-machine-keeps@33b343d55e92`:
  at its attach, the host names each drive of its own `host.toml` by its
  id, its name and the proof that weir gives.
- `a-drives-join-holds-its-id-in-the-drive-before-any-write@88502292c0eb`:
  the join carries the id key's public key and its signature, and an id
  of the cloud's form, a UUID of version 8, never passes.
- `knowing-an-id-never-gives-control-of-it@6bcd3b6bad50` and
  `who-signed-is-read-from-the-key@b2256fbe7d64`: the key that counts is
  the one that gives the drive's id, never a key that the proof carries.
- `a-rule-two-tools-apply-has-one-owner@9141538ac2c2`: weir owns the
  formats and the check; the cloud calls weir's code.
- `a-carried-act-counts-only-by-its-makers-own-signature@3ae4a3155196`:
  the host makes the proof, and the tool that carries it signs nothing.
- `host-toml-lists-every-drive-the-host-keeps@bef4b853ab25`: a host's own
  drive is made by a write of its entry with a new id.
- `a-host-with-no-account-keeps-each-of-its-drives-on-the-host@dbd8356c7faa`:
  the key and the drive stay on the host until the join.
- `every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml@ac59b1f01553`
  and `a-hosts-attachment-lies-in-flumes-configuration-folder@202176447b49`:
  the folder of the `host.toml` files is the caller's, read through
  weir's one reading.
- `the-hosts-key-is-kept-only-in-the-hosts-credential-store@c1481886e7e1`,
  `a-hosts-key-is-kept-under-the-path-of-its-host-toml@cb2db88bb6cb`,
  `the-hosts-key-is-read-through-macos-own-security@bef59f2501f6`,
  `weir-attach-keeps-a-hosts-key-on-linux-beside-its-host-toml@0b1d96297164`
  and `weir-attach-reads-back-each-secret-it-keeps@43c190e9bb50`: the id
  key is kept as the host's key is.
- `a-store-of-a-drive-is-named-by-its-store-and-its-drive@9431a33ca0f5`:
  the id goes into each store's name, so it holds only letters, digits
  and `-`.
- `weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace@68734275cc7c`:
  the check of an SSH signature that this change calls.
- `every-record-names-its-format-and-major@cc7eaffb9dda`: the act names
  `weir-drive-join/1`.
- `no-record-of-weirs-holds-a-secret@7e353b9f1b8d`,
  `no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1`,
  `weirs-code-names-no-tool-of-the-family-and-no-source@3e9d1926a474`,
  `weirs-test-code-names-no-tool-either@eefaa714b65f` and
  `no-credential-in-the-repository@a349a974ad13`: no word holds a key,
  the caller gives every path, the code and tests name no tool, and each
  test's key is RFC 8032's or made from random bytes.
- `a-rule-over-every-input-is-one-property-test@e907c4f925b9`,
  `logic-is-tested-as-units-and-few-tests-run-the-binary@85a7e3da7f26`
  and `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`.
- `each-part-is-a-moon-project@561ca40fb85c`,
  `one-task-per-check@1c550fb50c1d`,
  `a-test-tasks-key-changes-only-with-what-its-tests-read@97cf1ca4d38d`
  and `a-tools-dependencies-leave-its-license-free@2803a3e46579`: the new
  crate's project, and the inputs of each project that builds it.

It departs from one claim, as `weir-attach` already does:
`each-process-a-tool-starts-goes-through-weir-residents-child-call@2bce19daa836`.
The id key's runs of `security` and `systemd-creds` go through std's
`Command`, as the host's key's do, since `weir-resident` builds on
`weir-attach` and cannot be called from it. Each run is waited on to its
end before the call returns.

## Goals / Non-Goals

**Goals:**

- One check of a join's proof, in a crate that the cloud can take as it
  is, and one signer of it, both weir's.
- A host's drive is made only with its id key kept, and its key is gone
  once an account's `host.toml` lists it.
- `KeyStore`, `SecretStore` and every tool that implements them stay as
  they are.

**Non-Goals:**

- The cloud's call of the check, as WebAssembly or as a crate at a named
  revision, and its tests of a join with a good proof.
- flume host's make of a drive, its carrying of each proof at the attach,
  and its call of the delete after it writes an account's `host.toml`.
- The move of a joined drive's entry out of the host's own `host.toml`,
  and the default drive, which a make leaves as the file gives it.
- A drive that a host made before this change: it has no id key and
  cannot join; its rules move into a new drive.
- A `weir` command for any of it.

## Decisions

### 1. A crate of its own, `weir-drive-id`, for the id, the act, the proof and the check

The id key's public form, the id, the act, the signer and the check live
in a new crate, `crates/weir-drive-id`, moon project `drive-id`. It takes
`ssh-key`, `uuid`, `zeroize` and `weir-sign`, and holds no file, clock,
program, network or random source: the caller gives the key's 32 bytes.
So the cloud builds the check from the crate, and `weir-attach` keeps,
makes and signs through it.

- `DriveIdKey::from_seed(&[u8; 32])`, its `line()`, `id()` and
  `sign_join(account)`, which gives a `JoinProof { drive, key, proof }`;
  its private half as 64 lowercase hex digits and back, for the store, in
  memory that is wiped; its debug form `DriveIdKey(<id>)`.
- `drive_id_of(&[u8; 32])` and `is_host_drive_id(&str)`.
- `act(drive, account)` and `check_join(drive, account, key, proof)`,
  which answers `Ok(())` or a `Refusal`, one case for each check.
- Not taken: the code in `weir-attach`. The cloud would then take
  `reqwest`, `tokio` and the store's programs to check a signature.
- Not taken: the code in `weir-sign`. Its subject is a person's act,
  signed by `ssh-keygen` with a key in a file, and its namespace is its
  caller's.

### 2. The key's form: Ed25519, given as an `ssh-ed25519` line

The id key is an Ed25519 key from 32 bytes. Its public half is given as
an OpenSSH public key line with no comment, as the claim's example shows
it, and its private half is kept as the host's key's is, 64 lowercase hex
digits.

- Not taken: the 32 public bytes in base64url, as the host's calls send
  the host's key. A proof of PROTOCOL.sshsig names its key in OpenSSH's
  form, and the line is the form any reader of it checks against.

### 3. The id's function: the version 5 UUID of the public key

The id is RFC 9562's UUID of version 5, SHA-1 over a namespace and a
name, with the namespace `46cfbe64-2e20-4618-bea5-d19f7f1f8692`, fixed by
weir, and the name the key's 32 public bytes, written in lower case. The
`uuid` crate makes it, with its `v5` feature.

- It is a lower-case UUID of a version other than 8, which the cloud's
  join route takes, and its version tells it from every id the cloud
  makes.
- Its letters, digits and `-` are a drive's id that `host.toml` and a
  store's name take.
- Finding a second key of a given id takes a second preimage of SHA-1
  over 122 bits, which no known attack finds. SHA-1's collisions let one
  maker find two keys of one id, which are both its own.
- Not taken: a UUID of version 8 over SHA-256, RFC 9562's form for it.
  Version 8 is the cloud's form, which the join route refuses.
- Not taken: SHA-256's digits in a UUID of version 4. Version 4 says its
  bits are random, and a reader of the id could not tell it from one.

### 4. The act and the namespace

The act is `weir-drive-join/1`, a NUL byte, the drive's id, a NUL byte
and the Account's id, as the host's statements put a NUL byte before
each field. The act names its format and major. The Account's id is
refused where it is empty or holds a NUL byte, so no field ends the act
early. The namespace of the signature is `weir-drive-join`, which names
weir's format and no tool.

- Not taken: the caller's namespace, as `weir-sign` takes it. The signer
  and the check are called by two tools, which would hold one word
  twice.

### 5. The proof and the check

The proof is the id key's armored SSH signature of PROTOCOL.sshsig over
the act, in the namespace `weir-drive-join`, hashed with SHA-512, with
`\n` line ends. `ssh-key` signs it in the process: no program runs and no
file holds the key. The check refuses, in order:

1. a line that is no OpenSSH public key;
2. a key of a type other than `ssh-ed25519`;
3. a key that gives another drive's id;
4. an Account's id that forms no act;
5. a proof that `weir_sign::verify` refuses in the namespace
   `weir-drive-join` for that key over the act, its refusal carried
   whole: no SSH signature, another namespace, another hash, another key,
   or no verify.

So the key that counts is the one that gives the id, and the key that
the signature names must be that key.

- Not taken: `weir-sign`'s `SshKeygen`. It signs with a key in a file,
  and the id key lives only in the credential store.
- Not taken: a check of the signature in the new crate's own code. It
  would be a second copy of `weir-sign`'s check of a plain key.

### 6. The id key's store

A new trait in `weir-attach`, `IdKeyStore`, with `keep_id_key`,
`read_id_key` and `delete_id_key`, the last answering whether a key was
there. `Keychain` and `SystemdCreds` implement it, and `id_key_store()`
and `id_key_store_for(os)` give the store of each operating system and
refuse any other, as `credential_store` does.

- The name, `IdKeyName::of(path, drive)`: the service and Linux
  credential `weir-drive-key.<drive id>`, and on macOS the account, the
  hex SHA-256 digest of the absolute path of the host's own `host.toml`.
  No host's key or tool's secret begins `weir-drive-key.`.
- macOS: the keep and the read take the host's key's runs, under the id
  key's service and account. The delete runs
  `security delete-generic-password -s <service> -a <account>` with the
  keychain where one is given, and reads exit 44 as no key.
- Linux: the keep and the read take the host's key's runs of `encrypt`
  and `decrypt`, beside the host's own `host.toml`. The delete removes
  the credential's file, and reads a file not found as no key.
- Not taken: a method on `KeyStore` or `SecretStore`. Each tool that
  implements them would have to change.

### 7. The make of a drive

`make_drive(folder, name, repositories, store)` in `weir-attach`:

1. refuses a folder that is not absolute, makes it where none is, and
   holds an exclusive lock on it, std's `File::lock` on the opened
   folder, to its end, so makes at once take turns;
2. reads the host's own `host.toml` and the list of the host's drives,
   and refuses a file that does not read, an empty name, a name that a
   listed drive has, and a repository that is not `<owner>/<name>`;
3. makes the key from 32 bytes of `getrandom`, keeps it under its name
   and reads it back, and deletes it and refuses where the store gives
   another key or none;
4. adds the drive's `[[drives]]` table after the file's text, or after
   `format = "weir-host-drives/1"` where no file is, reads the new text
   back as the host's own `host.toml` listing the drive, and writes it as
   `write_attachment` writes, to a temporary file in the folder that is
   synced and renamed onto the path;
5. deletes the key and refuses where the text does not read back or the
   write fails, naming the file;
6. answers the drive as an `OwnDrive`.

The file keeps its text byte for byte, comments among them: a person
writes it too.

- Not taken: the file written again through `toml`'s serializer. It
  drops the person's comments and order.
- Not taken: `toml_edit`. A dependency for one table added at the end.
- Not taken: a caller that writes the entry. Each tool would write
  weir's format in its own code, and a drive could be listed with no
  key.
- Not taken: a lock file beside `host.toml`. The lock of the folder
  leaves no file behind.

### 8. The proofs at the attach

`join_proofs(folder, account, store)` refuses an Account's id that forms
no act, and a host's own `host.toml` that does not read. For each drive
that `read_host_drives` lists with no account, in its order, it gives a
`DriveJoin` with the drive's id and name and either its `JoinProof` or
why it cannot join: its id is no host's drive's id, no key is kept for
it, or the kept key gives another id. It reads no key for a drive that
an account's `host.toml` lists. A run of the store that fails refuses
the call.

### 9. The delete of a joined drive's key

`forget_joined_id_keys(folder, store)` deletes the id key of each drive
that `read_host_drives` lists with an account and whose id is a host's
drive's id, and answers those whose key the store held. It asks the
store nothing for a drive the cloud made. The writer of an account's
`host.toml` calls it after each write.

- Not taken: the delete inside `write_attachment`. It takes no store,
  and its every caller would change.

### 10. The errors

`weir-attach` gives one error, `IdKeyError`, for the name, the make, the
proofs and the delete: a store's `KeyError`, a file's
`AttachmentError`, a taken name, refused names and repositories, a store
that does not give the key back, and an Account's id that forms no act.
Its words name what fails and hold no byte of a key.

### 11. The tests

The new crate's tests use RFC 8032's first and second test keys and keys
from random seeds, a property test over seeds and Account ids for every
signed proof and every id, and a test that no file names a tool.
`weir-attach`'s tests take a store of their own that records each ask,
the keychain made for a test on macOS, and the script that stands in for
`systemd-creds`, as the host's key's tests do.

## Risks / Trade-offs

- [A host that loses a drive's id key before the join cannot join that
  drive] → The claim takes it: its rules move into a new drive.
- [The proofs at the attach bind each drive to that Account before the
  person picks one] → A proof joins only that Account, and only the
  person's choice in the first run posts it.
- [A make that dies between its keep and its write leaves a key of no
  drive] → It is a key of no listed drive, which no proof uses.
- [A lock of a folder holds on macOS and Linux, and on no other
  operating system weir keeps a key in] → No other one keeps an id key.
- [The cloud builds the crate as WebAssembly] → The crate holds no I/O
  and no random source. Its build for the cloud is the cloud's unit.
