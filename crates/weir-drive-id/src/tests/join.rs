//! The act of a drive's join to an Account, and the proof that its id key
//! signs over it (a-drive-keeps-the-id-it-was-made-with-for-life,
//! every-record-names-its-format-and-major).

use ssh_key::{HashAlg, PublicKey, SshSig};

use super::{first_key, FIRST_ID};
use crate::{act, NoAct, NAMESPACE};

#[test]
fn join_the_act_of_a_join() {
    let mut expected = b"weir-drive-join/1".to_vec();
    expected.push(0);
    expected.extend_from_slice(FIRST_ID.as_bytes());
    expected.push(0);
    expected.extend_from_slice(b"acct-1");
    assert_eq!(act(FIRST_ID, "acct-1"), Ok(expected));
}

#[test]
fn join_an_accounts_id_that_no_act_holds() {
    let cases = [
        ("", NoAct::Empty, "\"\""),
        (
            "acct\0",
            NoAct::Nul {
                account: "acct\0".to_owned(),
            },
            "\"acct\\0\"",
        ),
    ];
    for (account, refusal, named) in cases {
        assert_eq!(act(FIRST_ID, account), Err(refusal.clone()));
        assert_eq!(first_key().sign_join(account), Err(refusal.clone()));
        let words = refusal.to_string();
        assert!(words.contains(named), "{words} names no {named}");
    }
}

#[test]
fn join_a_proof_read_back() {
    let key = first_key();
    let proof = key.sign_join("acct-1").unwrap();
    assert_eq!(proof.drive, FIRST_ID);
    assert_eq!(proof.key, key.line());
    assert!(
        proof.proof.starts_with("-----BEGIN SSH SIGNATURE-----\n"),
        "{}",
        proof.proof
    );
    assert!(!proof.proof.contains('\r'), "{}", proof.proof);
    let signature = SshSig::from_pem(proof.proof.as_bytes()).unwrap();
    assert_eq!(signature.namespace(), NAMESPACE);
    assert_eq!(signature.namespace(), "weir-drive-join");
    assert_eq!(signature.hash_alg(), HashAlg::Sha512);
    let line = PublicKey::from_openssh(&proof.key).unwrap();
    assert_eq!(signature.public_key(), line.key_data());
    line.verify(NAMESPACE, &act(FIRST_ID, "acct-1").unwrap(), &signature)
        .unwrap();
}
