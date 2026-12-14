# Proposal

## Why

A tool on a host holds secrets other than the host's key, such as a
person's sign-in to a service that the tool reads. eddy's part for
Wispr Flow keeps its sign-in in the host's credential store, the macOS
keychain or an encrypted systemd credential, as the host's own key is
kept (`eddys-wispr-part-reads-wispr-flows-remote-mcp-server@98a60088b796`,
`the-hosts-key-is-kept-only-in-the-hosts-credential-store@c1481886e7e1`).
`weir-attach` keeps only the host's key there, so each tool would build
its own store. weir is the one owner of the family's credential store,
and the other tools call it.

## What Changes

- `weir-attach` keeps a tool's named secret in the host's credential
  store and gives it back to that tool alone. The caller names the
  secret by three parts: the absolute path of the tool's folder, the
  tool's name and the secret's name. weir reads it back only under the
  same three parts.
- On macOS the secret is a keychain item, kept and read through
  `/usr/bin/security` alone. It reaches `security` on standard input,
  never on a command line, and weir forms no input line longer than
  `security -i` reads whole.
- On Linux the secret is a credential that the user's `systemd-creds`
  of systemd 256 or later encrypts, in `credstore.encrypted` inside the
  tool's folder.
- A secret holds 1 to 2048 bytes. weir reads each kept secret back and
  refuses a store that does not give the same secret back.
- No file in the clear holds a secret, and no error, debug form or
  other text of weir's holds a byte of one.
- The store's refusals of an operating system or of a `systemd-creds`
  name a tool's secret beside the host's key. The host's key is kept
  and read as before.

## Capabilities

### New Capabilities

- `tool-secret`: a tool's named secret, kept only in the host's
  credential store under the tool's folder, the tool's name and the
  secret's name, and read back under the same three parts alone.

### Modified Capabilities

None. The host's key keeps its names, its stores and its checks
(`host-key`).

## Impact

- `crates/weir-attach`: a new `src/secret.rs`; `src/keychain.rs` and
  `src/systemd.rs` keep and read a secret beside a key; `src/key.rs`'s
  `KeyError` gains the refusals of a secret; `src/lib.rs` exports the
  secret's types; `Cargo.toml`'s description; and the unit tests.
- No new dependency: the crate already takes `base64`, `sha2` and
  `zeroize`.
- Each caller of `credential_store` keeps its code. A refusal's words of
  an unknown operating system or an old `systemd-creds` name a tool's
  secret too.
- eddy calls the secret store for its Wispr sign-in once it takes
  weir's next revision.
