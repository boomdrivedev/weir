//! The software keys of the feature `soft`, as another crate's tests sign
//! with them: a signature that one makes with its person present passes
//! the check of a person's signature
//! (weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace,
//! no-credential-in-the-repository).

use crate::soft::{Made, SoftKey};
use crate::{verify, Touch};

#[test]
fn a_software_keys_signature_taken_by_the_check() {
    let key = SoftKey::new(Made::EcdsaSk, 1);
    let act = b"timber-key/1\nholds\nm1\nkey\n";
    let signature = key.sign("timber-key", act);
    assert_eq!(
        verify("timber-key", &key.public_key(), act, &signature),
        Ok(Touch::Yes)
    );
}
