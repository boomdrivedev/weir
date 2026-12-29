//! The host's key: an Ed25519 key pair made on the host
//! (a-hosts-identity-is-a-key-pair-made-on-the-host), the host id derived
//! from its public half, and the name under which the credential store
//! keeps its private half: the macOS keychain, or on Linux a credential
//! that the user's `systemd-creds` encrypts
//! (the-hosts-key-is-kept-only-in-the-hosts-credential-store). Which key an
//! attach sends, and when a new one is kept, is the flow's,
//! [`crate::attach_machine`].

use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use ed25519_dalek::{Signer, SigningKey};
use sha2::{Digest, Sha256};
use weir_bounded::{span, Halt};
use zeroize::Zeroizing;

use crate::attachment::Attachment;
use crate::keychain::KeyStore;
use crate::secret::{NamePart, MOST_SECRET_BYTES};
use crate::systemd::SystemdCreds;

/// The least systemd whose `systemd-creds` keeps a user's credential.
const LEAST: u32 = SystemdCreds::LEAST;

/// A host's key. Its private half is wiped from memory when it is dropped,
/// and its debug output shows only the host's id
/// (a-hosts-identity-is-a-key-pair-made-on-the-host).
#[derive(Clone)]
pub struct HostKey(SigningKey);

impl HostKey {
    /// Makes a new key from 32 bytes of the operating system's random
    /// source.
    pub fn make() -> Result<HostKey, KeyError> {
        let mut bytes = Zeroizing::new([0u8; 32]);
        getrandom::fill(bytes.as_mut()).map_err(|error| KeyError::Random(error.to_string()))?;
        Ok(HostKey::from_bytes(&bytes))
    }

    /// The key whose private half is `bytes`.
    pub(crate) fn from_bytes(bytes: &[u8; 32]) -> HostKey {
        HostKey(SigningKey::from_bytes(bytes))
    }

    /// The key's 32-byte public half.
    pub fn public(&self) -> [u8; 32] {
        self.0.verifying_key().to_bytes()
    }

    /// The host's id: `hst-` followed by the first 32 lowercase hex digits
    /// of the SHA-256 digest of the public half. The Worker derives the id
    /// the same way, so weir knows it before the host attaches.
    pub fn id(&self) -> String {
        host_id_of(&self.public())
    }

    /// The key's Ed25519 signature over `message`.
    pub(crate) fn sign(&self, message: &[u8]) -> [u8; 64] {
        self.0.sign(message).to_bytes()
    }

    /// The private half as 64 lowercase hex digits, the form the credential
    /// store keeps, in memory that is wiped when dropped.
    pub(crate) fn secret_hex(&self) -> Zeroizing<String> {
        let bytes = Zeroizing::new(self.0.to_bytes());
        let mut text = Zeroizing::new(String::with_capacity(64));
        for byte in bytes.iter() {
            text.push(char::from_digit(u32::from(byte >> 4), 16).unwrap_or('0'));
            text.push(char::from_digit(u32::from(byte & 0xf), 16).unwrap_or('0'));
        }
        text
    }

    /// The key whose private half is the 64 hex digits in `text`, or
    /// `None` if `text` is not 64 hex digits.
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
    /// Whether the two are the same key.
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

/// The credential store's service name for every host's key.
pub const SERVICE: &str = "weir-attach";

/// The name under which the credential store keeps a host's key: the
/// service `weir-attach`, and as the account, the lowercase hex SHA-256
/// digest of the absolute path of its `host.toml`. Every tool that reads
/// the same `host.toml` therefore finds the same key from the path alone
/// (a-hosts-key-is-kept-under-the-path-of-its-host-toml).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyName {
    path: PathBuf,
    account: String,
}

impl KeyName {
    /// The name of the key for the `host.toml` at `path`. The path must be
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

    /// The account: the hex digest of the path.
    pub fn account(&self) -> &str {
        &self.account
    }

    /// The name of its credential on Linux, `weir-attach.<account>`.
    pub fn credential(&self) -> String {
        format!("{SERVICE}.{}", self.account)
    }

    /// The path of the `host.toml` whose key it names.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// The raw bytes of a path, as the operating system stores them.
pub(crate) fn path_bytes(path: &Path) -> Vec<u8> {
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

/// The key for a call made under the attachment in the `host.toml` at
/// `path`: the key the store keeps for the path. It is refused when no key
/// is kept, or when the key's id is not the attachment's `host_id`. The
/// read ends at `halt`, as [`KeyStore::read`] says.
pub async fn key_of(
    path: &Path,
    attachment: &Attachment,
    store: &dyn KeyStore,
    halt: &Halt,
) -> Result<HostKey, KeyError> {
    let name = KeyName::of(path)?;
    match store.read(&name, halt).await? {
        None => Err(KeyError::NoneKept(path.to_path_buf())),
        Some(key) if key.id() == attachment.host_id => Ok(key),
        Some(key) => Err(KeyError::AnotherHost {
            path: path.to_path_buf(),
            found: key.id(),
            host_id: attachment.host_id.clone(),
        }),
    }
}

/// The host's id for the 32-byte public half `public` of its key: `hst-`
/// followed by the first 32 lowercase hex digits of its SHA-256 digest.
pub fn host_id_of(public: &[u8; 32]) -> String {
    let digest = Sha256::digest(public);
    let mut id = String::from("hst-");
    for byte in &digest[..16] {
        id.push_str(&format!("{byte:02x}"));
    }
    id
}

/// Why weir could not make, store or read a host's key, or name, keep or
/// read a tool's secret. One type serves both, as both are kept in one
/// credential store through the same runs
/// (weir-attach-keeps-a-tools-secret-under-its-folder-its-tool-and-its-name).
/// No error contains any byte of a key or of a secret
/// (no-record-of-weirs-holds-a-secret).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyError {
    /// The operating system's random source returned no bytes.
    Random(String),
    /// A key is named by the absolute path of its `host.toml`, and this
    /// path is relative.
    RelativePath(PathBuf),
    /// The named operating system has no credential store that weir keeps
    /// a host's key or a tool's secret in.
    NoStore(String),
    /// On Linux, `systemd-creds` could not be run. It holds why.
    NoSystemdCreds(String),
    /// On Linux, `systemd-creds` is of the systemd version it holds, older
    /// than [`crate::SystemdCreds::LEAST`].
    OldSystemd(u32),
    /// On Linux, `systemd-creds --version` named no systemd version.
    NoSystemdVersion,
    /// No keychain exists at the path, or the path cannot be passed to
    /// `security`.
    NoKeychain(PathBuf),
    /// The credential store accepted a key without error but then returned
    /// a different key, or none, for the `host.toml` at the path.
    NotGivenBack(PathBuf),
    /// The credential store keeps no key for the `host.toml` at the path.
    NoneKept(PathBuf),
    /// The key kept for the `host.toml` at the path belongs to a different
    /// host than the one the file names.
    AnotherHost {
        /// The `host.toml`.
        path: PathBuf,
        /// The id of the key in the store.
        found: String,
        /// The `host_id` that the `host.toml` names.
        host_id: String,
    },
    /// A tool's secret is named by the absolute path of the tool's folder,
    /// and this path is relative.
    RelativeFolder(PathBuf),
    /// A tool's name or a secret's name is not 1 to 32 lowercase ASCII
    /// letters, digits and hyphens with a letter first.
    SecretName {
        /// Which name it is.
        part: NamePart,
        /// The name given.
        given: String,
    },
    /// A secret of this many bytes: none, or more than
    /// [`crate::MOST_SECRET_BYTES`].
    SecretLength(usize),
    /// The credential store accepted a tool's secret without error but then
    /// gave another secret back, or none, under its name.
    SecretNotGivenBack {
        /// The tool's folder.
        folder: PathBuf,
        /// The tool's name.
        tool: String,
        /// The secret's name.
        name: String,
    },
    /// A run of the credential store's program failed. The error names the
    /// run and the reason, and contains none of its input or output.
    Store {
        /// The run, such as `security add-generic-password`.
        run: String,
        /// Why it failed: its exit status, or what stopped it from running.
        why: String,
    },
    /// A run for a read of the host's key was still going at its limit, and
    /// was ended. The failure passes, so a later read may succeed.
    Stopped {
        /// The run, such as `systemd-creds decrypt`.
        run: String,
        /// The limit it ran to, [`crate::KEY_READ_FOR`].
        limit: Duration,
    },
    /// On macOS, a run that reads a tool's secret was still going at its
    /// limit, and was ended: the keychain did not answer, and may be locked.
    /// It says nothing of whether a secret is kept, so a caller makes no new
    /// one on it. The failure passes, so a later read may succeed.
    SecretNotRead {
        /// The run, `security find-generic-password`.
        run: String,
        /// The limit it ran to, [`crate::KEY_READ_FOR`].
        limit: Duration,
    },
    /// On macOS, a run that keeps a tool's secret, or that reads it back,
    /// was still going at its limit, and was ended: the keychain did not
    /// answer, and may be locked. The secret may have been kept or not,
    /// which the next keep or read finds out.
    SecretMaybeKept {
        /// The run, such as `security add-generic-password`.
        run: String,
        /// The limit it ran to, [`crate::KEY_READ_FOR`].
        limit: Duration,
    },
    /// A run for a read of the host's key, or for a keep or a read of a
    /// tool's secret, was ended by its caller's halt, or was not begun, as the halt was set before it.
    Halted {
        /// The run, such as `systemd-creds decrypt`.
        run: String,
    },
}

impl KeyError {
    /// Whether the failure passes, so that a later read or keep may
    /// succeed: one stopped at its limit or by its caller's halt.
    pub(crate) fn passes(&self) -> bool {
        matches!(
            self,
            KeyError::Stopped { .. }
                | KeyError::SecretNotRead { .. }
                | KeyError::SecretMaybeKept { .. }
                | KeyError::Halted { .. }
        )
    }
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
                "{os} has no credential store that weir keeps a host's key or a tool's secret in: weir keeps them in the macOS keychain, or on Linux as credentials that systemd-creds encrypts"
            ),
            KeyError::NoSystemdCreds(why) => write!(
                f,
                "systemd-creds could not be run ({why}): on Linux weir keeps a host's key and a tool's secret as credentials that systemd-creds of systemd {LEAST} or later encrypts"
            ),
            KeyError::OldSystemd(found) => write!(
                f,
                "systemd-creds is of systemd {found}: on Linux weir keeps a host's key and a tool's secret as credentials that systemd-creds of systemd {LEAST} or later encrypts"
            ),
            KeyError::NoSystemdVersion => write!(
                f,
                "systemd-creds --version names no systemd version: on Linux weir keeps a host's key and a tool's secret as credentials that systemd-creds of systemd {LEAST} or later encrypts"
            ),
            KeyError::NoKeychain(path) => write!(
                f,
                "{} is no keychain that weir can give to security",
                path.display()
            ),
            KeyError::Store { run, why } => write!(f, "{run} {why}"),
            KeyError::Stopped { run, limit } => write!(
                f,
                "{run} was still going after {}, the most a read of the host's key may take, and was stopped",
                span(*limit)
            ),
            KeyError::SecretNotRead { run, limit } => write!(
                f,
                "the keychain did not answer {run} within {}, and the run was ended: the keychain may be locked, and whether it keeps the tool's secret is not known",
                span(*limit)
            ),
            KeyError::SecretMaybeKept { run, limit } => write!(
                f,
                "the keychain did not answer {run} within {}, and the run was ended: the keychain may be locked, and the tool's secret may have been kept or not, which the next keep or read finds out",
                span(*limit)
            ),
            KeyError::Halted { run } => write!(f, "{run} was stopped as its caller asked"),
            KeyError::NotGivenBack(path) => write!(
                f,
                "the credential store kept the key of {} and did not give the same key back",
                path.display()
            ),
            KeyError::NoneKept(path) => write!(
                f,
                "the credential store keeps no host's key for {}: attach the host again",
                path.display()
            ),
            KeyError::RelativeFolder(folder) => write!(
                f,
                "{} is not an absolute path: a tool's secret is named by the absolute path of the tool's folder",
                folder.display()
            ),
            KeyError::SecretName { part, given } => write!(
                f,
                "{given:?} is no {part}: a tool's name and a secret's name are each 1 to 32 lowercase ASCII letters, digits and hyphens, the first a letter"
            ),
            KeyError::SecretLength(length) => write!(
                f,
                "a secret of {length} bytes: a tool's secret holds 1 to {MOST_SECRET_BYTES} bytes"
            ),
            KeyError::SecretNotGivenBack { folder, tool, name } => write!(
                f,
                "the credential store kept the secret {name} of the tool {tool} in {} and did not give the same secret back",
                folder.display()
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
