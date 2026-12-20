//! The check of a person's signature in its caller's namespace: one table
//! of its refusals, one property over every act and namespace, and its
//! answer whether a touch signed the act
//! (weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace,
//! timbers-key-store-decides-which-key-signs,
//! wrong-input-is-one-table-of-cases-for-each-input,
//! a-rule-over-every-input-is-one-property-test).

use proptest::prelude::*;
use ssh_key::{HashAlg, SshSig};

use crate::soft::{Assertion, Made, SoftKey, ABSENT, PRESENT};
use crate::{check_key_type, signing_key, verify, PublicKey, Refusal, Touch};

const ACT: &[u8] = br#"{"act":"accepted","version":"0123456789ab"}"#;

#[test]
fn each_refusal() {
    let ada = SoftKey::new(Made::Ed25519Sk, 1);
    let bo = SoftKey::new(Made::EcdsaSk, 2);
    let plain = SoftKey::new(Made::Plain, 3);
    let ecdsa = SoftKey::new(Made::Ecdsa, 8);
    let cy = SoftKey::new(Made::Passkey, 5);
    let browser = Assertion::default;
    let passkey = |assertion: Assertion| cy.sign_as("example", ACT, &assertion);
    let not_its_client_data = "its passkey's client data does not name webauthn.get, the challenge of its signed part and its origin";
    // Each case: what it is, the key it is held to, its signature, and the
    // refusal with its words, in the order that the check makes them: a
    // security key's, then a plain key's, then a passkey's.
    let cases: Vec<(&str, PublicKey, String, Refusal, &str)> = vec![
        (
            "one held to a key of another type",
            ecdsa.public_key(),
            ecdsa.sign("example", ACT),
            Refusal::KeyType {
                found: "ecdsa-sha2-nistp256".to_owned(),
            },
            "a key of type ecdsa-sha2-nistp256 does not sign a person's act; a person's act takes sk-ssh-ed25519@openssh.com, sk-ecdsa-sha2-nistp256@openssh.com or ssh-ed25519",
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
        (
            "a plain key's in another namespace",
            plain.public_key(),
            plain.sign("other", ACT),
            Refusal::Namespace {
                found: "other".to_owned(),
                asked: "example".to_owned(),
            },
            "its signature is in the namespace other, not example",
        ),
        (
            "a plain key's hashed with SHA-256",
            plain.public_key(),
            plain.sign_hashed("example", HashAlg::Sha256, ACT),
            Refusal::Hash {
                found: "sha256".to_owned(),
            },
            "its signature hashes with sha256, not sha512",
        ),
        (
            "a plain key's by another key",
            SoftKey::new(Made::Plain, 9).public_key(),
            plain.sign("example", ACT),
            Refusal::AnotherKey,
            "its signature is by another key",
        ),
        (
            "a plain key's over another act",
            plain.public_key(),
            plain.sign("example", b"another act"),
            Refusal::DoesNotVerify {
                why: "cryptographic error".to_owned(),
            },
            "its signature does not verify: cryptographic error",
        ),
        (
            "a passkey's with bytes after its last field",
            cy.public_key(),
            passkey(Assertion {
                trailing: vec![0],
                ..browser()
            }),
            Refusal::NotSsh {
                why: "it holds bytes after the last field of its signature".to_owned(),
            },
            "its signature is not an SSH signature: it holds bytes after the last field of its signature",
        ),
        (
            "a passkey's in another namespace",
            cy.public_key(),
            cy.sign("other", ACT),
            Refusal::Namespace {
                found: "other".to_owned(),
                asked: "example".to_owned(),
            },
            "its signature is in the namespace other, not example",
        ),
        (
            "a passkey's hashed with SHA-256",
            cy.public_key(),
            cy.sign_hashed("example", HashAlg::Sha256, ACT),
            Refusal::Hash {
                found: "sha256".to_owned(),
            },
            "its signature hashes with sha256, not sha512",
        ),
        (
            "a passkey's by another key",
            SoftKey::new(Made::Passkey, 6).public_key(),
            cy.sign("example", ACT),
            Refusal::AnotherKey,
            "its signature is by another key",
        ),
        (
            "a passkey's whose flags say attested data",
            cy.public_key(),
            cy.with_flags(PRESENT | 0x40).sign("example", ACT),
            Refusal::AttestedData,
            "its passkey's flags say attested data, which a passkey's signature never holds",
        ),
        (
            "a passkey's whose extension flag is set with no extensions",
            cy.public_key(),
            cy.with_flags(PRESENT | 0x80).sign("example", ACT),
            Refusal::Extensions,
            "its passkey's flags and its extensions disagree",
        ),
        (
            "a passkey's with extensions and no extension flag",
            cy.public_key(),
            passkey(Assertion {
                extensions: vec![0xa0],
                ..browser()
            }),
            Refusal::Extensions,
            "its passkey's flags and its extensions disagree",
        ),
        (
            "a passkey's whose origin holds a quote",
            cy.public_key(),
            passkey(Assertion {
                origin: "https://drive.example\"".to_owned(),
                ..browser()
            }),
            Refusal::Origin,
            "its passkey's origin holds a quote",
        ),
        (
            "a passkey's whose client data names another type",
            cy.public_key(),
            passkey(Assertion {
                kind: "webauthn.create".to_owned(),
                ..browser()
            }),
            Refusal::ClientData,
            not_its_client_data,
        ),
        (
            "a passkey's whose client data names the challenge of another act",
            cy.public_key(),
            passkey(Assertion {
                challenge: Some(
                    SshSig::signed_data("example", HashAlg::Sha512, b"another act").unwrap(),
                ),
                ..browser()
            }),
            Refusal::ClientData,
            not_its_client_data,
        ),
        (
            "a passkey's whose client data names another origin",
            cy.public_key(),
            passkey(Assertion {
                client_origin: "https://other.example".to_owned(),
                ..browser()
            }),
            Refusal::ClientData,
            not_its_client_data,
        ),
        (
            "a passkey's whose client data changed after it was signed",
            cy.public_key(),
            passkey(Assertion {
                added: " ".to_owned(),
                ..browser()
            }),
            Refusal::DoesNotVerify {
                why: "cryptographic error".to_owned(),
            },
            "its signature does not verify: cryptographic error",
        ),
        (
            "a passkey's held to a key of the other type, which its envelope names",
            ada.public_key(),
            passkey(Assertion {
                named: Some(ada.public_key()),
                ..browser()
            }),
            Refusal::DoesNotVerify {
                why: "a passkey's key is of type sk-ecdsa-sha2-nistp256@openssh.com".to_owned(),
            },
            "its signature does not verify: a passkey's key is of type sk-ecdsa-sha2-nistp256@openssh.com",
        ),
        (
            "a passkey's made with no one present",
            cy.public_key(),
            cy.with_flags(ABSENT).sign("example", ACT),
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

#[test]
fn a_signature_whose_s_is_above_half_the_curves_order() {
    let cy = SoftKey::new(Made::Passkey, 5);
    let low = cy.sign_as("example", ACT, &Assertion::default());
    let high = cy.sign_as(
        "example",
        ACT,
        &Assertion {
            order_less_s: true,
            ..Assertion::default()
        },
    );
    assert_ne!(low, high);
    assert_eq!(
        verify("example", &cy.public_key(), ACT, &low),
        Ok(Touch::Yes)
    );
    assert_eq!(
        verify("example", &cy.public_key(), ACT, &high),
        Ok(Touch::Yes)
    );
}

#[test]
fn the_answer_for_a_key_before_it_signs() {
    // Each case: the key's type and the answer of the check of its type.
    let cases = [
        (Made::Ed25519Sk, Touch::Yes),
        (Made::EcdsaSk, Touch::Yes),
        (Made::Passkey, Touch::Yes),
        (Made::Plain, Touch::No),
    ];
    for (made, touch) in cases {
        let key = SoftKey::new(made, 7).public_key();
        assert_eq!(check_key_type(&key), Ok(touch), "{made:?}");
    }
}

#[test]
fn whether_a_touch_signed_each_signature() {
    // Each case: the key's type and whether a touch signed its signature.
    let cases = [
        (Made::Ed25519Sk, Touch::Yes),
        (Made::EcdsaSk, Touch::Yes),
        (Made::Passkey, Touch::Yes),
        (Made::Plain, Touch::No),
    ];
    for (made, touch) in cases {
        let key = SoftKey::new(made, 7);
        let signature = key.sign("example", ACT);
        assert_eq!(
            verify("example", &key.public_key(), ACT, &signature),
            Ok(touch),
            "{made:?}"
        );
    }
}

#[test]
fn a_security_keys_signature_never_passes_as_a_plain_keys() {
    // A plain key and a security key of one seed share one ed25519 point.
    let plain = SoftKey::new(Made::Plain, 1);
    let ada = SoftKey::new(Made::Ed25519Sk, 1);
    let point = plain.public_key().key_data().ed25519().unwrap().0;
    let sk_point = ada
        .public_key()
        .key_data()
        .sk_ed25519()
        .unwrap()
        .public_key()
        .0;
    assert_eq!(point, sk_point, "one ed25519 point");
    let absent = ada.with_flags(ABSENT).sign("example", ACT);
    // Each case: what it is, the key it is held to, its signature, and the
    // refusal.
    let cases: [(&str, PublicKey, String, Refusal); 3] = [
        (
            "a security key's made with no one present",
            ada.public_key(),
            absent.clone(),
            Refusal::NotPresent,
        ),
        (
            "a plain key's held to the security key of its point",
            ada.public_key(),
            plain.sign("example", ACT),
            Refusal::AnotherKey,
        ),
        (
            "the security key's held to the plain key of its point",
            plain.public_key(),
            absent,
            Refusal::AnotherKey,
        ),
    ];
    for (case, key, signature, refusal) in cases {
        assert_eq!(
            verify("example", &key, ACT, &signature),
            Err(refusal),
            "{case}"
        );
    }
}

#[test]
fn the_key_a_passkeys_signature_names() {
    let cy = SoftKey::new(Made::Passkey, 5);
    let named = signing_key(&cy.sign("example", ACT)).expect("a signer named");
    assert_eq!(named, cy.public_key());
    assert_eq!(named.comment(), "");
    assert_eq!(signing_key("a signature\n"), None);
}

proptest! {
    #[test]
    fn every_act_in_every_namespace(
        made in prop_oneof![
            Just(Made::Ed25519Sk),
            Just(Made::EcdsaSk),
            Just(Made::Passkey),
            Just(Made::Plain),
        ],
        seed in 1u8..=254,
        act in proptest::collection::vec(any::<u8>(), 0..256),
        other_act in proptest::collection::vec(any::<u8>(), 0..256),
        namespace in "[a-z][a-z0-9@._-]{0,24}",
        other_namespace in "[a-z][a-z0-9@._-]{0,24}",
    ) {
        prop_assume!(act != other_act && namespace != other_namespace);
        let key = SoftKey::new(made, seed);
        let signature = key.sign(&namespace, &act);
        // A touch signed a security key's or a passkey's signature, and
        // none a plain key's.
        let touch = if made == Made::Plain { Touch::No } else { Touch::Yes };
        prop_assert_eq!(verify(&namespace, &key.public_key(), &act, &signature), Ok(touch));
        // A passkey's signature names its act in its client data's
        // challenge, which the check reads before the signature verifies.
        let over_another_act = verify(&namespace, &key.public_key(), &other_act, &signature);
        if made == Made::Passkey {
            prop_assert_eq!(over_another_act, Err(Refusal::ClientData), "taken over another act");
        } else {
            prop_assert!(
                matches!(over_another_act, Err(Refusal::DoesNotVerify { .. })),
                "taken over another act"
            );
        }
        prop_assert_eq!(
            verify(&other_namespace, &key.public_key(), &act, &signature),
            Err(Refusal::Namespace { found: namespace.clone(), asked: other_namespace.clone() })
        );
    }
}
