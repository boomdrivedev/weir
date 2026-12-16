//! The check of a person's signature, in the namespace its caller gives
//! (weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace,
//! every-tool-takes-a-passkey-and-both-security-key-types). It reads a
//! security key's armored SSH signature (PROTOCOL.sshsig) with `ssh-key`,
//! and a passkey's, in OpenSSH's webauthn form, in the crate's own code,
//! and needs no OpenSSH.

use std::fmt;

use ssh_key::{HashAlg, PublicKey, SshSig};

use crate::key::{check_key_type, Touch, PLAIN, SK_ECDSA, SK_ED25519};
use crate::passkey::{self, form, Form};

/// The user-presence bit of a security key's or a passkey's flags
/// (a-person-signs-each-act-with-the-key-itself).
pub(crate) const USER_PRESENT: u8 = 0x01;

/// The bytes after a security key's signature: its flags, one byte, and
/// its counter, four.
const FLAGS_AND_COUNTER: usize = 5;

/// Why a signature is not a person's, one variant for each check, in the
/// order [`verify`] makes them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The key is of a type that does not sign a person's act.
    KeyType {
        /// The key's type.
        found: String,
    },
    /// The text is not an armored SSH signature that the check reads
    /// whole: a security key's, which `ssh-key` reads, or a passkey's in
    /// OpenSSH's webauthn form, which the crate reads in its own code.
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
    /// A passkey's flags say attested data, which OpenSSH refuses in a
    /// signature.
    AttestedData,
    /// A passkey's extension flag and its extensions disagree: the flag
    /// is set exactly where the extensions are not empty.
    Extensions,
    /// A passkey's origin holds a quote, which would end the client
    /// data's origin early.
    Origin,
    /// A passkey's client data does not begin with the type
    /// `webauthn.get`, the challenge of the act in the caller's namespace
    /// and its origin.
    ClientData,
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
                "a key of type {found} does not sign a person's act; a person's act takes {SK_ED25519}, {SK_ECDSA} or {PLAIN}"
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
            Refusal::AttestedData => write!(
                f,
                "its passkey's flags say attested data, which a passkey's signature never holds"
            ),
            Refusal::Extensions => write!(f, "its passkey's flags and its extensions disagree"),
            Refusal::Origin => write!(f, "its passkey's origin holds a quote"),
            Refusal::ClientData => write!(
                f,
                "its passkey's client data does not name webauthn.get, the challenge of its signed part and its origin"
            ),
            Refusal::DoesNotVerify { why } => write!(f, "its signature does not verify: {why}"),
            Refusal::NotPresent => write!(
                f,
                "the signature does not show its person present: its user-presence flag is unset"
            ),
        }
    }
}

impl std::error::Error for Refusal {}

/// Verifies `signature`, an armored SSH signature, a security key's or a
/// passkey's in OpenSSH's webauthn form, over `act` by `key`: a key of
/// either security key type, the signature in `namespace`, hashed with
/// SHA-512, made by `key`, of a passkey's form where it is a passkey's,
/// verifying over `act`, and its user-presence flag set. Refuses at the
/// first check that fails, in that order.
pub fn verify(
    namespace: &str,
    key: &PublicKey,
    act: &[u8],
    signature: &str,
) -> Result<(), Refusal> {
    if check_key_type(key)? == Touch::No {
        return Err(Refusal::KeyType {
            found: key.algorithm().as_str().to_owned(),
        });
    }
    if form(signature) == Some(Form::Passkey) {
        return passkey::verify(namespace, key, act, signature);
    }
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
/// no comment, where the text is a security key's signature that
/// `ssh-key` reads or a passkey's whose envelope the crate reads.
pub fn signing_key(signature: &str) -> Option<PublicKey> {
    if form(signature) == Some(Form::Passkey) {
        return passkey::signing_key(signature);
    }
    let signature = SshSig::from_pem(signature.trim_end().as_bytes()).ok()?;
    Some(PublicKey::new(signature.public_key().clone(), ""))
}
