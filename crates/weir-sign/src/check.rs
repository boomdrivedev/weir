//! The check of a person's signature, in the namespace its caller gives
//! (weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace).
//! It reads an armored SSH signature (PROTOCOL.sshsig) with `ssh-key`, and
//! needs no OpenSSH.

use std::fmt;

use ssh_key::{HashAlg, PublicKey, SshSig};

use crate::key::{check_key_type, TYPES};

/// The user-presence bit of a security key signature's flags.
const USER_PRESENT: u8 = 0x01;

/// The bytes after a security key's signature: its flags, one byte, and
/// its counter, four.
const FLAGS_AND_COUNTER: usize = 5;

/// Why a signature is not a person's, one variant for each check, in the
/// order [`verify`] makes them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The key is of a type that signs with no one present.
    KeyType {
        /// The key's type.
        found: String,
    },
    /// The text is not an armored SSH signature that `ssh-key` reads: a
    /// passkey's signature in OpenSSH's webauthn form among them.
    NotSsh {
        /// Why it is not.
        why: String,
    },
    /// The signature is in another namespace than the one asked.
    Namespace {
        /// The signature's namespace.
        found: String,
        /// The namespace the caller asked.
        asked: String,
    },
    /// The signature hashes the act with another algorithm than SHA-512.
    Hash {
        /// The signature's hash algorithm.
        found: String,
    },
    /// Another key made the signature.
    AnotherKey,
    /// The signature does not verify over the act.
    DoesNotVerify {
        /// Why it does not.
        why: String,
    },
    /// The signature's user-presence flag is unset: the key signed with
    /// no one present.
    NotPresent,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::KeyType { found } => write!(
                f,
                "a key of type {found} signs without showing its person present; a person's act takes {} or {}",
                TYPES[0], TYPES[1]
            ),
            Refusal::NotSsh { why } => write!(f, "its signature is not an SSH signature: {why}"),
            Refusal::Namespace { found, asked } => write!(
                f,
                "its signature is in the namespace {found}, not {asked}"
            ),
            Refusal::Hash { found } => {
                write!(f, "its signature hashes with {found}, not sha512")
            }
            Refusal::AnotherKey => write!(f, "its signature is by another key"),
            Refusal::DoesNotVerify { why } => write!(f, "its signature does not verify: {why}"),
            Refusal::NotPresent => write!(
                f,
                "the signature does not show its person present: its user-presence flag is unset"
            ),
        }
    }
}

impl std::error::Error for Refusal {}

/// Verifies `signature`, an armored SSH signature, over `act` by `key`:
/// a key of one of the two [`TYPES`], the signature in `namespace`,
/// hashed with SHA-512, made by `key`, verifying over `act`, and its
/// user-presence flag set. Refuses at the first check that fails, in that
/// order.
pub fn verify(
    namespace: &str,
    key: &PublicKey,
    act: &[u8],
    signature: &str,
) -> Result<(), Refusal> {
    check_key_type(key)?;
    let signature =
        SshSig::from_pem(signature.trim_end().as_bytes()).map_err(|error| Refusal::NotSsh {
            why: error.to_string(),
        })?;
    if signature.namespace() != namespace {
        return Err(Refusal::Namespace {
            found: signature.namespace().to_owned(),
            asked: namespace.to_owned(),
        });
    }
    if signature.hash_alg() != HashAlg::Sha512 {
        return Err(Refusal::Hash {
            found: signature.hash_alg().as_str().to_owned(),
        });
    }
    if signature.public_key() != key.key_data() {
        return Err(Refusal::AnotherKey);
    }
    key.verify(namespace, act, &signature)
        .map_err(|error| Refusal::DoesNotVerify {
            why: error.to_string(),
        })?;
    // `ssh-key` keeps a security key's flags and counter after the
    // signature's own bytes, as the authenticator gave them.
    let bytes = signature.signature().as_bytes();
    let flags = bytes
        .len()
        .checked_sub(FLAGS_AND_COUNTER)
        .map(|at| bytes[at])
        .ok_or_else(|| Refusal::DoesNotVerify {
            why: "it carries no security key's flags".to_owned(),
        })?;
    if flags & USER_PRESENT == 0 {
        return Err(Refusal::NotPresent);
    }
    Ok(())
}

/// The public key that an armored SSH signature names as its signer, with
/// no comment, where the text is a signature that `ssh-key` reads.
pub fn signing_key(signature: &str) -> Option<PublicKey> {
    let signature = SshSig::from_pem(signature.trim_end().as_bytes()).ok()?;
    Some(PublicKey::new(signature.public_key().clone(), ""))
}
