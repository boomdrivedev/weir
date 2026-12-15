# Design

## Context

See proposal.md, Why. `weir-sign`'s check is `crates/weir-sign/src/check.rs`:
`verify(namespace, key, act, signature)` checks the key's type, then reads
the armored signature with `ssh-key` 0.6.7's `SshSig` and holds it to the
namespace, SHA-512 and the key, verifies it, and reads the user-presence
bit from the security key's flags. `signing_key(signature)` gives the key
that a signature names. The signer, `SshKeygen`, runs `ssh-keygen -Y sign`
with a security key.

`ssh-key` 0.6.7 does not read a passkey's signature. Its `Signature`
decoder reads the flags and the counter only after the two security key
algorithms. It reads `webauthn-sk-ecdsa-sha2-nistp256@openssh.com` as an
algorithm it does not know, leaves the origin, the client data and the
extensions unread, and `SshSig` refuses the signature for its trailing
bytes. That is the refusal that the spec's scenario "Each refusal" holds
today.

A passkey's key is an `sk-ecdsa-sha2-nistp256@openssh.com` key whose
application is the address the passkey is bound to
(`a-members-signing-passkey-is-registered-in-each-accounts-key-log@167e9329d9f5`).
A page asks the passkey to sign through WebAuthn and writes the result in
OpenSSH's form (`ssh-ecdsa-sk.c`, PROTOCOL.u2f): the SSH signature
envelope (PROTOCOL.sshsig) of that key, whose inner signature is:

```text
string  "webauthn-sk-ecdsa-sha2-nistp256@openssh.com"
string  ecdsa_signature        mpint r, mpint s
byte    flags
uint32  counter
string  origin
string  client_data            the clientDataJSON that the browser signed
string  extensions
```

OpenSSH checks it so (`webauthn_check_prepare_hash`). The signed data is
PROTOCOL.sshsig's: `SSHSIG`, the namespace, the reserved string, the hash
algorithm and the act's hash. The client data begins with
`{"type":"webauthn.get","challenge":"<base64url of the signed data, no padding>","origin":"<origin>"`.
The origin holds no `"`. The attested data bit of the flags, `0x40`, is
unset. The extension data bit, `0x80`, is set exactly where `extensions`
is not empty. The ECDSA signature is over the SHA-256 of
`SHA-256(application) ‖ flags ‖ counter ‖ extensions ‖ SHA-256(client_data)`.
`ssh-keygen -Y verify` requires the user-presence bit, `0x01`.

Boom's judge already checks this form in its own code, in the namespace
`boom` (Boom main, `crates/judge/src/sign.rs`, from Boom's change
`booms-judge-takes-a-passkeys-signature`), and calls `weir-sign` for a
security key's signature. Its tests hold its reading to OpenSSH's own
with one test that runs `ssh-keygen -Y verify`.

Claims in Boom that this design relies on. `boom query --path` gives no
claim of a file of `crates/weir-sign` alone, so these are weir's claims
that bind the files that the change touches:

- `every-tool-takes-a-passkey-and-both-security-key-types@0f4e7be756d1`:
  the passkey's form and both security key types.
- `a-person-signs-each-act-with-the-key-itself@e7f76c31c695`: a person's
  signature carries the presence flag, a passkey's as a security key's.
- `weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace@558a3b620d99`:
  the caller's namespace, the check in the crate's own code, the signer
  at the machine through `ssh-keygen`. This design departs from it; see
  decision 6.
- `a-members-signing-passkey-is-registered-in-each-accounts-key-log@167e9329d9f5`:
  a passkey is bound to its address, which is its key's application.
- `no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1`: the check
  keeps no state and runs no program.
- `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da` and
  `weirs-test-code-names-no-tool-either@eefaa714b65f`: no code, doc or
  test of the crate names a tool; the tests' namespaces stay `example`
  and `other`, and the passkey's address is `drive.example`.
- `public-design-names-no-client@511893be3f0a`: the tests' addresses are
  `example` addresses.
- `no-credential-in-the-repository@a349a974ad13`: the tests' passkey is
  made from a seed when its test runs.
- `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`: the
  refusals of a signature, of either form, are one table, `each_refusal`.
- `a-rule-over-every-input-is-one-property-test@e907c4f925b9`: the check
  over every act and namespace is one property test over the three forms.
- `logic-is-tested-as-units-and-few-tests-run-the-binary@0846785784c9`:
  the check is proved by the crate's unit tests, which run no OpenSSH.
- `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`: each doc
  comment says its point or names a claim.
- `a-tools-dependencies-leave-its-license-free@76620f367e51`: the crate's
  new dependencies are crates that the lock already holds.

## Goals / Non-Goals

**Goals:**

- `verify` takes a passkey's signature that `ssh-keygen -Y verify -n
  <namespace>` takes, by the key that it is held to, with the
  user-presence flag, in the namespace that its caller gives.
- One reader of the passkey's form in the family, which Boom's judge
  can call in place of its own, with the same words.

**Non-Goals:**

- Signing with a passkey. A passkey signs in a page, through WebAuthn,
  and no program at the machine reaches it. `SshKeygen` signs with a
  security key, as today.
- Making the armored signature from a WebAuthn assertion. The page that
  asks the passkey writes OpenSSH's form; the crate gives it the
  challenge to ask over.
- A check of the client data's origin against the key's application.
  OpenSSH makes none: the application's hash is in the signed data, and
  the browser lets only a page at that address ask the passkey.
- The signature counter and the user-verification flag. `ssh-keygen -Y
  verify` reads neither by default, and the claims require the
  presence flag alone.
- A passkey's attestation. The check proves that the key it is held to
  signed, as it does for a security key.

## Decisions

### 1. The crate reads a passkey's signature in its own code

A new module, `src/passkey.rs`, reads the armored signature, its
envelope and the passkey's inner signature with a reader of SSH's wire
strings (RFC 4251: a byte, a `uint32`, a `string`), each read refused
where the bytes end first. It is Boom's reader, from
`crates/judge/src/sign.rs`, with the namespace its caller's. The envelope
is read whole: bytes after its last field, after the inner signature's
last field, or after the ECDSA signature's `s`, are refused. An envelope
of a version other than 1, or with an empty namespace, is refused, as
`ssh-key` refuses them in a security key's.

`verify` checks the key's type first, as today. It then reads the form of
the signature (decision 4). A passkey's goes through `src/passkey.rs`.
Every other text goes through `ssh-key`, as today, so a security key's
signature, a plain key's, and text that is no SSH signature keep their
refusals and their words.

Alternatives considered:

- Upgrading `ssh-key`: no release of it reads the webauthn form.
- Patching or forking `ssh-key`: a fork that weir keeps for one decoder,
  and a second source of a crate that `Cargo.lock` already holds.
- Running `ssh-keygen -Y verify`: the check runs in the crate's own
  code, with no OpenSSH, and Boom's judge calls it as WebAssembly, where
  no program runs.
- Leaving the check in Boom: each other tool that takes a passkey would
  keep a copy, and the family keeps one owner for one thing.

### 2. The checks of a passkey's signature, in order

`verify` refuses a passkey's signature at the first check that fails:

| check | `Refusal` | words |
|---|---|---|
| the key is of a security key's type | `KeyType` | as today |
| the envelope and the inner signature are read whole | `NotSsh` | `its signature is not an SSH signature: <why>` |
| the namespace is the caller's | `Namespace` | as today |
| the hash is `sha512` | `Hash` | as today |
| the envelope's key is the key it is held to | `AnotherKey` | as today |
| the attested data bit is unset | `AttestedData` | `its passkey's flags say attested data, which a passkey's signature never holds` |
| the extension data bit is set exactly where `extensions` is not empty | `Extensions` | `its passkey's flags and its extensions disagree` |
| the origin holds no `"` | `Origin` | `its passkey's origin holds a quote` |
| the client data begins with `webauthn.get`, the challenge of the act in the caller's namespace, and the origin | `ClientData` | `its passkey's client data does not name webauthn.get, the challenge of its signed part and its origin` |
| the ECDSA signature verifies | `DoesNotVerify` | `its signature does not verify: <why>` |
| the user-presence bit is set | `NotPresent` | as today |

The four new variants of `Refusal` sit between `AnotherKey` and
`DoesNotVerify`, so the enum keeps one variant for each check in the
order `verify` makes them. Their words are Boom's, so Boom keeps its
words when it calls the crate. A passkey's signature over another act
fails at `ClientData`, since its challenge is of the act it was made
over; a security key's fails at `DoesNotVerify`, as today.

The ECDSA check takes `p256`'s `VerifyingKey` from the key's point, and
verifies the message above with `p256`'s `Verifier`, which hashes it with
SHA-256. An `mpint` of `r` or `s` is refused where it is negative or
longer than 32 bytes, as `DoesNotVerify`. `p256` verifies an `s` above
half the curve's order, as OpenSSL does under OpenSSH, so a browser's
signature verifies whichever `s` its authenticator gave. A passkey's
signature held to an `sk-ssh-ed25519@openssh.com` key whose envelope names
that key is refused as `DoesNotVerify`, naming the type a passkey's key
has.

### 3. The challenge

`signed_data(namespace, act)` gives the data that a passkey signs, whose
base64url with no padding is its client data's challenge: `SshSig::signed_data`
with SHA-512. It answers none for an empty namespace, which
PROTOCOL.sshsig does not allow. The check builds the challenge it holds
the client data to with the same function, so a page that asks over
`signed_data` makes a signature that the check takes.

### 4. The form of a signature

`Form` is `SecurityKey` or `Passkey`. `form(signature)` reads the
envelope's inner signature's algorithm with the reader of decision 1,
without reading the envelope whole: `Passkey` for
`webauthn-sk-ecdsa-sha2-nistp256@openssh.com`, `SecurityKey` for the two
security key algorithms, and none for any other algorithm or for text
that is no SSH signature. `PASSKEY` is that algorithm's name, beside
`TYPES`. A caller shows a person which key signed, as `(passkey)`, from
it. `signing_key(signature)` gives the envelope's key for a passkey's
signature, with no comment, and calls `ssh-key` for every other, as
today.

### 5. The public items

Every public item keeps its signature. The crate adds `Form`, `form`,
`signed_data` and `PASSKEY`, and `Refusal` gains its four variants.
`TYPES` stays the two key types, since a passkey's key is of the second.
`Refusal::KeyType`'s words stay as they are: they name the two key
types, which a passkey's key is among. The crate's doc and `TYPES`' doc
say that a person's key is a security key or a passkey, of those two
types, and `Cargo.toml`'s description says the check takes either form.

`p256` (its `ecdsa` feature, `=0.13.2`, the release `ssh-key`'s `p256`
feature brings), `sha2` and `base64` move from `[dev-dependencies]` to
`[dependencies]`, each from `[workspace.dependencies]`. `Cargo.lock`
lists a package's dev-dependencies with its dependencies, so it does not
change.

### 6. The departure from the crate's decision

`weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace@558a3b620d99`
says the crate takes a security key alone, and that it refuses a
passkey's signature as no SSH signature. This design keeps the signer to
a security key at the machine, and has the check take a passkey's
signature too, because
`every-tool-takes-a-passkey-and-both-security-key-types@0f4e7be756d1`,
accepted later, has every tool take it. The decision takes a new
version from this design: the check takes a security key's signature
and a passkey's in OpenSSH's webauthn form, in the caller's namespace,
and the signer signs with a security key through `ssh-keygen`.

### 7. The tests

`src/tests/soft.rs` gains `Made::Passkey`: an
`sk-ecdsa-sha2-nistp256@openssh.com` key made from a seed, whose
application is `drive.example`, signing as a browser's passkey does. Its
signature is written byte by byte in the form of the Context: the client
data
`{"type":"webauthn.get","challenge":"<signed_data>","origin":"https://drive.example","crossOrigin":false}`,
the origin `https://drive.example`, no extensions, the flags that the
test sets, user present by default. A test can change each part that a
refusal needs: the client data's type, the act its challenge is of, its
origin, the origin field, the extensions, the flags, bytes after the
last field, text added to the client data after it is signed, and `s`
written as the curve's order less `s`. `src/tests/check.rs`'s fake
`webauthn` helper goes, with its case.

## Risks / Trade-offs

- [The crate's reading of the webauthn form drifts from OpenSSH's] →
  It is Boom's reading, which Boom's test holds to `ssh-keygen -Y
  verify`. Once Boom's judge calls the crate, that test runs over this
  check. weir's own tests run no OpenSSH.
- [Two readers of an SSH signature in one crate] → The crate's own
  reader reads the webauthn form alone, and `ssh-key` reads every other.
  When a release of `ssh-key` reads the form, the crate's reader goes.
- [A caller that matches every `Refusal` variant fails to build at its
  next pin of weir] → The family's callers pin weir by revision and show
  a refusal by its words.

## Migration Plan

None in weir. Boom's judge moves its passkey check onto the crate in a
change of Boom's, keeping its words. Rollway, sluice's approval check
and timber take a passkey's signature through the crate in changes of
their own.
