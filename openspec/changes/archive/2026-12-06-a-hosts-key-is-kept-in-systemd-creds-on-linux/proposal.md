# Proposal

## Why

`weir-attach` keeps a host's key only in the macOS keychain, so an
attach on Linux is refused:

    flume host attach --cloud https://staging.boomdrive.dev <code>
    refused: linux has no credential store that weir keeps a host's key in: weir keeps it in the macOS keychain alone

`the-hosts-key-is-kept-only-in-the-hosts-credential-store@c1481886e7e1`
names two stores: the macOS keychain, or an encrypted systemd
credential. `weir-attach` builds only the first. Boomdrive's runner
already keeps a key on Linux as a credential that the user's
`systemd-creds` encrypts, systemd 256 or later
(`boomdrive-hosted`'s `SystemdCreds`), and Boomdrive's NixOS module
asserts that version.

## What Changes

- On Linux, `credential_store` gives a store that keeps each host's key
  as a credential that the user's `systemd-creds` encrypts, systemd 256
  or later. The credential's name is `weir-attach.` and the account of
  its `host.toml`'s path
  (`a-hosts-key-is-kept-under-the-path-of-its-host-toml@cb2db88bb6cb`),
  and it lies in the folder `credstore.encrypted` beside that
  `host.toml`. The key reaches `systemd-creds` on standard input and
  comes back on its standard output. No file in the clear holds it.
- On a Linux whose `systemd-creds` is older than systemd 256, names no
  version or cannot be run, `credential_store` refuses, naming the
  version it found and systemd 256.
- `KeyName` gains `credential`, the credential's name. `KeyError` gains
  the three refusals of a Linux store, and `NoStore` names both stores.
- macOS is unchanged.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `host-key`: on Linux the key is a credential that the user's
  `systemd-creds` encrypts; a systemd older than 256 keeps no key; only
  an operating system other than macOS and Linux has no store.

## Impact

- `crates/weir-attach`: a new `src/systemd.rs`, `src/keychain.rs`,
  `src/key.rs`, `src/lib.rs`, `moon.yml`'s comment on the test task,
  and the unit tests.
- flume's `host attach` and `flume host` call `credential_store`, as
  they do now, and keep and read a host's key on Linux once flume takes
  weir's next revision. Neither changes its code.
