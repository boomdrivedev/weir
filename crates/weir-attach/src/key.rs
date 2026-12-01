//! The host's key: an Ed25519 key pair made on the host, the host's id
//! that its public half gives, the name it is kept under, and the store
//! that keeps its private half (host-key; design 4).

use std::fmt;
use std::path::{Path, PathBuf};

use ed25519_dalek::{Signer, SigningKey};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use crate::attachment::Attachment;
use crate::keychain::KeyStore;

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

/// The service each host's key is kept under in the credential store.
pub const SERVICE: &str = "weir-attach";

/// The name a host's key is kept under: the service `weir-attach`, and the
/// account that is the lowercase hex SHA-256 digest of the bytes of the
/// absolute path of its `host.toml`. So every tool that reads one
/// `host.toml` reads one key, with nothing more than the path, and a host
/// whose `host.toml` was lost finds its key again at the same path
/// (a-hosts-key-is-kept-under-the-path-of-its-host-toml).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyName {
    path: PathBuf,
    account: String,
}

impl KeyName {
    /// The name of the key of the `host.toml` at `path`, which must be
    /// absolute.
    pub fn of(path: &Path) -> Result<KeyName, KeyError> {
        if !path.is_absolute() {
            return Err(KeyError::RelativePath(path.to_path_buf()));
        }
        let digest = Sha256::digest(path_bytes(path));
        let account = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        Ok(KeyName {
            path: path.to_path_buf(),
            account,
        })
    }

    /// The service, `weir-attach`.
    pub fn service(&self) -> &'static str {
        SERVICE
    }

    /// The account: the hex digest of the path's bytes.
    pub fn account(&self) -> &str {
        &self.account
    }

    /// The path of the `host.toml` whose key it names.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// The bytes of a path, as the operating system holds them.
fn path_bytes(path: &Path) -> Vec<u8> {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        path.as_os_str().as_bytes().to_vec()
    }
    #[cfg(not(unix))]
    {
        path.to_string_lossy().as_bytes().to_vec()
    }
}

/// The key for an attach at the `host.toml` of `path`: the key the store
/// keeps for the path, or a new key made and kept where none is kept or
/// where the caller asks for a new one, as the Worker's words ask after
/// `another-account`. A key made is read back from the store, and refused
/// where the store gives another key or none, so a store that does not
/// work is found before the attach spends its code
/// (an-enrollment-checks-the-host-before-it-sends-the-token).
pub fn key_for_attach(path: &Path, store: &dyn KeyStore, new: bool) -> Result<HostKey, KeyError> {
    let name = KeyName::of(path)?;
    if !new {
        if let Some(kept) = store.read(&name)? {
            return Ok(kept);
        }
    }
    let key = HostKey::make()?;
    store.keep(&name, &key)?;
    match store.read(&name)? {
        Some(read) if read == key => Ok(key),
        _ => Err(KeyError::NotGivenBack(path.to_path_buf())),
    }
}

/// The key for a call under the attachment of the `host.toml` at `path`:
/// the key the store keeps for the path, refused where none is kept or
/// where its id is not the attachment's `host_id`.
pub fn key_of(
    path: &Path,
    attachment: &Attachment,
    store: &dyn KeyStore,
) -> Result<HostKey, KeyError> {
    let name = KeyName::of(path)?;
    match store.read(&name)? {
        None => Err(KeyError::NoneKept(path.to_path_buf())),
        Some(key) if key.id() == attachment.host_id => Ok(key),
        Some(key) => Err(KeyError::AnotherHost {
            path: path.to_path_buf(),
            found: key.id(),
            host_id: attachment.host_id.clone(),
        }),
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
    /// A key is named by the absolute path of its `host.toml`, and this
    /// path is not absolute.
    RelativePath(PathBuf),
    /// The operating system, by its name, has no credential store weir
    /// keeps a key in.
    NoStore(String),
    /// The keychain at the path is not there, or its path cannot be given
    /// to `security`.
    NoKeychain(PathBuf),
    /// The credential store kept a key without error, and then gave
    /// another key, or none, under the name of the `host.toml` at the path.
    NotGivenBack(PathBuf),
    /// The credential store keeps no key for the `host.toml` at the path.
    NoneKept(PathBuf),
    /// The key kept for the `host.toml` at the path is of another host than
    /// the one it names.
    AnotherHost {
        /// The `host.toml`.
        path: PathBuf,
        /// The id of the key the store keeps.
        found: String,
        /// The `host_id` the `host.toml` names.
        host_id: String,
    },
    /// A run of the credential store failed: the run, and why, with no
    /// byte of its input or output.
    Store {
        /// The run, as `security add-generic-password`.
        run: String,
        /// Why it failed: its exit, or what kept it from running.
        why: String,
    },
}

impl fmt::Display for KeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KeyError::Random(error) => write!(
                f,
                "the operating system's random source gave no bytes for a host's key: {error}"
            ),
            KeyError::RelativePath(path) => write!(
                f,
                "{} is not an absolute path: a host's key is named by the absolute path of its host.toml",
                path.display()
            ),
            KeyError::NoStore(os) => write!(
                f,
                "{os} has no credential store that weir keeps a host's key in: weir keeps it in the macOS keychain alone"
            ),
            KeyError::NoKeychain(path) => write!(
                f,
                "{} is no keychain that weir can give to security",
                path.display()
            ),
            KeyError::Store { run, why } => write!(f, "{run} {why}"),
            KeyError::NotGivenBack(path) => write!(
                f,
                "the credential store kept the key of {} and did not give the same key back, so no attach is sent",
                path.display()
            ),
            KeyError::NoneKept(path) => write!(
                f,
                "the credential store keeps no host's key for {}: attach the host again",
                path.display()
            ),
            KeyError::AnotherHost {
                path,
                found,
                host_id,
            } => write!(
                f,
                "the key kept for {} is of the host {found}, and the file names {host_id}",
                path.display()
            ),
        }
    }
}

impl std::error::Error for KeyError {}
