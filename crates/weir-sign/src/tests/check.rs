//! The check of a person's signature in its caller's namespace: one table
//! of its refusals, and one property over every act and namespace
//! (weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace,
//! wrong-input-is-one-table-of-cases-for-each-input,
//! a-rule-over-every-input-is-one-property-test).

use proptest::prelude::*;
use ssh_key::HashAlg;

use super::soft::{envelope, put_string, Made, SoftKey, ABSENT};
use crate::{verify, PublicKey, Refusal};

const ACT: &[u8] = br#"{"act":"accepted","version":"0123456789ab"}"#;

/// A passkey's signature in OpenSSH's webauthn form, which the browser
/// makes: `ssh-key` reads no signature of its algorithm, which holds
/// fields after its signature.
fn webauthn(key: &PublicKey) -> String {
    let mut inner = Vec::new();
    put_string(&mut inner, b"webauthn-sk-ecdsa-sha2-nistp256@openssh.com");
    put_string(&mut inner, &[0; 8]);
    inner.push(0x01);
    inner.extend_from_slice(&1u32.to_be_bytes());
    put_string(&mut inner, b"https://drive.example");
    put_string(&mut inner, b"{}");
    put_string(&mut inner, b"");
    envelope(key, "example", HashAlg::Sha512, &inner)
}

#[test]
fn each_refusal() {
    let ada = SoftKey::new(Made::Ed25519Sk, 1);
    let bo = SoftKey::new(Made::EcdsaSk, 2);
    let plain = SoftKey::new(Made::Plain, 3);
    // Each case: what it is, the key it is held to, its signature, and the
    // refusal with its words, in the order that the check makes them.
    let cases: [(&str, PublicKey, String, Refusal, &str); 8] = [
        (
            "a plain key's",
            plain.public_key(),
            plain.sign("example", ACT),
            Refusal::KeyType {
                found: "ssh-ed25519".to_owned(),
            },
            "a key of type ssh-ed25519 signs without showing its person present; a person's act takes sk-ssh-ed25519@openssh.com or sk-ecdsa-sha2-nistp256@openssh.com",
        ),
        (
            "text that is no SSH signature",
            ada.public_key(),
            "a signature\n".to_owned(),
            Refusal::NotSsh {
                why: "PEM preamble contains invalid data (NUL byte)".to_owned(),
            },
            "its signature is not an SSH signature: PEM preamble contains invalid data (NUL byte)",
        ),
        (
            "a passkey's, in OpenSSH's webauthn form",
            bo.public_key(),
            webauthn(&bo.public_key()),
            Refusal::NotSsh {
                why: "unexpected trailing data at end of message (40 bytes)".to_owned(),
            },
            "its signature is not an SSH signature: unexpected trailing data at end of message (40 bytes)",
        ),
        (
            "one in another namespace",
            ada.public_key(),
            ada.sign("other", ACT),
            Refusal::Namespace {
                found: "other".to_owned(),
                asked: "example".to_owned(),
            },
            "its signature is in the namespace other, not example",
        ),
        (
            "one hashed with SHA-256",
            ada.public_key(),
            ada.sign_hashed("example", HashAlg::Sha256, ACT),
            Refusal::Hash {
                found: "sha256".to_owned(),
            },
            "its signature hashes with sha256, not sha512",
        ),
        (
            "one by another key",
            SoftKey::new(Made::EcdsaSk, 4).public_key(),
            bo.sign("example", ACT),
            Refusal::AnotherKey,
            "its signature is by another key",
        ),
        (
            "one over another act",
            bo.public_key(),
            bo.sign("example", b"another act"),
            Refusal::DoesNotVerify {
                why: "cryptographic error".to_owned(),
            },
            "its signature does not verify: cryptographic error",
        ),
        (
            "one made with no one present",
            ada.public_key(),
            ada.with_flags(ABSENT).sign("example", ACT),
            Refusal::NotPresent,
            "the signature does not show its person present: its user-presence flag is unset",
        ),
    ];
    for (case, key, signature, refusal, words) in cases {
        let answer = verify("example", &key, ACT, &signature);
        assert_eq!(answer, Err(refusal), "{case}");
        assert_eq!(answer.unwrap_err().to_string(), words, "{case}");
    }
}

proptest! {
    #[test]
    fn every_act_in_every_namespace(
        made in prop_oneof![Just(Made::Ed25519Sk), Just(Made::EcdsaSk)],
        seed in 1u8..=254,
        act in proptest::collection::vec(any::<u8>(), 0..256),
        other_act in proptest::collection::vec(any::<u8>(), 0..256),
        namespace in "[a-z][a-z0-9@._-]{0,24}",
        other_namespace in "[a-z][a-z0-9@._-]{0,24}",
    ) {
        prop_assume!(act != other_act && namespace != other_namespace);
        let key = SoftKey::new(made, seed);
        let signature = key.sign(&namespace, &act);
        prop_assert_eq!(verify(&namespace, &key.public_key(), &act, &signature), Ok(()));
        prop_assert!(
            matches!(
                verify(&namespace, &key.public_key(), &other_act, &signature),
                Err(Refusal::DoesNotVerify { .. })
            ),
            "taken over another act"
        );
        prop_assert_eq!(
            verify(&other_namespace, &key.public_key(), &act, &signature),
            Err(Refusal::Namespace { found: namespace.clone(), asked: other_namespace.clone() })
        );
    }
}
