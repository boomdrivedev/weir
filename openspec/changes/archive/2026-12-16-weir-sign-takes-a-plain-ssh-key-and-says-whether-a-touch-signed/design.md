# Design

## Context

See proposal.md, Why. `weir-sign` today:

- `src/key.rs`: `TYPES`, the two security key types;
  `check_key_type(key) -> Result<(), Refusal>`, which refuses any other
  type; `Key`, `Signer`, `Keys` and `SignError`.
- `src/check.rs`: `verify(namespace, key, act, signature) -> Result<(), Refusal>`
  checks the key's type, hands a passkey's signature to `passkey::verify`,
  and reads any other with `ssh-key` 0.6.7's `SshSig`: the namespace,
  SHA-512, the key, the signature over the act, and last the
  user-presence bit, read from the five bytes of flags and counter that
  `ssh-key` keeps after a security key's signature.
- `src/passkey.rs`: `form(signature) -> Option<Form>`, which reads the
  algorithm of the signature that the envelope wraps and gives
  `Form::SecurityKey` for either of `TYPES` and `Form::Passkey` for
  `webauthn-sk-ecdsa-sha2-nistp256@openssh.com`; `passkey::verify`,
  which names `TYPES[1]` where the key it is held to is not an
  `sk-ecdsa-sha2-nistp256@openssh.com` key.
- `src/keygen.rs`: `SshKeygen`'s signer reads `<key>.pub`, refuses its
  type through `check_key_type` before any program runs, runs
  `ssh-keygen -Y sign -n <namespace> -f <key>`, and holds what the
  program wrote to `verify`.
- The tests' keys (`src/tests/soft.rs`) are made in software from a seed:
  `Made::Plain`, an `ssh-ed25519` key whose signature is a valid
  `ssh-ed25519` SSH signature, `Made::Ed25519Sk`, `Made::EcdsaSk` and
  `Made::Passkey`. A `Made::Plain` key and a `Made::Ed25519Sk` key of the
  same seed share one ed25519 point.

No crate of weir calls `weir-sign`. Its callers are tools of the family,
each pinned to a version of weir.

Claims in Boom that this design relies on. `boom query --path` gives no
claim of a file of `crates/weir-sign` alone, so these are weir's claims
and the family's that bind the files the change touches:

- `weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace@68734275cc7c`:
  the crate takes a key of type `sk-ssh-ed25519@openssh.com`,
  `sk-ecdsa-sha2-nistp256@openssh.com` or `ssh-ed25519` and refuses
  another with its type before any program runs (point 2); a security
  key's signature must carry its user-presence flag, and the check
  answers each caller whether a touch signed the act, yes for a security
  key's signature and no for a plain key's (point 4); the signer answers
  only a signature that the check takes (point 5).
- `timbers-key-store-decides-which-key-signs@3c79a1fb881d`: a plain SSH
  key signs a person's act, and each act records whether a touch signed
  it, so a gate can refuse an act that no touch signed.
- `every-approval-is-signed-with-its-approvers-passkey@8a099765a556`:
  each approval records whether a touch signed it.
- `every-tool-takes-a-passkey-and-both-security-key-types@0f4e7be756d1`:
  the passkey's form and both security key types, which the check still
  takes as it does.
- `the-wait-for-a-key-reads-the-same-on-every-page@456e5e9e7020`: the
  wait at an act says when a key signs with no touch, so a caller needs
  the answer before the key signs.
- `who-signed-is-read-from-the-key@8f5b7f6df2db`: a tool reads who signed
  from the key that signed, so the key a plain key's signature names is
  read.
- `a-person-signs-each-act-with-the-key-itself@e7f76c31c695` binds the
  cloud, where a person's signature with no presence flag breaks the
  rule. This design does not depart from it: weir's check answers that
  no touch signed a plain key's act, and the cloud's gate refuses that
  answer where its rule asks.
- `no-crate-keeps-state-or-outlives-its-call@8a23b0c8daa1`: unchanged;
  the signer's program still ends before the call returns.
- `weirs-code-names-no-tool-of-the-family-and-no-source@d9d350fb40da` and
  `a-code-comment-says-its-point-or-names-a-claim@78105795d12c`: the
  crate's docs say "a plain key" and name the claims above by name, and
  name no tool.
- `wrong-input-is-one-table-of-cases-for-each-input@6bd7d05b989d`,
  `a-rule-over-every-input-is-one-property-test@e907c4f925b9`,
  `logic-is-tested-as-units-and-few-tests-run-the-binary@85a7e3da7f26`
  and `no-credential-in-the-repository@a349a974ad13`: the refusals grow
  the one table, the property over every act and namespace takes a plain
  key, and every key is made in software when a test runs.

## Goals / Non-Goals

**Goals:**

- A caller learns from the check whether a touch signed each act it
  takes, and from the key's type whether a touch will sign before the
  key signs.
- A security key's signature never passes as a plain key's: no
  signature that a security key made with no one present is taken, under
  any key.

**Non-Goals:**

- A plain key of any type but `ssh-ed25519`: a plain
  `ecdsa-sha2-nistp256`, RSA or DSA key stays refused.
- Which key timber's key store holds for a person, and the check against
  the host's copy of the ledger: each caller finds the key, and the crate
  checks a signature against the key its caller gives.
- What a caller records or refuses with the answer. Each tool records
  the mark, and a gate refuses an act that no touch signed, in a change
  of its own.

## Decisions

### 1. A plain key is `ssh-ed25519` alone

`TYPES` holds the three types that sign a person's act, in the order
`sk-ssh-ed25519@openssh.com`, `sk-ecdsa-sha2-nistp256@openssh.com`,
`ssh-ed25519`. The crate keeps the two security key types and the plain
type as constants of its own, which `form` and `passkey::verify` read in
place of `TYPES`' indices. `Refusal::KeyType` says
`a key of type <found> does not sign a person's act; a person's act takes sk-ssh-ed25519@openssh.com, sk-ecdsa-sha2-nistp256@openssh.com or ssh-ed25519`,
and its doc and `SignError::KeyType`'s say a type that does not sign a
person's act. `SignError::KeyType` shows the same words, as it does now.

- Not taken: every type that `ssh-keygen -Y sign` signs with. Each tool
  would test each type, and the accepted decision names one plain type.

### 2. The answer is `Touch`, read from the key's type

`weir-sign` gives `Touch`, whether a touch signs with a key or signed an
act: `Touch::Yes` or `Touch::No`, each with its doc.
`check_key_type(key)` answers `Result<Touch, Refusal>`: `Touch::Yes` for
either security key type, a passkey's key among them, `Touch::No` for
`ssh-ed25519`, and `Refusal::KeyType` for any other. A caller asks it of
the signer's `public_key()` before the act is signed, for the words of
the wait.

- Not taken: a `bool`. `verify(..)? == true` reads as "verified", not as
  "a touch signed".
- Not taken: the answer read from the signature, its flags or its
  `form`. The signature's bytes are its signer's to write, and the key
  comes from the caller's copy of the ledger. Read from the signature, a
  security key's signature with its flags cut away would pass as a plain
  key's with no touch.

### 3. `verify` answers the touch, and reads the flag only of a security key

`verify` answers `Result<Touch, Refusal>`, the answer of
`check_key_type` for the key that the signature is held to. Its checks
keep their order: the key's type, a passkey's form where it is a
passkey's, then the namespace, SHA-512, the key, the signature over the
act, and last the user-presence flag. It reads the flag only where the
key's answer is `Touch::Yes`; an `ssh-ed25519` signature carries no flag
and no counter, and the check reads none from it. A passkey's signature,
which `passkey::verify` checks as it does now, answers `Touch::Yes`.

A plain key's signature held to a security key of the same point, or a
security key's held to a plain key, is refused as by another key: the
key that the envelope names differs from the key it is held to, whose
type is part of its key data.

- Not taken: a second function beside `verify` that answers the touch,
  with `verify` answering `()`. A caller could check with the one that
  answers nothing and record no mark; the accepted decision asks the one
  check to answer every caller.

### 4. A signature's form names a plain key's

`Form` gains `Form::Plain`, which `form` gives where the signature that
the envelope wraps is of `ssh-ed25519`. Any other algorithm, a plain
`ecdsa-sha2-nistp256` key's among them, still has no form. A caller that
shows which key signed reads the form; the touch is `verify`'s answer.

- Not taken: no form for a plain key's signature. A caller that reads
  the form before it checks would show a signature that the check takes
  as no person's.

### 5. The signer is unchanged but for the type it takes

`SshKeygen`'s signer takes an `ssh-ed25519` key through
`check_key_type`, and runs the same program with the same arguments,
input and passphrase program as for a security key. `ssh-keygen` signs
with a plain key and asks for no touch; it asks for the key's passphrase
through the caller's program where the key holds one. The signer holds
the signature to `verify` and answers it, or the refusal. `Signer::sign`
still answers the signature alone: the touch is fixed by the key before
it signs, and `check_key_type(signer.public_key())` gives it. The words
that `Signer::tell` writes are the caller's, which say that no touch is
asked for a plain key.

- Not taken: `Signer::sign` answering the touch beside the signature.
  Each `Signer`, the callers' test keys among them, would carry an
  answer that the key's type already gives.

### 6. The key a plain key's signature names

`signing_key` reads a plain key's signature through `SshSig`, as it reads
a security key's, and needs no change; a test holds it.

### 7. The tests

- `src/tests/soft.rs` gains `Made::Ecdsa`, a plain `ecdsa-sha2-nistp256`
  key from the seed through `p256`, whose signature is written as
  `ssh-keygen` writes one: the algorithm `ecdsa-sha2-nistp256`, then the
  ECDSA signature over the SHA-256 of the signed data as `mpint r` and
  `mpint s`, with no flags. It is the key of a type that is refused.
- `src/tests/check.rs`: in `each_refusal`, the case of a plain key's
  signature becomes one held to a `Made::Ecdsa` key, refused with the
  new words, and four cases of a plain key's signature join it: in
  another namespace, hashed with SHA-256, by another key and over another
  act, each with the words of a security key's refusal of the same kind.
  The property `every_act_in_every_namespace` takes `Made::Plain` and
  holds the answer for each kind of key. Three tests join them, one for
  each scenario of "The check answers whether a touch signed the act".
- `src/tests/keys.rs`: `a_key_that_is_no_security_key_or_no_key` holds a
  `Made::Ecdsa` key to the new words, and
  `the_key_a_plain_keys_signature_names` joins it.
- `src/tests/keygen.rs`: `a_plain_key_signs_as_a_security_key_does`.
- `src/tests/passkey.rs`: `the_form_of_each_signature` holds a plain
  key's to `Form::Plain` and a `Made::Ecdsa` key's to none, and
  `the_challenge_of_an_act` holds `verify`'s answer to `Touch::Yes`.

## Risks / Trade-offs

- [A plain key file signs a person's act for any program that runs as
  the person] → the check answers `Touch::No` for each such act, from
  the key's type, and a caller's gate refuses it where its rule asks a
  touch.
- [`verify`'s and `check_key_type`'s answer, `TYPES`' length and
  `Form`'s new variant break a caller that matches on them] → each
  caller takes the new version of weir in a change of its own, as it
  takes the answer. The commits that change the public items are marked
  breaking, and weir's bump makes that a minor version while its major
  version is 0.
- [A caller drops the answer, as `verify(..)?;`] → each tool's own
  change records the mark; the crate answers it with every signature it
  takes.

## Migration Plan

A caller that took `Ok(())` from `verify` takes `Ok(Touch)`, and one that
took `Ok(())` from `check_key_type` takes `Ok(Touch)`. A caller that
listed `TYPES` to a person lists three. Nothing in weir migrates.
