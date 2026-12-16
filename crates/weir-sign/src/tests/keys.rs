//! A person's key: the keys that are refused before any program runs, and
//! the names of the key that a signature names
//! (weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace,
//! wrong-input-is-one-table-of-cases-for-each-input).

use base64::Engine as _;
use sha2::{Digest as _, Sha256};

use super::keygen::StandIn;
use super::soft::{Made, SoftKey};
use crate::{fingerprint, key_line, public_key_path, signing_key, Key, Keys, SignError};

#[test]
fn a_key_that_is_no_security_key_or_no_key() {
    let stand_in = StandIn::new();
    let ecdsa = SoftKey::new(Made::Ecdsa, 3).write(&stand_in.keys(), "ecdsa", "");
    let missing = stand_in.keys().join("missing");
    let garbled = stand_in.keys().join("garbled");
    std::fs::write(public_key_path(&garbled), "not a key\n").unwrap();
    // Each case: what it is, the key, and the refusal with its words.
    let cases: [(&str, &std::path::Path, SignError, String); 3] = [
        (
            "a plain ecdsa-sha2-nistp256 key",
            &ecdsa,
            SignError::KeyType {
                found: "ecdsa-sha2-nistp256".to_owned(),
            },
            "a key of type ecdsa-sha2-nistp256 does not sign a person's act; a person's act takes sk-ssh-ed25519@openssh.com, sk-ecdsa-sha2-nistp256@openssh.com or ssh-ed25519".to_owned(),
        ),
        (
            "a key with no public half",
            &missing,
            SignError::PublicKey {
                path: public_key_path(&missing),
                why: "No such file or directory (os error 2)".to_owned(),
            },
            format!(
                "the public key {} cannot be read: No such file or directory (os error 2)",
                public_key_path(&missing).display()
            ),
        ),
        (
            "a public half that is no OpenSSH key",
            &garbled,
            SignError::PublicKey {
                path: public_key_path(&garbled),
                why: "it is not an OpenSSH public key: Base64 encoding error: invalid Base64 encoding".to_owned(),
            },
            format!(
                "the public key {} cannot be read: it is not an OpenSSH public key: Base64 encoding error: invalid Base64 encoding",
                public_key_path(&garbled).display()
            ),
        ),
    ];
    let keygen = stand_in.keygen();
    for (case, path, refusal, words) in cases {
        let error = keygen.signer(&Key::at(path)).err().expect(case);
        assert_eq!(error, refusal, "{case}");
        assert_eq!(error.to_string(), words, "{case}");
    }
    assert_eq!(stand_in.read("arguments"), None, "no program ran");
}

#[test]
fn the_key_a_signature_names() {
    let stand_in = StandIn::new();
    let ada = SoftKey::new(Made::Ed25519Sk, 1);
    let path = ada.write(&stand_in.keys(), "ada", "ada@example");
    stand_in.will_write(&ada.sign("example", b"an act"));
    let keygen = stand_in.keygen();
    let signer = keygen
        .signer(&Key::at(&path))
        .unwrap_or_else(|error| panic!("a signer: {error}"));
    assert_eq!(signer.public_key().comment(), "ada@example");
    let signature = signer.sign("example", b"an act").unwrap();
    let named = signing_key(&signature).expect("a signer named");
    assert_eq!(named.key_data(), signer.public_key().key_data());
    let blob = ada.public_key().to_bytes().unwrap();
    assert_eq!(
        fingerprint(signer.public_key()),
        format!(
            "SHA256:{}",
            base64::engine::general_purpose::STANDARD_NO_PAD.encode(Sha256::digest(&blob))
        )
    );
    assert_eq!(
        key_line(signer.public_key()),
        format!(
            "sk-ssh-ed25519@openssh.com {}",
            base64::engine::general_purpose::STANDARD.encode(&blob)
        )
    );
    assert_eq!(signing_key("no signature"), None);
}

#[test]
fn the_key_a_plain_keys_signature_names() {
    let plain = SoftKey::new(Made::Plain, 3);
    let named = signing_key(&plain.sign("example", b"an act")).expect("a signer named");
    assert_eq!(named, plain.public_key());
    assert_eq!(named.comment(), "");
    let blob = plain.public_key().to_bytes().unwrap();
    assert_eq!(
        key_line(&named),
        format!(
            "ssh-ed25519 {}",
            base64::engine::general_purpose::STANDARD.encode(&blob)
        )
    );
}
