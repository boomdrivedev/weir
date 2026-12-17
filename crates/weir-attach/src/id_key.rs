//! A drive's id key in the host's credential store: the name it is kept
//! under, the store that keeps, reads and deletes it, and the one error of
//! the name, a drive's make, the proofs at the attach and the delete of a
//! joined drive's key (a-drive-keeps-the-id-it-was-made-with-for-life,
//! the-hosts-key-is-kept-only-in-the-hosts-credential-store).
//!
//! An id key is kept as the host's key is, beside it: on macOS in the
//! keychain through `/usr/bin/security` alone, and on Linux as a credential
//! that the user's `systemd-creds` encrypts, beside the host's own
//! `host.toml` (a-hosts-key-is-kept-under-the-path-of-its-host-toml,
//! the-hosts-key-is-read-through-macos-own-security,
//! weir-attach-keeps-a-hosts-key-on-linux-beside-its-host-toml). Its name
//! holds the drive's id, of letters, digits and `-` alone
//! (a-store-of-a-drive-is-named-by-its-store-and-its-drive). No error or
//! debug form holds a byte of a key (no-record-of-weirs-holds-a-secret).

use std::fmt;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};
use weir_drive_id::{is_host_drive_id, DriveIdKey, NoAct};

use crate::attachment::AttachmentError;
use crate::key::{path_bytes, KeyError};
use crate::keychain::Keychain;
use crate::systemd::SystemdCreds;

/// The start of the keychain's service, and of the Linux credential's
/// name, of every drive's id key: `weir-drive-key.<drive id>`. No host's
/// key or tool's secret begins with it.
pub const ID_KEY_SERVICE: &str = "weir-drive-key";

/// The name under which the credential store keeps a drive's id key: the
/// service `weir-drive-key.<drive id>`, and as the account, the lowercase
/// hex SHA-256 digest of the absolute path of the host's own `host.toml`,
/// as the host's key is named
/// (a-hosts-key-is-kept-under-the-path-of-its-host-toml). On Linux its
/// credential is `weir-drive-key.<drive id>`, in `credstore.encrypted`
/// beside that `host.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdKeyName {
    path: PathBuf,
    drive: String,
    account: String,
}

impl IdKeyName {
    /// The name of the id key of the drive `drive`, for the host's own
    /// `host.toml` at `path`. The path must be absolute, and the drive's id
    /// a host's drive's id.
    pub fn of(path: &Path, drive: &str) -> Result<IdKeyName, IdKeyError> {
        if !path.is_absolute() {
            return Err(IdKeyError::RelativePath(path.to_path_buf()));
        }
        if !is_host_drive_id(drive) {
            return Err(IdKeyError::NoHostDrive(drive.to_string()));
        }
        let digest = Sha256::digest(path_bytes(path));
        let account = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        Ok(IdKeyName {
            path: path.to_path_buf(),
            drive: drive.to_string(),
            account,
        })
    }

    /// The keychain's service, `weir-drive-key.<drive id>`.
    pub fn service(&self) -> String {
        format!("{ID_KEY_SERVICE}.{}", self.drive)
    }

    /// The account: the hex digest of the path of the host's own
    /// `host.toml`.
    pub fn account(&self) -> &str {
        &self.account
    }

    /// The name of its credential on Linux, `weir-drive-key.<drive id>`.
    pub fn credential(&self) -> String {
        self.service()
    }

    /// The path of the host's own `host.toml`.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The drive's id.
    pub fn drive(&self) -> &str {
        &self.drive
    }
}

/// A store that keeps one drive's id key under each name, beside the
/// host's key and each tool's secret: the macOS keychain, or on Linux the
/// user's `systemd-creds`. It is `Send` and `Sync`, as a
/// [`crate::KeyStore`] is. Its methods are named apart from a host's key's
/// and a secret's, so a type that is all three stores calls each with no
/// qualified path.
pub trait IdKeyStore: Send + Sync {
    /// Keeps `key` under `name`, replacing any key already there.
    fn keep_id_key(&self, name: &IdKeyName, key: &DriveIdKey) -> Result<(), KeyError>;

    /// The key kept under `name`. `Ok(None)` when there is none, which is
    /// not an error.
    fn read_id_key(&self, name: &IdKeyName) -> Result<Option<DriveIdKey>, KeyError>;

    /// Deletes the key kept under `name`, and answers whether one was
    /// there. A name that holds no key is no error.
    fn delete_id_key(&self, name: &IdKeyName) -> Result<bool, KeyError>;
}

/// The store of drives' id keys for the operating system `os`, spelled as
/// `std::env::consts::OS` spells it: the keychain for `macos`, and the
/// user's `systemd-creds` for `linux`, refused where it is older than
/// systemd 256 or cannot be run. Any other operating system is refused by
/// name, so no id key is ever kept anywhere else
/// (the-hosts-key-is-kept-only-in-the-hosts-credential-store).
pub fn id_key_store_for(os: &str) -> Result<Box<dyn IdKeyStore>, KeyError> {
    match os {
        "macos" => Ok(Box::new(Keychain::default_keychain())),
        "linux" => Ok(Box::new(SystemdCreds::for_user()?)),
        other => Err(KeyError::NoStore(other.to_string())),
    }
}

/// The store of drives' id keys for the operating system this runs on.
pub fn id_key_store() -> Result<Box<dyn IdKeyStore>, KeyError> {
    id_key_store_for(std::env::consts::OS)
}

/// Why weir could not name, keep, read or delete a drive's id key, make a
/// drive, or sign or forget a drive's join. Its words name what fails and
/// hold no byte of a key (no-record-of-weirs-holds-a-secret).
#[derive(Debug)]
pub enum IdKeyError {
    /// The credential store refused, or is none that weir keeps a key in.
    Store(KeyError),
    /// A `host.toml` does not read, or the host's own cannot be written.
    File(AttachmentError),
    /// An id key is named by the absolute path of the host's own
    /// `host.toml`, and this path is relative.
    RelativePath(PathBuf),
    /// The folder of the host's `host.toml` files is given as a relative
    /// path.
    RelativeFolder(PathBuf),
    /// The drive's id is no host's drive's id: no lower-case UUID of
    /// version 5.
    NoHostDrive(String),
    /// The operating system's random source gave no bytes for a drive's
    /// id key.
    Random(String),
    /// The drive's name is empty.
    EmptyName,
    /// A drive that the host keeps already has the name.
    NameTaken {
        /// The name.
        name: String,
        /// The id of the drive that has it.
        drive: String,
    },
    /// Each repository given that is not `<owner>/<name>`.
    Repositories(Vec<String>),
    /// The credential store kept a drive's id key without error, then gave
    /// another key back under its name, or none.
    NotGivenBack {
        /// The drive's id.
        drive: String,
    },
    /// The Account's id forms no act of a join.
    NoAct(NoAct),
}

impl fmt::Display for IdKeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IdKeyError::Store(error) => error.fmt(f),
            IdKeyError::File(error) => error.fmt(f),
            IdKeyError::RelativePath(path) => write!(
                f,
                "{} is not an absolute path: a drive's id key is named by the absolute path of the host's own host.toml",
                path.display()
            ),
            IdKeyError::RelativeFolder(folder) => write!(
                f,
                "{} is not an absolute path: the folder of the host's host.toml files is given as one",
                folder.display()
            ),
            IdKeyError::NoHostDrive(drive) => write!(
                f,
                "{drive} is no host's drive's id: a drive's id key gives its drive a lower-case UUID of version 5"
            ),
            IdKeyError::Random(error) => write!(
                f,
                "the operating system's random source gave no bytes for a drive's id key: {error}"
            ),
            IdKeyError::EmptyName => write!(f, "a drive's name is empty"),
            IdKeyError::NameTaken { name, drive } => write!(
                f,
                "the host keeps the drive {drive} named {name} already, and each of its drives has a name of its own"
            ),
            IdKeyError::Repositories(repositories) => write!(
                f,
                "{} is no repository: a repository is `<owner>/<name>`",
                repositories.join(", ")
            ),
            IdKeyError::NotGivenBack { drive } => write!(
                f,
                "the credential store kept the id key of the drive {drive} and did not give the same key back, so no drive is made"
            ),
            IdKeyError::NoAct(no_act) => no_act.fmt(f),
        }
    }
}

impl std::error::Error for IdKeyError {}

impl From<KeyError> for IdKeyError {
    fn from(error: KeyError) -> IdKeyError {
        IdKeyError::Store(error)
    }
}

impl From<AttachmentError> for IdKeyError {
    fn from(error: AttachmentError) -> IdKeyError {
        IdKeyError::File(error)
    }
}

impl From<NoAct> for IdKeyError {
    fn from(error: NoAct) -> IdKeyError {
        IdKeyError::NoAct(error)
    }
}
