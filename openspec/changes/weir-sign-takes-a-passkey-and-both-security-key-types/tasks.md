# Tasks

One agent works these in order, after reading this change: its proposal,
its design and its specs. `weir-sign`'s unit tests are in
`crates/weir-sign/src/tests/`, one module for each source module, each
declared in `src/tests/mod.rs`. Their keys, the passkey among them, are
made in software from seeds when each test runs, in `src/tests/soft.rs`
(`no-credential-in-the-repository`), and each signature is written byte
by byte as OpenSSH writes it, with no call to the code under test. No
test runs `ssh-keygen` or touches a real key. Each test is named for its
scenario in snake case. The project's `test-files` task runs `cargo test
-p weir-sign` with what follows `--`. Each doc comment says its point or
names the claims it rests on, by the names design.md gives. No code,
doc, test or fixture names a tool of the family: the tests' namespaces
are `example` and `other`, and the passkey's address is `drive.example`.

## 1. The crate's dependencies

- [ ] 1.1 `crates/weir-sign/Cargo.toml` takes `p256`, `sha2` and `base64` under `[dependencies]` from `[workspace.dependencies]`, out of `[dev-dependencies]`, each with a comment that says what the check uses it for, and its `description` says that the check takes a security key's signature or a passkey's in OpenSSH's webauthn form (design 5). The comments above `ssh-key` and `p256` in the root `Cargo.toml` say that weir-sign verifies a passkey's signature with `p256`. `Cargo.lock` does not change. True when `devenv shell -- moon run sign:typecheck` passes.

## 2. A passkey's signature

- [ ] 2.1 `src/tests/soft.rs` gains `Made::Passkey`, a key that signs as a browser's passkey does, with each part a refusal needs set by the test (design 7). A new `src/passkey.rs` gives the reader of SSH's wire strings and of a passkey's signature (design 1), `Form`, `form`, `PASSKEY` and `signed_data` (designs 3 and 4), each exported from `src/lib.rs` with its doc. `src/tests/passkey.rs` holds `the_form_of_each_signature`, over the cases of the spec's scenario "The form of each signature". True when `devenv shell -- moon run sign:test-files -- tests::passkey::the_form_of_each_signature` passes.
- [ ] 2.2 `verify` sends a passkey's signature through `src/passkey.rs`'s checks, in design 2's order, and every other text through `ssh-key` as today. `Refusal` gains `AttestedData`, `Extensions`, `Origin` and `ClientData` between `AnotherKey` and `DoesNotVerify`, with design 2's words. `src/tests/check.rs` drops its `webauthn` helper and its case, and `each_refusal` holds a case for each refusal of the spec's scenarios "Each refusal" and "Each refusal of a passkey's signature", each comparing the `Refusal` and its words. True when `devenv shell -- moon run sign:test-files -- tests::check::each_refusal` passes.
- [ ] 2.3 The proptest `every_act_in_every_namespace` runs over `Made::Ed25519Sk`, `Made::EcdsaSk` and `Made::Passkey`: each signature is taken over its act in its namespace, refused over another act, as `DoesNotVerify` for a security key's and as `ClientData` for a passkey's, and refused in another namespace as `Namespace`. True when `devenv shell -- moon run sign:test-files -- tests::check::every_act_in_every_namespace` passes.
- [ ] 2.4 `src/tests/check.rs` holds `a_signature_whose_s_is_above_half_the_curves_order`: a passkey's signature of an act, and the same signature with its `s` written as the curve's order less `s`, are each taken over that act. True when `devenv shell -- moon run sign:test-files -- tests::check::a_signature_whose_s_is_above_half_the_curves_order` passes.
- [ ] 2.5 `src/tests/passkey.rs` holds `the_challenge_of_an_act`: `signed_data` of an act in `example` is the signed data that `ssh-key`'s `SshSig::signed_data` gives for it with SHA-512, it answers none for an empty namespace, and a passkey's signature whose client data names its base64url as the challenge is taken over that act in `example`. True when `devenv shell -- moon run sign:test-files -- tests::passkey::the_challenge_of_an_act` passes.
- [ ] 2.6 `signing_key` gives the key that a passkey's signature names, with no comment, and none for text that is no SSH signature (design 4). `src/tests/check.rs` holds `the_key_a_passkeys_signature_names`. True when `devenv shell -- moon run sign:test-files -- tests::check::the_key_a_passkeys_signature_names` passes.

## 3. The crate's words

- [ ] 3.1 `src/lib.rs`'s crate doc says that a person's key is a security key or a passkey, that the signer signs at the machine with a security key, and that `verify` takes a security key's signature or a passkey's in OpenSSH's webauthn form, naming `every-tool-takes-a-passkey-and-both-security-key-types` and `weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace`. `TYPES`' doc says that a passkey's key is of the second type, and `Refusal`'s doc keeps one variant for each check in `verify`'s order. True when `devenv shell -- moon run sign:lint` passes.
- [ ] 3.2 No file of the crate names a tool of the family, the new modules and their tests among them. True when `devenv shell -- moon run sign:test-files -- tests::names::the_code_names_no_tool_of_the_family` passes.
