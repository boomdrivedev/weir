# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its spec. The design's decision numbers are in brackets.
Every command runs from the place's root, as written. `weir-sign`'s unit
tests are in `crates/weir-sign/src/tests/`, one module for each subject,
and the project `sign`'s `test-files` task runs `cargo test -p weir-sign`
with what follows `--`, so a task's filter runs its tests alone. Each new
test is named for its scenario in snake case, in the module its task
names. Every key in a test is made in software from a seed by
`src/tests/soft.rs` (`no-credential-in-the-repository`), and a test that
runs a program runs `src/tests/keygen.rs`'s stand-in for `ssh-keygen`.
Each doc comment says its point in plain words or names the claims it
rests on, by the names design.md gives
(`a-code-comment-says-its-point-or-names-a-claim`), and no code, doc or
test names a tool of the family
(`weirs-code-names-no-tool-of-the-family-and-no-source`): a doc says "a
plain key", never whose store holds it. Each commit that changes a
public item of the crate is marked breaking, as `feat(weir-sign)!:`.

## 1. A key's type answers whether a touch signs with it

- [x] 1.1 `src/key.rs` gives `TYPES`, the three types that sign a
  person's act, `sk-ssh-ed25519@openssh.com`,
  `sk-ecdsa-sha2-nistp256@openssh.com` and `ssh-ed25519` in that order,
  and keeps the two security key types and the plain type as constants
  of the crate's own, which `passkey.rs`'s `form` and `passkey::verify`
  read in place of `TYPES` and its indices, so `form` still gives a
  plain key's signature no form. It gives `Touch`, `Yes` and `No`,
  deriving `Debug`, `Clone`, `Copy`, `PartialEq` and `Eq`, with a doc on
  the type and on each variant naming
  `weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace`
  and `timbers-key-store-decides-which-key-signs`; `lib.rs` exports it.
  `check_key_type` answers `Result<Touch, Refusal>`: `Touch::Yes` for
  either security key type, `Touch::No` for `ssh-ed25519`, and
  `Refusal::KeyType` for any other type. `Refusal::KeyType`'s words are
  `a key of type <found> does not sign a person's act; a person's act takes sk-ssh-ed25519@openssh.com, sk-ecdsa-sha2-nistp256@openssh.com or ssh-ed25519`,
  and its doc, `SignError::KeyType`'s and `TYPES`' say a type that does
  not sign a person's act [1, 2]. `src/tests/soft.rs` gains
  `Made::Ecdsa`, a plain `ecdsa-sha2-nistp256` key from the seed through
  `p256`, whose public half is `KeyData::Ecdsa` and whose signature is
  written as `ssh-keygen` writes one, the algorithm
  `ecdsa-sha2-nistp256` and the ECDSA signature over the SHA-256 of the
  signed data as `mpint r` and `mpint s`, with no flags; the module's doc
  names it [7]. In `src/tests/keys.rs`,
  `a_key_that_is_no_security_key_or_no_key` holds a `Made::Ecdsa` key's
  public half in place of the plain key's, refused with
  `ecdsa-sha2-nistp256` and the new words. `src/tests/check.rs` holds
  `the_answer_for_a_key_before_it_signs`: `check_key_type` answers
  `Touch::Yes` for a `Made::Ed25519Sk`, a `Made::EcdsaSk` and a
  `Made::Passkey` key, and `Touch::No` for a `Made::Plain` key. True
  when `devenv shell -- moon run sign:test-files -- tests::keys` and
  `devenv shell -- moon run sign:test-files -- tests::check::the_answer_for_a_key_before_it_signs`
  pass.

## 2. The check takes a plain key's signature and answers the touch

- [x] 2.1 `src/check.rs`'s `verify` answers `Result<Touch, Refusal>`,
  the answer of `check_key_type` for the key the signature is held to,
  with its checks in the order they have; it reads the user-presence
  flag only where that answer is `Touch::Yes`, and reads no flag from a
  plain key's signature; a passkey's signature answers `Touch::Yes`. The
  module's doc, `USER_PRESENT`'s and `verify`'s say so [3]. In
  `src/tests/check.rs`, `each_refusal`'s case of a plain key's signature
  becomes "one held to a key of another type", a `Made::Ecdsa` key and
  its own signature, refused with `ecdsa-sha2-nistp256` and the new
  words, and four cases join it, a `Made::Plain` key's signature in
  another namespace, hashed with SHA-256, by another key and over
  another act, each refused as a security key's of the same kind is;
  `a_signature_whose_s_is_above_half_the_curves_order` holds both
  answers to `Ok(Touch::Yes)`; the property `every_act_in_every_namespace`
  takes `Made::Plain` and holds the answer to `Touch::No` for it and
  `Touch::Yes` for the others; and `whether_a_touch_signed_each_signature`
  and `a_security_keys_signature_never_passes_as_a_plain_keys` hold the
  scenarios of "The check answers whether a touch signed the act", the
  second with a `Made::Plain` key and a `Made::Ed25519Sk` key of one
  seed, so of one ed25519 point [7]. In `src/tests/passkey.rs`,
  `the_challenge_of_an_act` holds `verify`'s answer to `Ok(Touch::Yes)`.
  True when `devenv shell -- moon run sign:test-files -- tests::check`
  and `devenv shell -- moon run sign:test-files -- tests::passkey::the_challenge_of_an_act`
  pass.
- [x] 2.2 `Form` gains `Plain`, with its doc, which `form` gives where
  the signature that the envelope wraps is of `ssh-ed25519`; any other
  algorithm still has no form, and `form`'s doc says so [4]. In
  `src/tests/passkey.rs`, `the_form_of_each_signature` holds six cases:
  a security key's of each type, a passkey's, a `Made::Plain` key's as
  `Some(Form::Plain)`, a `Made::Ecdsa` key's as `None`, and text that is
  no SSH signature as `None`. `src/tests/keys.rs` holds
  `the_key_a_plain_keys_signature_names`: `signing_key` of a
  `Made::Plain` key's signature is that key, with no comment, and its
  `key_line` is `ssh-ed25519 <base64>` [6]. True when
  `devenv shell -- moon run sign:test-files -- tests::passkey::the_form_of_each_signature`
  and `devenv shell -- moon run sign:test-files -- tests::keys::the_key_a_plain_keys_signature_names`
  pass.

## 3. The signer signs with a plain key

- [x] 3.1 `src/tests/keygen.rs` holds
  `a_plain_key_signs_as_a_security_key_does`: a signer of the key
  `<keys>/ada`, whose public half is a `Made::Plain` key's, through the
  stand-in that writes that key's signature of the act in `example`,
  runs the program as `-Y sign -n example -f <keys>/ada`, the program
  reads the act whole, and the signer answers the signature. The docs of
  `src/keygen.rs`, `SshKeygen`, `Key`, `Signer`, `Signer::tell` and
  `Keys` say that the signer signs with a security key or a plain key,
  that a plain key asks for no touch, and that a caller learns which
  from `check_key_type` of the signer's public key [5]. True when
  `devenv shell -- moon run sign:test-files -- tests::keygen` passes.
- [ ] 3.2 The crate's words say that a person's act is signed at the
  machine with a security key or a plain `ssh-ed25519` key, that the
  check takes a security key's, a passkey's or a plain key's signature,
  the flag required of the first two, and that it answers whether a
  touch signed the act: `src/lib.rs`'s crate doc, the `description` in
  `crates/weir-sign/Cargo.toml`, the head comment of
  `crates/weir-sign/moon.yml`, the workspace `Cargo.toml`'s comment on
  `crates/weir-sign`, and the crate's line in `README.md`. True when
  `devenv shell -- moon run sign:test-files -- tests::names`,
  `devenv shell -- moon run sign:lint`,
  `devenv shell -- moon run sign:format`,
  `devenv shell -- moon run root:lint-toml`,
  `devenv shell -- moon run root:lint-yaml` and
  `devenv shell -- moon run root:format` pass, and each changed line of
  `README.md` is read by hand.
