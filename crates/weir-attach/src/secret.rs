//! A tool's named secret, such as a person's sign-in to a service that the
//! tool reads, kept beside the host's key in the host's credential store
//! and given back to that tool alone
//! (weir-attach-keeps-a-tools-secret-under-its-folder-its-tool-and-its-name,
//! the-hosts-key-is-kept-only-in-the-hosts-credential-store).
//!
//! A secret is named by three parts that its caller gives: the absolute
//! path of the tool's folder, the tool's name and the secret's name. The
//! crate reads no environment variable to find any of them
//! (no-crate-keeps-state-or-outlives-its-call). A secret is 1 to
//! [`MOST_SECRET_BYTES`] bytes, held in memory that is wiped when it
//! drops, and no error or debug form holds a byte of one
//! (no-record-of-weirs-holds-a-secret).
//!
//! [`secret_store_for`] gives the store of each operating system: the
//! macOS keychain, reached through `/usr/bin/security` alone
//! (the-hosts-key-is-read-through-macos-own-security), or on Linux a
//! credential that the user's `systemd-creds` of systemd 256 or later
//! encrypts, as for the host's key
//! (weir-attach-keeps-a-hosts-key-on-linux-beside-its-host-toml). Any other
//! operating system keeps no secret. Each keep is read back before a tool
//! relies on it, through [`keep_secret_and_read_back`].
//!
//! In the macOS keychain each keep and each read is one run of `security`
//! through the child call that the caller gives ([`Runs`]), as a read of
//! the host's key is: awaited, and ended at [`crate::KEY_READ_FOR`] or the
//! caller's halt, so a locked keychain holds no tool up for ever. On Linux
//! each run is waited on to its end.

use std::fmt;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use sha2::{Digest, Sha256};
use weir_bounded::Halt;
use zeroize::Zeroizing;

use crate::key::{path_bytes, KeyError, SERVICE};
use crate::keychain::Keychain;
use crate::runs::Runs;
use crate::systemd::SystemdCreds;

/// The most bytes a secret holds. The macOS keychain keeps a secret in
/// base64 on one line of `security -i`, which reads 4096 bytes of a line
/// whole, and Linux takes the same bound, so a secret is kept on both or on
/// neither.
pub const MOST_SECRET_BYTES: usize = 2048;

/// The most characters of a tool's name or a secret's name.
const MOST_NAME_CHARS: usize = 32;

/// Which part of a secret's name a refusal is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NamePart {
    /// The tool's name.
    Tool,
    /// The secret's name.
    Secret,
}

impl fmt::Display for NamePart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            NamePart::Tool => "tool's name",
            NamePart::Secret => "secret's name",
        })
    }
}

/// The name under which the credential store keeps a tool's secret: the
/// tool's folder, the tool's name and the secret's name. On macOS its
/// keychain service is `weir-attach.<tool>.<name>` and its account the
/// lowercase hex SHA-256 digest of the folder's path. On Linux its
/// credential is `weir-attach.<tool>.<name>`, in `credstore.encrypted`
/// inside the folder. No name holds a dot, so the service splits one way
/// only, and none is the name of a host's key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecretName {
    folder: PathBuf,
    tool: String,
    name: String,
    account: String,
}

impl SecretName {
    /// The name of the secret `name` of the tool `tool` whose folder is
    /// `folder`. The folder must be absolute; the tool's name and the
    /// secret's name are each 1 to 32 lowercase ASCII letters, digits and
    /// hyphens, the first a letter. weir does not resolve the folder, so a
    /// tool gives the same path each time.
    pub fn of(folder: &Path, tool: &str, name: &str) -> Result<SecretName, KeyError> {
        if !folder.is_absolute() {
            return Err(KeyError::RelativeFolder(folder.to_path_buf()));
        }
        for (part, given) in [(NamePart::Tool, tool), (NamePart::Secret, name)] {
            if !is_a_name(given) {
                return Err(KeyError::SecretName {
                    part,
                    given: given.to_string(),
                });
            }
        }
        let digest = Sha256::digest(path_bytes(folder));
        let account = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        Ok(SecretName {
            folder: folder.to_path_buf(),
            tool: tool.to_string(),
            name: name.to_string(),
            account,
        })
    }

    /// The keychain's service, `weir-attach.<tool>.<name>`.
    pub fn service(&self) -> String {
        format!("{SERVICE}.{}.{}", self.tool, self.name)
    }

    /// The account: the hex digest of the folder's path.
    pub fn account(&self) -> &str {
        &self.account
    }

    /// The name of its credential on Linux, `weir-attach.<tool>.<name>`.
    pub fn credential(&self) -> String {
        self.service()
    }

    /// The tool's folder.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// The tool's name.
    pub fn tool(&self) -> &str {
        &self.tool
    }

    /// The secret's name.
    pub fn name(&self) -> &str {
        &self.name
    }
}

/// Whether `given` is 1 to 32 lowercase ASCII letters, digits and hyphens,
/// the first a letter.
fn is_a_name(given: &str) -> bool {
    let bytes = given.as_bytes();
    !bytes.is_empty()
        && bytes.len() <= MOST_NAME_CHARS
        && bytes[0].is_ascii_lowercase()
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'-')
}

/// A tool's secret: 1 to [`MOST_SECRET_BYTES`] bytes of any value, in
/// memory that is wiped when it drops. Its debug form is `Secret(..)`.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(Zeroizing<Vec<u8>>);

impl Secret {
    /// The secret of `bytes`, refused where it holds none or more than
    /// [`MOST_SECRET_BYTES`]. A refused secret's bytes are wiped.
    pub fn new(bytes: impl Into<Zeroizing<Vec<u8>>>) -> Result<Secret, KeyError> {
        let bytes = bytes.into();
        if bytes.is_empty() || bytes.len() > MOST_SECRET_BYTES {
            return Err(KeyError::SecretLength(bytes.len()));
        }
        Ok(Secret(bytes))
    }

    /// The secret's bytes.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// The secret in standard base64 with padding, the form the macOS
    /// keychain keeps, in memory that is wiped.
    pub(crate) fn to_base64(&self) -> Zeroizing<String> {
        Zeroizing::new(STANDARD.encode(self.0.as_slice()))
    }

    /// The secret whose standard base64 is `text`, less the end of its
    /// line, or `None` where `text` does not decode to 1 to
    /// [`MOST_SECRET_BYTES`] bytes.
    pub(crate) fn from_base64(text: &[u8]) -> Option<Secret> {
        let text = text.strip_suffix(b"\n").unwrap_or(text);
        let bytes = Zeroizing::new(STANDARD.decode(text).ok()?);
        Secret::new(bytes).ok()
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(..)")
    }
}

/// A store that keeps one tool's secret under each name: the macOS
/// keychain, or on Linux the user's `systemd-creds`. It is `Send` and
/// `Sync`, as a [`crate::KeyStore`] is. Its methods are named apart from a
/// key's, so a type that is both stores calls each with no qualified path.
/// Each gives a boxed future, so a store stays a trait object.
pub trait SecretStore: Send + Sync {
    /// Keeps `secret` under `name`, replacing any secret already there. The
    /// keychain's run ends at its limit, as [`KeyError::SecretMaybeKept`],
    /// or at `halt`, as [`KeyError::Halted`]: after either, the secret may
    /// have been kept or not, which the next keep or read finds out.
    fn keep_secret<'a>(
        &'a self,
        name: &'a SecretName,
        secret: &'a Secret,
        halt: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<(), KeyError>> + Send + 'a>>;

    /// The secret kept under `name`. `Ok(None)` when there is none, which
    /// is not an error. The keychain's run ends at its limit, as
    /// [`KeyError::SecretNotRead`], or at `halt`, as [`KeyError::Halted`],
    /// and neither says that there is none.
    fn read_secret<'a>(
        &'a self,
        name: &'a SecretName,
        halt: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<Option<Secret>, KeyError>> + Send + 'a>>;
}

/// Keeps `secret` under `name` in `store`, then reads it back, and refuses
/// where the store gives another secret or none, so a store that cuts or
/// drops a secret is found before its tool relies on it. A read back that
/// its limit ended leaves the keep unproven, so it fails as a keep's limit
/// does, with [`KeyError::SecretMaybeKept`].
pub async fn keep_secret_and_read_back(
    name: &SecretName,
    secret: &Secret,
    store: &dyn SecretStore,
    halt: &Halt,
) -> Result<(), KeyError> {
    store.keep_secret(name, secret, halt).await?;
    match store.read_secret(name, halt).await {
        Ok(Some(read)) if read == *secret => Ok(()),
        Err(KeyError::SecretNotRead { run, limit }) => {
            Err(KeyError::SecretMaybeKept { run, limit })
        }
        Err(error) => Err(error),
        Ok(_) => Err(KeyError::SecretNotGivenBack {
            folder: name.folder().to_path_buf(),
            tool: name.tool().to_string(),
            name: name.name().to_string(),
        }),
    }
}

/// The store of a tool's secrets for the operating system `os`, spelled as
/// `std::env::consts::OS` spells it: the keychain for `macos`, and the
/// user's `systemd-creds` for `linux`, refused where it is older than
/// systemd 256 or cannot be run. Any other operating system is refused by
/// name, so no secret is ever kept anywhere else
/// (the-hosts-key-is-kept-only-in-the-hosts-credential-store). The keychain
/// keeps and reads each secret through `runs`, its caller's child call.
pub fn secret_store_for(os: &str, runs: Arc<dyn Runs>) -> Result<Box<dyn SecretStore>, KeyError> {
    match os {
        "macos" => Ok(Box::new(Keychain::default_keychain().secrets(runs))),
        "linux" => Ok(Box::new(SystemdCreds::for_user()?)),
        other => Err(KeyError::NoStore(other.to_string())),
    }
}

/// The store of a tool's secrets for the operating system this runs on, as
/// [`secret_store_for`] gives it.
pub fn secret_store(runs: Arc<dyn Runs>) -> Result<Box<dyn SecretStore>, KeyError> {
    secret_store_for(std::env::consts::OS, runs)
}
