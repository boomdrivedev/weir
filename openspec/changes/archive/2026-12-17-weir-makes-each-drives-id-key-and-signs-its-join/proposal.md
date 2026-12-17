# Proposal

## Why

A drive's id is no secret, so the cloud takes a host's drive only by a
proof that the drive's id key signs over the drive's id and the joining
Account's id (`a-drive-keeps-the-id-it-was-made-with-for-life@1e0c9793abe5`,
`knowing-an-id-never-gives-control-of-it@6bcd3b6bad50`). weir owns the
id key, the id's function, the key's form, the signature's namespace,
the signed act and the check of the proof
(`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`). The cloud's join
route already calls one check and refuses every join until weir's
verifier stands there, and the host gives each drive's proof at its
attach (`the-first-run-offers-to-join-each-drive-the-machine-keeps@33b343d55e92`).
weir makes no drive and holds no id key yet, so no host's drive can
join.

## What Changes

- **A drive's id comes from its id key.** A new crate, `weir-drive-id`,
  holds the id key, an Ed25519 key given as an OpenSSH `ssh-ed25519`
  line, and the drive's id derived from its public key: a lower-case
  UUID of version 5 under a namespace that weir fixes, never of version
  8, the form of every id the cloud makes. The crate reads no file,
  clock or random source, so the cloud can build its check as it is.
- **The join's proof and its check.** The act is
  `weir-drive-join/1`, the drive's id and the Account's id, each after
  a NUL byte. The proof is the id key's armored SSH signature over the
  act in the namespace `weir-drive-join`, hashed with SHA-512. The check
  takes a drive's id, an Account's id, a key line and a proof. It holds
  only where the key is `ssh-ed25519`, the key gives the drive's id, and
  weir-sign's check takes the proof by that key over the act.
- **weir makes a host's drive.** `weir-attach` makes the drive's id key,
  keeps it in the host's credential store under the path of the host's
  own `host.toml` and the drive's id, reads it back, and appends the
  drive's entry to that file, keeping its text. Two makes at once each
  add their drive.
- **weir signs each drive's join at the attach.** Given the Account's
  id, `weir-attach` signs the join of each drive that no account holds
  with that drive's id key, and names each drive whose key it lacks.
- **weir deletes the id key of a joined drive.** Once an account's
  `host.toml` lists a drive of the host's form, `weir-attach` deletes
  that drive's id key.
- **The credential store deletes.** The macOS keychain and the user's
  `systemd-creds` keep, read and delete an id key through a store of
  their own, beside the host's key and each tool's secret, which keep
  their traits.

## Capabilities

### New Capabilities

- `drive-id`: a drive's id key, the id derived from it, the act and the
  proof of a drive's join, and the check of a proof.
- `drive-id-key`: how weir keeps a drive's id key in the host's
  credential store, makes a host's drive, signs each drive's join at the
  attach and deletes the key once an account's `host.toml` lists the
  drive.

### Modified Capabilities

None. The host's own `host.toml` keeps its format and its reading
(`host-drives`), and the host's key and each tool's secret keep their
names and stores (`host-key`, `tool-secret`).

## Impact

- `crates/weir-drive-id`, new: the id key, the id, the act, the proof and
  the check, its tests, and its moon project `drive-id`. It takes
  `ssh-key`, `uuid`, `zeroize` and `weir-sign` from the workspace.
- `crates/weir-attach`: the id key's name and store, the keychain's and
  `systemd-creds`'s keep, read and delete of it, the make of a drive,
  the proofs at the attach and the delete of a joined drive's key, with
  their tests, its exports and its `description`.
- The workspace's `Cargo.toml` takes the crate among its `members` and
  `uuid`'s `v5` feature; `.moon/workspace.yml` lists `drive-id`. The
  moon inputs of `attach`, `resident` and `ledger` name the two crates
  that `weir-attach` now builds with.
- No schema, call body or `host.toml` format changes, and no claim is
  proposed: the formats are weir's design, in this change.
- Out of scope, each its own unit: the cloud's join route calling this
  check, as WebAssembly or as a crate at a named revision; flume host
  making a drive, carrying each proof on its socket at the attach and
  asking for the delete after it writes an account's `host.toml`.
