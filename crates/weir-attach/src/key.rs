//! The host's key: an Ed25519 key pair made on the host, the host's id
//! that its public half gives, the name it is kept under, and the store
//! that keeps its private half (host-key; design 4).

use std::fmt;
use std::path::{Path, PathBuf};

use ed25519_dalek::{Signer, SigningKey};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

/// A host's key. Its private half is wiped when it drops, and its debug
/// form shows its host's id alone
/// (a-hosts-identity-is-a-key-pair-made-on-the-host).
#[derive(Clone)]
pub struct HostKey(SigningKey);

impl HostKey {
    /// Makes a key from 32 bytes of the operating system's random source.
    pub fn make() -> Result<HostKey, KeyError> {
        let mut bytes = Zeroizing::new([0u8; 32]);
        getrandom::fill(bytes.as_mut()).map_err(|error| KeyError::Random(error.to_string()))?;
        Ok(HostKey::from_bytes(&bytes))
    }

    /// The key whose private half is `bytes`.
    pub(crate) fn from_bytes(bytes: &[u8; 32]) -> HostKey {
        HostKey(SigningKey::from_bytes(bytes))
    }

    /// The key's public half, 32 bytes.
    pub fn public(&self) -> [u8; 32] {
        self.0.verifying_key().to_bytes()
    }

    /// The host's id: `hst-` and the first 32 lowercase hex digits of the
    /// SHA-256 digest of the public half's 32 bytes, as the Worker derives
    /// it, so weir knows the id before it attaches.
    pub fn id(&self) -> String {
        host_id_of(&self.public())
    }

    /// The key's Ed25519 signature over `message`.
    pub(crate) fn sign(&self, message: &[u8]) -> [u8; 64] {
        self.0.sign(message).to_bytes()
    }

    /// The private half as 64 lowercase hex digits, as the credential store
    /// keeps it, in memory that is wiped when it drops.
    pub(crate) fn secret_hex(&self) -> Zeroizing<String> {
        let bytes = Zeroizing::new(self.0.to_bytes());
        let mut text = Zeroizing::new(String::with_capacity(64));
        for byte in bytes.iter() {
            text.push(char::from_digit(u32::from(byte >> 4), 16).unwrap_or('0'));
            text.push(char::from_digit(u32::from(byte & 0xf), 16).unwrap_or('0'));
        }
        text
    }

    /// The key whose private half is the 64 hex digits `text`, or none
    /// where `text` is not 64 hex digits.
    pub(crate) fn from_hex(text: &str) -> Option<HostKey> {
        let text = text.trim_end_matches(['\n', '\r']);
        if text.len() != 64 {
            return None;
        }
        let mut bytes = Zeroizing::new([0u8; 32]);
        for (index, pair) in text.as_bytes().chunks(2).enumerate() {
            let digit = |b: u8| char::from(b).to_digit(16);
            let (high, low) = (digit(pair[0])?, digit(pair[1])?);
            bytes[index] = u8::try_from(high * 16 + low).ok()?;
        }
        Some(HostKey::from_bytes(&bytes))
    }
}

impl PartialEq for HostKey {
    /// Whether the two keys are one key.
    fn eq(&self, other: &HostKey) -> bool {
        self.public() == other.public()
    }
}

impl Eq for HostKey {}

impl fmt::Debug for HostKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("HostKey").field(&self.id()).finish()
    }
}

/// The host's id of the public key `public`.
pub(crate) fn host_id_of(public: &[u8; 32]) -> String {
    let digest = Sha256::digest(public);
    let mut id = String::from("hst-");
    for byte in &digest[..16] {
        id.push_str(&format!("{byte:02x}"));
    }
    id
}

/// Why weir could not make, keep or read a host's key. No error holds a
/// byte of a key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyError {
    /// The operating system's random source gave no bytes.
    Random(String),
}

impl fmt::Display for KeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KeyError::Random(error) => write!(
                f,
                "the operating system's random source gave no bytes for a host's key: {error}"
            ),
        }
    }
}

impl std::error::Error for KeyError {}
