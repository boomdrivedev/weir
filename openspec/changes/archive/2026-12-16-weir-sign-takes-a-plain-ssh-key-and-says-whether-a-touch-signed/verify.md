# Verify: weir-sign-takes-a-plain-ssh-key-and-says-whether-a-touch-signed

The work on `change/weir-sign-takes-a-plain-ssh-key-and-says-whether-a-touch-signed`
at `c5ddc57c`, against `bolt/weir-sign-takes-a-plain-ssh-key`. The work
holds, and the change is fit to archive.

## The checks

`sluice exec bolt/weir-sign-takes-a-plain-ssh-key`, run once in the place
at `c5ddc57c`, with no command after it: **passed**, 58 tasks, their
results recorded under their keys for `c5ddc57`. The bolt requires
`#check-static` alone (`.config/sluice.toml`): each affected project's
format, lint and typecheck, and no test. This stage ran no other suite or
layer, so no test of the change ran here; the scenarios below are held by
reading the code and its tests against the spec.

## OpenSpec

- `openspec instructions apply --change weir-sign-takes-a-plain-ssh-key-and-says-whether-a-touch-signed --json`:
  state `all_done`, each of the 5 tasks (1.1, 2.1, 2.2, 3.1, 3.2) done.
- `openspec validate weir-sign-takes-a-plain-ssh-key-and-says-whether-a-touch-signed --strict`:
  `Change 'weir-sign-takes-a-plain-ssh-key-and-says-whether-a-touch-signed' is valid`.

## Requirements and scenarios

### person-signature

| Requirement | Scenario | Held by |
|---|---|---|
| Only a security key or a plain ed25519 key signs at the machine | A key that is no security key, or no key | `check_key_type` (`src/key.rs`) refuses any type but `SK_ED25519`, `SK_ECDSA` and `PLAIN`, with the words naming the found type and the three; `tests::keys::a_key_that_is_no_security_key_or_no_key` holds a `Made::Ecdsa` key, a missing and a garbled public half, and that no program ran |
| | A plain key signs as a security key does | `SshKeygen`'s signer takes `ssh-ed25519` through `check_key_type` and runs the same program, arguments and passphrase program; `tests::keygen::a_plain_key_signs_as_a_security_key_does` holds the arguments `-Y sign -n example -f <keys>/ada`, the act read whole and the signature answered |
| A signature is a person's only where it passes each check in order | Each refusal | `verify` (`src/check.rs`) keeps its order and reads the flag only where the key answers `Touch::Yes`; `tests::check::each_refusal` holds one held to a `Made::Ecdsa` key with the new words, and a plain key's in another namespace, hashed with SHA-256, by another key and over another act, each with the same words as a security key's refusal of that kind |
| | Every act in every namespace | The property `tests::check::every_act_in_every_namespace` takes `Made::Plain` beside both security key types and the passkey, holds `Touch::No` for the plain key and `Touch::Yes` for the others, and the refusals over another act and in another namespace |
| A key is named by its fingerprint and its line | The key a signature names | Unchanged; `tests::keys::the_key_a_signature_names` |
| | The key a passkey's signature names | Unchanged; `tests::check::the_key_a_passkeys_signature_names` |
| | The key a plain key's signature names | `signing_key` reads it through `SshSig`; `tests::keys::the_key_a_plain_keys_signature_names` holds the key, no comment, and `ssh-ed25519 <base64>` |
| A signature's form is the algorithm of the signature it wraps | The form of each signature | `Form::Plain`, which `form` (`src/passkey.rs`) gives for `ssh-ed25519` alone; `tests::passkey::the_form_of_each_signature` holds six cases, a `Made::Ecdsa` key's and text that is no signature as none |
| The check answers whether a touch signed the act | Whether a touch signed each signature | `verify` answers `Result<Touch, Refusal>`, the answer of `check_key_type` for the key held to; `tests::check::whether_a_touch_signed_each_signature` |
| | The answer for a key before it signs | `check_key_type` answers `Touch::Yes` for either security key type and `Touch::No` for `ssh-ed25519`; `tests::check::the_answer_for_a_key_before_it_signs` |
| | A security key's signature never passes as a plain key's | `tests::check::a_security_keys_signature_never_passes_as_a_plain_keys`, a `Made::Plain` and a `Made::Ed25519Sk` key of one seed, the point asserted equal: `NotPresent`, then `AnotherKey` both ways |

A passkey's signature answers `Touch::Yes` through `passkey::verify`
(`tests::passkey::the_challenge_of_an_act`,
`tests::check::a_signature_whose_s_is_above_half_the_curves_order`).

## Beside the tasks

- `TYPES` is `[SK_ED25519, SK_ECDSA, PLAIN]`; `form` and
  `passkey::verify` read the crate's own constants in place of its
  indices. `Touch` derives `Debug`, `Clone`, `Copy`, `PartialEq` and `Eq`
  and `lib.rs` exports it.
- The crate's words, `src/lib.rs`'s crate doc, the `description` of
  `crates/weir-sign/Cargo.toml`, the head comment of
  `crates/weir-sign/moon.yml`, the workspace `Cargo.toml`'s comment and
  the crate's line in `README.md`, say the plain key, the three
  signatures, the flag required of a security key's and a passkey's, and
  the touch answered. The `README.md` line is read by hand.
- No code, doc or test names a tool of the family; the docs name the
  claims `weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace@68734275cc7c`
  and `timbers-key-store-decides-which-key-signs@3c79a1fb881d`, both
  accepted in Boom.
- `Cargo.lock` is unchanged. Each tool that calls `weir-sign` takes the
  answer and records the touch in a change of its own.
