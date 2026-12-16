# Proposal

## Why

Every page and command signs a person's act with a key that timber's key
store holds for the person, a plain SSH key among them
(`timbers-key-store-decides-which-key-signs@3c79a1fb881d`), and each act
records whether a touch signed it, so a gate can refuse an act that no
touch signed (`every-approval-is-signed-with-its-approvers-passkey@8a099765a556`).
`weir-sign`, the one crate that signs and checks a person's act for the
family, takes a security key or a passkey alone, and refuses a plain
`ssh-ed25519` key before any program runs. Its check answers only
whether a signature is taken. The accepted
`weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace@68734275cc7c`
asks it to take a plain `ssh-ed25519` key and to answer each caller
whether a touch signed the act.

## What Changes

- `weir-sign` signs a person's act with an `ssh-ed25519` key as it does
  with a security key: it reads the key's public half, runs
  `ssh-keygen -Y sign` with the caller's namespace and passphrase
  program, and answers only a signature that its check takes. A key of
  any other type, a plain `ecdsa-sha2-nistp256` key among them, is still
  refused before any program runs, now naming the three types.
- The check takes a plain key's signature, which carries no user-presence
  flag, after the same checks in the same order: the namespace, SHA-512,
  the key and the signature over the act. A security key's or a
  passkey's signature must still carry the flag.
- **BREAKING** The check answers whether a touch signed the act: yes for
  a security key's or a passkey's signature, no for a plain key's. The
  answer comes from the type of the key the signature is held to, never
  from the signature. `verify` answers it in place of `()`, and the check
  of a key's type answers it for a key before it signs, so a page can say
  that the key signs with no touch.
- **BREAKING** `TYPES` holds the three types that sign a person's act.
  The form of a signature gains a plain key's, for `ssh-ed25519`. The
  key that a plain key's signature names is read, as a security key's
  is.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `person-signature`: the signer and the check take a plain `ssh-ed25519`
  key, the check answers whether a touch signed the act, a signature's
  form names a plain key's, and the key that a plain key's signature
  names is read.

## Impact

- `crates/weir-sign`: `src/key.rs`, `src/check.rs`, `src/keygen.rs`,
  `src/passkey.rs` and `src/lib.rs`; the tests in `src/tests/`, whose
  keys gain a plain `ecdsa-sha2-nistp256` key made in software, as the
  key of a type that is refused.
- The crate's `description` in its `Cargo.toml`, the workspace
  `Cargo.toml`'s comment on `crates/weir-sign`, and the crate's line in
  `README.md`.
- No dependency changes, and `Cargo.lock` is unchanged.
- weir's own crates do not call `weir-sign`. Each tool that does, Boom,
  Rollway, sluice's approval check and timber, takes the answer and
  records whether a touch signed each act in a change of its own.
