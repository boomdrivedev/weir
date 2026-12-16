//! A person's key: the private key file that a caller names, with the
//! program that gives its passphrase, its public half beside it, the seams
//! that sign with it, and the names that show it to a person.

use std::fmt;
use std::path::{Path, PathBuf};

use ssh_key::{Algorithm, HashAlg, PublicKey};

use crate::check::Refusal;

/// The type of a security key of ed25519.
pub(crate) const SK_ED25519: &str = "sk-ssh-ed25519@openssh.com";

/// The type of a security key of the curve P-256, which a passkey's key is
/// of too, its application the address that the passkey is bound to.
pub(crate) const SK_ECDSA: &str = "sk-ecdsa-sha2-nistp256@openssh.com";

/// The type of a plain key, which signs with no touch.
pub(crate) const PLAIN: &str = "ssh-ed25519";

/// The three key types that sign a person's act: the two security key
/// types, whose signatures carry the authenticator's user-presence flag,
/// a passkey's key of the second, and the plain type, whose signatures
/// carry none. A key of any other type does not sign a person's act
/// (every-tool-takes-a-passkey-and-both-security-key-types,
/// weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace,
/// timbers-key-store-decides-which-key-signs).
pub const TYPES: [&str; 3] = [SK_ED25519, SK_ECDSA, PLAIN];

/// Whether a touch signs with a key, or signed an act: read from the type
/// of the key alone, never from a signature, so a caller records it with
/// each act and a gate can refuse an act that no touch signed
/// (weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace,
/// timbers-key-store-decides-which-key-signs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Touch {
    /// A touch signs: the key is a security key or a passkey, of one of
    /// the two security key types, and its signature carries the
    /// user-presence flag
    /// (weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace,
    /// timbers-key-store-decides-which-key-signs).
    Yes,
    /// No touch signs: the key is a plain key, `ssh-ed25519`, which signs
    /// for any program that can read its file and its passphrase
    /// (weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace,
    /// timbers-key-store-decides-which-key-signs).
    No,
}

/// A person's key as its caller names it, from the caller's own settings
/// or its command line: a security key, which asks for a touch, or a
/// plain key, which asks for none.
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
/// security key or plain key through [`crate::SshKeygen`], or a test's key
/// made in software. A security key asks for a touch, and a plain key asks
/// for none; a caller learns which from [`check_key_type`] of
/// [`Signer::public_key`], before the key signs.
pub trait Signer {
    /// The key's public half.
    fn public_key(&self) -> &PublicKey;

    /// Signs `act` in `namespace`, and answers the armored SSH signature.
    fn sign(&self, namespace: &str, act: &[u8]) -> Result<String, SignError>;

    /// Tells the person `words` before the key signs: what the act that it
    /// signs does, and, as its caller words it from [`check_key_type`] of
    /// [`Signer::public_key`], whether the key asks for a touch, which a
    /// plain key does not. The person's terminal gets them on standard
    /// error.
    fn tell(&self, words: &str) {
        use std::io::Write as _;
        let mut stderr = std::io::stderr();
        let _ = stderr.write_all(words.as_bytes());
        let _ = stderr.flush();
    }
}

/// Gives the [`Signer`] of the key that a caller names, a security key or
/// a plain key.
pub trait Keys {
    /// The signer of `key`, refused where its public half cannot be read
    /// or is of a type that does not sign a person's act.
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
    /// The key is of a type that does not sign a person's act. No program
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

/// Whether a touch signs with `key`, from its type: [`Touch::Yes`] for
/// either security key type, a passkey's key among them, and [`Touch::No`]
/// for a plain key. Refuses a key of any type but the three [`TYPES`],
/// naming its type. A caller asks it of a signer's public key before the
/// key signs, to tell the person whether the key asks for a touch.
pub fn check_key_type(key: &PublicKey) -> Result<Touch, Refusal> {
    match key.algorithm() {
        Algorithm::SkEd25519 | Algorithm::SkEcdsaSha2NistP256 => Ok(Touch::Yes),
        Algorithm::Ed25519 => Ok(Touch::No),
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
