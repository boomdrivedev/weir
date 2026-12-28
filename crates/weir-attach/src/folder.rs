//! The one folder of a host's `host.toml` files, which weir forms for every
//! tool: `weir` in the configuration home, from the values of
//! `XDG_CONFIG_HOME` and `HOME` that its caller gives
//! (a-hosts-attachment-lies-in-flumes-configuration-folder,
//! weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller).
//! The crate reads neither variable itself
//! (no-crate-keeps-state-or-outlives-its-call).
//!
//! The host's own `host.toml` lies at the folder's top, and each account's
//! at `accounts/<account id>/host.toml`. The folder's path names each
//! file's key (a-hosts-key-is-kept-under-the-path-of-its-host-toml), so
//! every tool that forms the folder here finds the same files and keys.

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::path::{Path, PathBuf};

use crate::drives::{ACCOUNTS, HOST_TOML};

/// The folder's name in the configuration home.
const NAME: &str = "weir";

/// The folder of a host's `host.toml` files, by its absolute path. It is a
/// path alone: the folder may not be there yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostFolder(PathBuf);

impl HostFolder {
    /// weir's folder, formed from the values of `XDG_CONFIG_HOME` and
    /// `HOME`, each `None` where the variable is not set: `weir` in
    /// `XDG_CONFIG_HOME` where that is an absolute path, else
    /// `.config/weir` in `HOME`. It is refused where neither is an absolute
    /// path.
    pub fn of(
        xdg_config_home: Option<&OsStr>,
        home: Option<&OsStr>,
    ) -> Result<HostFolder, FolderError> {
        let absolute =
            |value: Option<&OsStr>| value.map(PathBuf::from).filter(|path| path.is_absolute());
        absolute(xdg_config_home)
            .or_else(|| absolute(home).map(|home| home.join(".config")))
            .map(|config| HostFolder(config.join(NAME)))
            .ok_or_else(|| FolderError::NoConfigurationHome {
                xdg_config_home: xdg_config_home.map(OsStr::to_os_string),
                home: home.map(OsStr::to_os_string),
            })
    }

    /// The folder at `path`, taken whole, which must be absolute: a test's
    /// own, or the folder that a copy reads.
    pub fn at(path: &Path) -> Result<HostFolder, FolderError> {
        if !path.is_absolute() {
            return Err(FolderError::RelativePath(path.to_path_buf()));
        }
        Ok(HostFolder(path.to_path_buf()))
    }

    /// The folder's path, which each function that reads the host's drives
    /// takes.
    pub fn path(&self) -> &Path {
        &self.0
    }

    /// The path of the host's own `host.toml`, at the folder's top.
    pub fn own(&self) -> PathBuf {
        self.0.join(HOST_TOML)
    }

    /// The path of the folder that holds one folder for each account.
    pub fn accounts(&self) -> PathBuf {
        self.0.join(ACCOUNTS)
    }

    /// The path of the `host.toml` of the account `id`, which must be one
    /// or more letters, digits, `-` and `_`, so that it names one folder.
    pub fn account(&self, id: &str) -> Result<PathBuf, FolderError> {
        if !names_a_folder(id) {
            return Err(FolderError::NoAccount(id.to_string()));
        }
        Ok(self.accounts().join(id).join(HOST_TOML))
    }
}

/// Whether the account's id `id` names a folder: one or more letters,
/// digits, `-` and `_`.
pub(crate) fn names_a_folder(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

/// Why weir formed no folder, or no path in one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderError {
    /// Neither value gives a configuration home. It holds each as given.
    NoConfigurationHome {
        /// The value of `XDG_CONFIG_HOME`.
        xdg_config_home: Option<OsString>,
        /// The value of `HOME`.
        home: Option<OsString>,
    },
    /// The folder is given as this relative path.
    RelativePath(PathBuf),
    /// The account's id is not one that names a folder.
    NoAccount(String),
}

impl fmt::Display for FolderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let given = |value: &Option<OsString>| match value {
            Some(value) => format!("is {:?}", value.to_string_lossy()),
            None => "is not set".to_string(),
        };
        match self {
            FolderError::NoConfigurationHome {
                xdg_config_home,
                home,
            } => write!(
                f,
                "the host's configuration folder has no absolute path: XDG_CONFIG_HOME {}, and HOME {}",
                given(xdg_config_home),
                given(home)
            ),
            FolderError::RelativePath(path) => write!(
                f,
                "{} is not an absolute path: the folder of the host's host.toml files is given as one",
                path.display()
            ),
            FolderError::NoAccount(id) => write!(
                f,
                "{id:?} is no account's id that names a folder: it is one or more letters, digits, `-` and `_`"
            ),
        }
    }
}

impl std::error::Error for FolderError {}
