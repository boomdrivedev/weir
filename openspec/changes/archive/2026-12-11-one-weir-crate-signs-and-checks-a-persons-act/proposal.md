# Proposal

## Why

Two tools of the family sign a person's act at the machine with the
person's security key, and check that signature, each in its own code:
Boom in `crates/boom/src/sign.rs` and `crates/judge/src/sign.rs`, in the
namespace `boom`
(`a-persons-act-in-boom-is-an-ssh-signature-by-a-security-key@29dbbf10f2cc`),
and Rollway, whose design takes the same signature in the namespace
`rollway`
(`a-members-answer-in-rollway-is-signed-on-the-host-by-their-security-key@45cb6e650d68`,
proposed). That design names the cost: "Rollway and Boom each hold the
code that makes and checks a person's signature, in two namespaces."
Where two tools do one thing, the family keeps one owner that the others
call.

## What Changes

- A new crate, `weir-sign`, signs a person's act at the machine and
  checks that signature, in the namespace its caller gives.
- It signs by running `ssh-keygen -Y sign -n <namespace> -f <key>`, the
  act on standard input, with the passphrase program its caller names as
  `SSH_ASKPASS` and `SSH_ASKPASS_REQUIRE=force`. It takes a security key
  alone, `sk-ssh-ed25519@openssh.com` or
  `sk-ecdsa-sha2-nistp256@openssh.com`, and refuses any other key before
  the program runs. The program's standard error reaches the person as it
  writes it, so they see the key ask for its touch.
- It checks a signature in its own code: an armored SSH signature in the
  caller's namespace, hashed with SHA-512, by the key it is held to, which
  verifies over the act and has its user-presence flag set. Each refusal
  says why, in that order.
- The signer answers only a signature that the check takes.
- It names a key by its fingerprint and its OpenSSH line, and reads the
  key that a signature names.
- The crate joins the workspace and is the moon project `sign`.

## Capabilities

### New Capabilities

- `person-signature`: a person's act signed at the machine by
  `ssh-keygen` with their security key, and the check of that signature
  in the caller's namespace.

### Modified Capabilities

None.

## Impact

- `crates/weir-sign`: a new crate, its moon project and its unit tests.
- `Cargo.toml` and `Cargo.lock`: the member, and `ssh-key` 0.6.7 with its
  `ed25519` and `p256` features; `.moon/workspace.yml`: the project
  `sign`; `README.md`: the crate's line.
- No tool changes here. Boom and Rollway move onto the crate in changes
  of their own.
