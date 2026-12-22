//! The one check of a drive's proof of its join to an Account, which every
//! part that takes a host's drive calls (a-rule-two-tools-apply-has-one-owner).
//! The key that counts is the one that gives the drive's id, never a key
//! that the proof names (knowing-an-id-never-gives-control-of-it,
//! who-signed-is-read-from-the-key), and the proof is held to weir-sign's
//! check of a plain key's signature, whose refusal it carries whole
//! (weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace).

use std::fmt;

use ssh_key::public::KeyData;
use ssh_key::PublicKey;

use crate::join::{act, NoAct, NAMESPACE};
use crate::key::drive_id_of;

/// The one type of a drive's id key.
const ID_KEY_TYPE: &str = "ssh-ed25519";

/// Why a proof is no drive's join to an Account, one case for each check,
/// in the order [`check_join`] makes them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The key's line is no OpenSSH public key.
    NotAKey {
        /// The line.
        line: String,
        /// Why it is not one.
        why: String,
    },
    /// The key is of a type other than `ssh-ed25519`, which no drive's id
    /// key is of.
    KeyType {
        /// The key's type.
        found: String,
    },
    /// The key gives the id of another drive than the one that joins.
    AnotherDrive {
        /// The id that the key gives.
        gives: String,
        /// The id of the drive that joins.
        drive: String,
    },
    /// The Account's id forms no act of a join.
    NoAct(NoAct),
    /// weir-sign's check refuses the proof, by the key, over the act, in
    /// the namespace `weir-drive-join`.
    Proof(weir_sign::Refusal),
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::NotAKey { line, why } => write!(
                f,
                "the key {line:?} is no OpenSSH public key, and a drive's id key is given as one: {why}"
            ),
            Refusal::KeyType { found } => write!(
                f,
                "the key is of type {found}, and a drive's id key is of type {ID_KEY_TYPE}"
            ),
            Refusal::AnotherDrive { gives, drive } => write!(
                f,
                "the key gives the drive's id {gives}, not {drive}: a drive joins only by the key that gives its id"
            ),
            Refusal::NoAct(no_act) => no_act.fmt(f),
            Refusal::Proof(refusal) => write!(f, "the proof of the drive's join does not hold: {refusal}"),
        }
    }
}

impl std::error::Error for Refusal {}

/// Checks `proof` as the drive `drive`'s join to the Account `account`,
/// by the id key whose line is `key`. It holds only where, in this order:
/// the line is an OpenSSH public key of the type `ssh-ed25519`; that key
/// gives the drive's id; the Account's id forms an [`act`]; and
/// [`weir_sign::verify`] takes the proof, in the namespace
/// `weir-drive-join`, by that key, over the act. It refuses at the first
/// check that fails.
pub fn check_join(drive: &str, account: &str, key: &str, proof: &str) -> Result<(), Refusal> {
    let public = PublicKey::from_openssh(key).map_err(|error| Refusal::NotAKey {
        line: key.to_owned(),
        why: error.to_string(),
    })?;
    let KeyData::Ed25519(bytes) = public.key_data() else {
        return Err(Refusal::KeyType {
            found: public.algorithm().as_str().to_owned(),
        });
    };
    let gives = drive_id_of(&bytes.0);
    if gives != drive {
        return Err(Refusal::AnotherDrive {
            gives,
            drive: drive.to_owned(),
        });
    }
    let act = act(drive, account).map_err(Refusal::NoAct)?;
    weir_sign::verify(NAMESPACE, &public, &act, proof).map_err(Refusal::Proof)?;
    Ok(())
}
