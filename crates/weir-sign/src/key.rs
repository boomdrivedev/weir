//! A person's key: the private key file that a caller names, with the
//! program that gives its passphrase, its public half beside it, the seams
//! that sign with it, and the names that show it to a person.

use std::fmt;
use std::path::{Path, PathBuf};

use ssh_key::{Algorithm, HashAlg, PublicKey};

use crate::check::Refusal;

/// The two key types that sign a person's act, whose signatures carry the
/// authenticator's user-presence flag: a security key is of either, and a
/// passkey's key is of the second, whose application is the address the
/// passkey is bound to
/// (every-tool-takes-a-passkey-and-both-security-key-types,
/// weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace).
pub const TYPES: [&str; 2] = [
    "sk-ssh-ed25519@openssh.com",
    "sk-ecdsa-sha2-nistp256@openssh.com",
];

/// A person's key as its caller names it, from the caller's own settings
/// or its command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key {
    /// The private key file. Its public half is `<path>.pub`.
    pub path: PathBuf,
    /// The program that `ssh-keygen` runs for the key's passphrase, as
    /// `SSH_ASKPASS`, where the caller names one.
    pub askpass: Option<PathBuf>,
}

impl Key {
    /// The key at `path`, with no passphrase program.
    pub fn at(path: impl Into<PathBuf>) -> Key {
        Key {
            path: path.into(),
            askpass: None,
        }
    }
}

/// Something that signs a person's act with one key: the person's
/// security key through [`crate::SshKeygen`], or a test's key made in
/// software.
pub trait Signer {
    /// The key's public half.
    fn public_key(&self) -> &PublicKey;

    /// Signs `act` in `namespace`, and answers the armored SSH signature.
    fn sign(&self, namespace: &str, act: &[u8]) -> Result<String, SignError>;

    /// Tells the person `words` before the key asks for a touch: what the
    /// act that it signs does. The person's terminal gets them on standard
    /// error.
    fn tell(&self, words: &str) {
        use std::io::Write as _;
        let mut stderr = std::io::stderr();
        let _ = stderr.write_all(words.as_bytes());
        let _ = stderr.flush();
    }
}

/// Gives the [`Signer`] of the key that a caller names.
pub trait Keys {
    /// The signer of `key`, refused where its public half cannot be read
    /// or is of a type that signs with no one present.
    fn signer(&self, key: &Key) -> Result<Box<dyn Signer + '_>, SignError>;
}

/// Why a key did not sign a person's act.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignError {
    /// The key's public half cannot be read, or holds no OpenSSH public
    /// key.
    PublicKey {
        /// The file of the public half.
        path: PathBuf,
        /// Why it cannot be read.
        why: String,
    },
    /// The key is of a type that signs with no one present. No program
    /// ran.
    KeyType {
        /// The key's type.
        found: String,
    },
    /// The key's program did not sign: it could not be run, ended with a
    /// failure, did not read the act, or wrote a signature that is not
    /// text.
    NotSigned {
        /// The program.
        program: PathBuf,
        /// Why, with what the program wrote on standard error.
        why: String,
    },
    /// The key's program wrote a signature that the check refuses.
    Refused(Refusal),
}

impl fmt::Display for SignError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SignError::PublicKey { path, why } => {
                write!(f, "the public key {} cannot be read: {why}", path.display())
            }
            SignError::KeyType { found } => Refusal::KeyType {
                found: found.clone(),
            }
            .fmt(f),
            SignError::NotSigned { program, why } => {
                write!(
                    f,
                    "the key's program did not sign: {} {why}",
                    program.display()
                )
            }
            SignError::Refused(refusal) => {
                write!(
                    f,
                    "the key's program wrote a signature that is refused: {refusal}"
                )
            }
        }
    }
}

impl std::error::Error for SignError {}

/// The file a key's public half is read from: `<key>.pub`.
pub fn public_key_path(key: &Path) -> PathBuf {
    let mut path = key.as_os_str().to_owned();
    path.push(".pub");
    PathBuf::from(path)
}

/// Reads an OpenSSH public key file, refused where it cannot be read or
/// holds no OpenSSH public key.
pub fn read_public_key(path: &Path) -> Result<PublicKey, SignError> {
    let refused = |why: String| SignError::PublicKey {
        path: path.to_owned(),
        why,
    };
    let text = std::fs::read_to_string(path).map_err(|error| refused(error.to_string()))?;
    PublicKey::from_openssh(text.trim())
        .map_err(|error| refused(format!("it is not an OpenSSH public key: {error}")))
}

/// Refuses a key of any type but the two [`TYPES`], naming its type.
pub fn check_key_type(key: &PublicKey) -> Result<(), Refusal> {
    match key.algorithm() {
        Algorithm::SkEd25519 | Algorithm::SkEcdsaSha2NistP256 => Ok(()),
        other => Err(Refusal::KeyType {
            found: other.as_str().to_owned(),
        }),
    }
}

/// A public key's fingerprint, `SHA256:<base64>`, as `ssh-keygen -l` gives
/// it, which names a key to a person.
pub fn fingerprint(key: &PublicKey) -> String {
    key.fingerprint(HashAlg::Sha256).to_string()
}

/// A public key as one OpenSSH line, its type and its key, with no
/// comment.
pub fn key_line(key: &PublicKey) -> String {
    PublicKey::new(key.key_data().clone(), "")
        .to_openssh()
        .expect("a public key writes as an OpenSSH line")
}
