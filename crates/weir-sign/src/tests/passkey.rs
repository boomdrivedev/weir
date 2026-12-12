//! A passkey's signature in OpenSSH's webauthn form: the form of each
//! signature, and the challenge that a passkey signs for an act
//! (every-tool-takes-a-passkey-and-both-security-key-types,
//! wrong-input-is-one-table-of-cases-for-each-input).

use super::soft::{Made, SoftKey};
use crate::{form, Form};

const ACT: &[u8] = br#"{"act":"accepted","version":"0123456789ab"}"#;

#[test]
fn the_form_of_each_signature() {
    // Each case: what it is, its signature, and its form.
    let cases: [(&str, String, Option<Form>); 5] = [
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
