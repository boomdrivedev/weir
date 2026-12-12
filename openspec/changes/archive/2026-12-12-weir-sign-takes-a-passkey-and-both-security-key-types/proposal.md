# Proposal

## Why

Every tool takes a person's signature by a passkey or by a security key
of either type, so one key works in every tool
(`every-tool-takes-a-passkey-and-both-security-key-types@0f4e7be756d1`),
and a person signs each act with that key itself, with the presence flag
(`a-person-signs-each-act-with-the-key-itself@e7f76c31c695`). `weir-sign`,
the one crate that checks a person's signature for the family
(`weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace@558a3b620d99`),
takes a security key's signature alone. It refuses a passkey's signature,
in OpenSSH's form `webauthn-sk-ecdsa-sha2-nistp256@openssh.com`, as no
SSH signature, because `ssh-key` 0.6.7 does not read that form. So Boom
checks a passkey's signature in its own code, in the namespace `boom`,
and each other tool that takes a passkey would need a copy of its own.

## What Changes

- `weir-sign`'s check takes a passkey's signature in OpenSSH's webauthn
  form, in the namespace its caller gives: it reads the envelope and the
  passkey's signature in its own code, checks them as OpenSSH's
  `ssh-keygen -Y verify` does, and requires the user-presence flag, as it
  does for a security key.
- Four new refusals, one for each check of a passkey's own form: its
  flags say attested data, its extension flag and its extensions
  disagree, its origin holds a quote, or its client data does not name
  `webauthn.get`, the challenge of the act and its origin.
- The crate gives the form of a signature, a passkey's or a security
  key's, and the data that a passkey signs as its challenge for an act
  in a namespace.
- The key that a passkey's signature names is read, as a security key's
  is.
- The signer at the machine is unchanged: `ssh-keygen` signs with a
  security key. A passkey signs in a page, which writes OpenSSH's form,
  and the crate checks it.
- `p256`, `sha2` and `base64` move from the crate's dev-dependencies to
  its dependencies.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `person-signature`: the check takes a passkey's signature in OpenSSH's
  webauthn form with its own checks and words; the crate gives a
  signature's form, a passkey's challenge, and the key that a passkey's
  signature names; the signer's requirement on key types is named for
  what it holds.

## Impact

- `crates/weir-sign`: `src/check.rs`, `src/key.rs`, `src/lib.rs` and a
  new `src/passkey.rs`; the tests in `src/tests/`, whose keys gain a
  passkey made in software.
- `crates/weir-sign/Cargo.toml`: `p256`, `sha2` and `base64` as
  dependencies, from `[workspace.dependencies]`; `Cargo.lock` gains no
  new package.
- Every public item keeps its signature, and `Refusal` gains four
  variants.
- No tool changes here. Boom's judge moves its passkey check onto the
  crate, and Rollway, sluice's approval check and timber take a
  passkey's signature through it, each in a change of its own.
