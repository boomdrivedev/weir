# Verify

The work on `change/weir-sign-takes-a-passkey-and-both-security-key-types`
at 37fd95d1 matches this change. The branch was cut from
`bolt/weir-takes-every-kind-of-a-persons-key` at 966eb7f1. A test that
passes meets each requirement and each scenario of the delta. Every task
is ticked, and every check that the tasks name passes. The change is
archived with this report.

## Checks

- `sluice exec bolt/weir-takes-every-kind-of-a-persons-key`, run once at
  37fd95d1 with no command: 54 tasks completed, all passed. These are
  the `check-static` checks of the projects that the head affects:
  format, lint and typecheck. `sign:typecheck` (task 1.1) and
  `sign:lint` (task 3.1) are among them. sluice recorded the 54 results
  under their keys for 37fd95d.
- `devenv shell -- moon run sign:test-files`: 14 tests passed and none
  failed. Seven of them are the tests that tasks 2.1 to 3.2 name:
  `tests::passkey::the_form_of_each_signature`,
  `tests::check::each_refusal`,
  `tests::check::every_act_in_every_namespace`,
  `tests::check::a_signature_whose_s_is_above_half_the_curves_order`,
  `tests::passkey::the_challenge_of_an_act`,
  `tests::check::the_key_a_passkeys_signature_names` and
  `tests::names::the_code_names_no_tool_of_the_family`. The scenarios
  that the change keeps are tested by `tests::keys::the_key_a_signature_names`
  and the `tests::keygen` tests, and these pass too.
- `openspec validate weir-sign-takes-a-passkey-and-both-security-key-types --strict`:
  valid.
- `openspec instructions apply --change weir-sign-takes-a-passkey-and-both-security-key-types --json`:
  state `all_done`. All 9 tasks are ticked.

## Tasks

- 1.1: `p256`, `sha2` and `base64` are now in `[dependencies]`, from
  `[workspace.dependencies]`, and each has a comment. The `description`
  and the root `Cargo.toml` comments say that the check takes a
  passkey's signature and verifies it with `p256`. `Cargo.lock` is the
  same as at 966eb7f1.
- 2.1: `Made::Passkey` and `Assertion` in `src/tests/soft.rs` write a
  passkey's signature byte by byte. They do not call the code under
  test. A test can set each part that a refusal needs. `src/passkey.rs`
  holds the wire reader, `Form`, `form`, `PASSKEY` and `signed_data`.
  `src/lib.rs` exports each of them.
- 2.2: `verify` sends a signature of `Form::Passkey` to
  `passkey::verify`, and sends every other text to `ssh-key` as before.
  `Refusal` has the four new variants between `AnotherKey` and
  `DoesNotVerify`, with the words of design 2. The old `webauthn`
  helper and its case are gone. `each_refusal` compares both the
  `Refusal` and its words for each case.
- 2.3, 2.4, 2.5 and 2.6: the tests exist as the tasks name them, and
  they pass.
- 3.1: the crate doc, `TYPES`' doc and `Refusal`'s order say what the
  task asks for. They name both claims.
- 3.2: `names.rs` also reads `src/passkey.rs` and
  `src/tests/passkey.rs`. The tests use the namespaces `example` and
  `other` and the address `drive.example`.

## Specs

### person-signature

- *Only a key of a security key's type signs at the machine* (renamed):
  the body and its scenario do not change.
  `tests::keys::a_key_that_is_no_security_key_or_no_key` passes.
- *A signature is a person's only where it passes each check in order*:
  - *Each refusal*: the first seven cases of `each_refusal` are the
    security-key refusals that the scenario lists, and each one has its
    words. The base had a case for a passkey's signature as no SSH
    signature. The scenario removes that case, and the test removes it
    too.
  - *Every act in every namespace*: `every_act_in_every_namespace` runs
    over `Ed25519Sk`, `EcdsaSk` and `Passkey`. Each signature verifies
    over its act and namespace. Over another act, it is refused as
    `DoesNotVerify` for a security key and as `ClientData` for a
    passkey. In another namespace, it is refused as `Namespace`.
- *A key is named by its fingerprint and its line*:
  - *The key a signature names*: `tests::keys::the_key_a_signature_names`
    passes.
  - *The key a passkey's signature names*:
    `the_key_a_passkeys_signature_names` checks that the passkey's key
    is named with an empty comment, and that `"a signature\n"` names no
    key.
- *A passkey's signature passes OpenSSH's checks of its form* (added):
  - *Each refusal of a passkey's signature*: `each_refusal` has a case
    for each kind that the scenario lists. These are trailing bytes,
    another namespace, SHA-256, another key, attested data, an
    extension flag with no extensions, a quote in the origin, three
    client-data cases (another type, another act's challenge, another
    origin), client data changed after signing, and no one present.
    `each_refusal` also has two more cases: extensions with no flag,
    and a key of the other type that the envelope names. The four new
    checks each have their own words. Every other passkey refusal has
    the words of the security-key refusal of the same kind.
  - *A signature whose s is above half the curve's order*:
    `a_signature_whose_s_is_above_half_the_curves_order` verifies the
    low-s signature and the order-less-s signature. The two differ.
- *A signature's form is the algorithm of the signature it wraps*
  (added): `the_form_of_each_signature` covers five cases: each
  security-key type, a passkey, a plain key and text that is no SSH
  signature.
- *A passkey signs the act's signed data as its challenge* (added):
  `the_challenge_of_an_act` checks three things. `signed_data` is equal
  to `SshSig::signed_data` with SHA-512. It gives `None` for an empty
  namespace. A passkey's signature over that challenge verifies.

## The code

`src/passkey.rs` checks a passkey's signature in the same way as
OpenSSH's `ssh_ecdsa_sk_verify` and `webauthn_check_prepare_hash`:

- The envelope, the inner signature and the ECDSA signature are read
  whole.
- An origin that holds a NUL is refused, as `sshbuf_get_cstring` refuses
  it.
- The attested data bit and the agreement of the extension bit with the
  extensions are checked as OpenSSH checks them.
- The client data must begin with the type, the base64url challenge of
  the signed data and the origin, as a prefix.
- The ECDSA signature is verified over SHA-256 of the application's
  hash, the flags, the counter, the raw extensions and the client data's
  hash.
- An `mpint` that is negative or longer than 32 bytes is refused.

OpenSSH checks the quote in the origin before the flags. The crate
checks the flags first, in the order that the spec and design 2 give.
Both refuse the same signatures. Only the refusal that a signature with
two faults gets is different.

## Not part of this change

- Design 6 says that the change departs from
  `weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace@558a3b620d99`,
  and that the decision takes a new version from this design. At entry
  4687 of Boom's log, that version is still the newest. Its Consequences
  still say: "The crate refuses it as no SSH signature." No new version
  is proposed. No task of the change asks for one, so this does not
  stop the archive. Someone must propose the new version before Boom
  and the crate agree.
- `openspec/specs/person-signature/spec.md` keeps its Purpose: "with
  their security key, and the check of that signature". The archive
  does not change a Purpose, and no requirement depends on it.
