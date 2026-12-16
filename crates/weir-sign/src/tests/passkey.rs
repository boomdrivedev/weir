//! A passkey's signature in OpenSSH's webauthn form: the form of each
//! signature, and the challenge that a passkey signs for an act
//! (every-tool-takes-a-passkey-and-both-security-key-types,
//! wrong-input-is-one-table-of-cases-for-each-input).

use ssh_key::{HashAlg, SshSig};

use super::soft::{Assertion, Made, SoftKey};
use crate::{form, signed_data, verify, Form, Touch};

const ACT: &[u8] = br#"{"act":"accepted","version":"0123456789ab"}"#;

#[test]
fn the_form_of_each_signature() {
    // Each case: what it is, its signature, and its form.
    let cases: [(&str, String, Option<Form>); 6] = [
        (
            "a security key's, sk-ssh-ed25519",
            SoftKey::new(Made::Ed25519Sk, 1).sign("example", ACT),
            Some(Form::SecurityKey),
        ),
        (
            "a security key's, sk-ecdsa-sha2-nistp256",
            SoftKey::new(Made::EcdsaSk, 2).sign("example", ACT),
            Some(Form::SecurityKey),
        ),
        (
            "a passkey's",
            SoftKey::new(Made::Passkey, 3).sign("example", ACT),
            Some(Form::Passkey),
        ),
        (
            "a plain key's",
            SoftKey::new(Made::Plain, 4).sign("example", ACT),
            Some(Form::Plain),
        ),
        (
            "a plain ecdsa-sha2-nistp256 key's",
            SoftKey::new(Made::Ecdsa, 6).sign("example", ACT),
            None,
        ),
        (
            "text that is no SSH signature",
            "a signature\n".to_owned(),
            None,
        ),
    ];
    for (case, signature, answer) in cases {
        assert_eq!(form(&signature), answer, "{case}");
    }
}

#[test]
fn the_challenge_of_an_act() {
    let challenge = signed_data("example", ACT).expect("the challenge of an act in example");
    assert_eq!(
        challenge,
        SshSig::signed_data("example", HashAlg::Sha512, ACT).unwrap()
    );
    assert_eq!(signed_data("", ACT), None);
    let cy = SoftKey::new(Made::Passkey, 5);
    let signature = cy.sign_as(
        "example",
        ACT,
        &Assertion {
            challenge: Some(challenge),
            ..Assertion::default()
        },
    );
    assert_eq!(
        verify("example", &cy.public_key(), ACT, &signature),
        Ok(Touch::Yes)
    );
}
