//! The one check of a drive's proof of its join to an Account: it holds
//! for every proof that weir signs, and refuses at the first check that
//! fails, naming it (knowing-an-id-never-gives-control-of-it,
//! who-signed-is-read-from-the-key,
//! weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace).

use proptest::prelude::*;
use ssh_key::public::{Ed25519PublicKey, KeyData, SkEd25519};
use ssh_key::{HashAlg, LineEnding, PrivateKey, PublicKey};

use super::{first_key, second_key, FIRST_ID};
use crate::{act, check_join, DriveIdKey, Refusal, NAMESPACE};

/// `key`'s armored SSH signature of `act`, made by `ssh-key` in
/// `namespace` and hashed with `hash`.
fn signed(key: &DriveIdKey, namespace: &str, hash: HashAlg, act: &[u8]) -> String {
    PrivateKey::from(key.keypair().clone())
        .sign(namespace, hash, act)
        .unwrap()
        .to_pem(LineEnding::LF)
        .unwrap()
}

proptest! {
    #[test]
    fn check_every_proof_that_weir_signs(
        seed in any::<[u8; 32]>(),
        account in "[^\\x00]{1,40}",
    ) {
        let key = DriveIdKey::from_seed(&seed);
        let proof = key.sign_join(&account).unwrap();
        prop_assert_eq!(
            check_join(&proof.drive, &account, &proof.key, &proof.proof),
            Ok(())
        );
    }
}

#[test]
fn check_a_copied_id() {
    let second = second_key();
    let proof = second.sign_join("acct-1").unwrap();
    let refusal = check_join(FIRST_ID, "acct-1", &proof.key, &proof.proof).unwrap_err();
    assert_eq!(
        refusal,
        Refusal::AnotherDrive {
            gives: second.id(),
            drive: FIRST_ID.to_owned(),
        }
    );
    let words = refusal.to_string();
    assert!(words.contains(&second.id()), "{words}");
    assert!(words.contains(FIRST_ID), "{words}");
}

#[test]
fn check_a_proof_copied_into_another_account() {
    let proof = first_key().sign_join("acct-1").unwrap();
    let refusal = check_join(FIRST_ID, "acct-2", &proof.key, &proof.proof).unwrap_err();
    assert!(
        matches!(
            refusal,
            Refusal::Proof(weir_sign::Refusal::DoesNotVerify { .. })
        ),
        "{refusal:?}"
    );
    assert!(refusal.to_string().contains("does not verify"), "{refusal}");
}

#[test]
fn check_lines_that_are_no_id_key() {
    let proof = first_key().sign_join("acct-1").unwrap();
    let security_key = PublicKey::new(
        KeyData::SkEd25519(SkEd25519::new(
            Ed25519PublicKey(first_key().public()),
            "ssh:",
        )),
        "",
    )
    .to_openssh()
    .unwrap();
    let no_key = "ssh-ed25519 no-base64";
    let refusal = check_join(FIRST_ID, "acct-1", no_key, &proof.proof).unwrap_err();
    assert!(
        matches!(&refusal, Refusal::NotAKey { line, .. } if line == no_key),
        "{refusal:?}"
    );
    assert!(refusal.to_string().contains(no_key), "{refusal}");
    let refusal = check_join(FIRST_ID, "acct-1", &security_key, &proof.proof).unwrap_err();
    assert_eq!(
        refusal,
        Refusal::KeyType {
            found: "sk-ssh-ed25519@openssh.com".to_owned(),
        }
    );
    assert!(
        refusal.to_string().contains("sk-ssh-ed25519@openssh.com"),
        "{refusal}"
    );
}

#[test]
fn check_proofs_of_no_join() {
    let key = first_key();
    let the_act = act(FIRST_ID, "acct-1").unwrap();
    // Each case's proof, the refusal of weir-sign's that the check carries
    // (none where it is NotSsh, whose words are ssh-key's), and what its
    // words name.
    let cases = [
        (
            "a text that is no SSH signature",
            "a signature".to_owned(),
            None,
            "not an SSH signature",
        ),
        (
            "a signature in the namespace file",
            signed(&key, "file", HashAlg::Sha512, &the_act),
            Some(weir_sign::Refusal::Namespace {
                found: "file".to_owned(),
                asked: "weir-drive-join".to_owned(),
            }),
            "namespace file",
        ),
        (
            "a signature hashed with SHA-256",
            signed(&key, NAMESPACE, HashAlg::Sha256, &the_act),
            Some(weir_sign::Refusal::Hash {
                found: "sha256".to_owned(),
            }),
            "sha256",
        ),
        (
            "another key's signature",
            signed(&second_key(), NAMESPACE, HashAlg::Sha512, &the_act),
            Some(weir_sign::Refusal::AnotherKey),
            "another key",
        ),
    ];
    for (case, proof, expected, named) in cases {
        let refusal = check_join(FIRST_ID, "acct-1", &key.line(), &proof).unwrap_err();
        match (&refusal, expected) {
            (Refusal::Proof(weir_sign::Refusal::NotSsh { .. }), None) => {}
            (Refusal::Proof(found), Some(expected)) => {
                assert_eq!((case, found), (case, &expected));
            }
            _ => panic!("{case}: {refusal:?}"),
        }
        let words = refusal.to_string();
        assert!(words.contains(named), "{case}: {words}");
    }
}
