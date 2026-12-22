//! Each drive's join at the host's attach: the proof that each drive's id
//! key signs over the drive's id and the joining Account's id, which the
//! host gives with the drive's id and name
//! (a-drive-keeps-the-id-it-was-made-with-for-life,
//! the-first-run-offers-to-join-each-drive-the-machine-keeps). The host
//! makes the proof; a tool that carries it signs nothing of it
//! (a-carried-act-counts-only-by-its-makers-own-signature).

use std::fmt;
use std::path::Path;

use weir_drive_id::{act, is_host_drive_id, JoinProof};

use crate::drives::{read_host_drives, read_own_drives, HOST_TOML};
use crate::id_key::{IdKeyError, IdKeyName, IdKeyStore};

/// A drive of the host's own `host.toml` that no account holds, and its
/// proof of the join, or why it cannot join.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveJoin {
    /// The drive's id.
    pub drive: String,
    /// The drive's name, where its file gives one.
    pub name: Option<String>,
    /// The proof of the drive's join to the Account, or why it cannot
    /// join.
    pub join: Result<JoinProof, CannotJoin>,
}

/// Why a drive of the host cannot join an Account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CannotJoin {
    /// The drive's id is no host's drive's id, so no id key gives it: a
    /// drive made before weir kept each drive's id key.
    NoHostDrive,
    /// The host's credential store keeps no id key for the drive.
    NoKeyKept,
    /// The id key kept for the drive gives another drive's id.
    AnotherKey {
        /// The id that the kept key gives.
        gives: String,
    },
}

impl fmt::Display for CannotJoin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CannotJoin::NoHostDrive => write!(
                f,
                "its id is no host's drive's id, which a drive's id key gives, so it cannot join"
            ),
            CannotJoin::NoKeyKept => write!(
                f,
                "the host's credential store keeps no id key for it, so it cannot join"
            ),
            CannotJoin::AnotherKey { gives } => write!(
                f,
                "the id key kept for it gives the drive's id {gives}, so it cannot join"
            ),
        }
    }
}

/// The proof of each drive's join to the Account `account`, for the
/// folder `folder` of the host's `host.toml` files, which must be an
/// absolute path: each drive that the list of the host's drives gives with
/// no account, in its order, with its id, its name and either the proof
/// that its id key kept in `store` signs, or why it cannot join. It reads
/// no key for a drive that an account's `host.toml` lists.
///
/// It refuses an Account's id that forms no act and a host's own
/// `host.toml` that does not read, each before it reads any key, and any
/// run of the store that fails.
pub fn join_proofs(
    folder: &Path,
    account: &str,
    store: &dyn IdKeyStore,
) -> Result<Vec<DriveJoin>, IdKeyError> {
    // The act's other field takes any text, so this holds the Account's
    // id alone to the act's rule.
    act("", account)?;
    if !folder.is_absolute() {
        return Err(IdKeyError::RelativeFolder(folder.to_path_buf()));
    }
    let own = folder.join(HOST_TOML);
    read_own_drives(&own)?;
    let listed = read_host_drives(folder)?;
    let mut joins = Vec::new();
    for drive in listed.drives.iter().filter(|drive| drive.account.is_none()) {
        let join = if is_host_drive_id(&drive.id) {
            let name = IdKeyName::of(&own, &drive.id)?;
            match store.read_id_key(&name)? {
                None => Err(CannotJoin::NoKeyKept),
                Some(key) if key.id() != drive.id => {
                    Err(CannotJoin::AnotherKey { gives: key.id() })
                }
                Some(key) => Ok(key.sign_join(account)?),
            }
        } else {
            Err(CannotJoin::NoHostDrive)
        };
        joins.push(DriveJoin {
            drive: drive.id.clone(),
            name: drive.name.clone(),
            join,
        });
    }
    Ok(joins)
}

/// Deletes the id key of each drive that an account's `host.toml` lists
/// and whose id is a host's drive's id, for the folder `folder` of the
/// host's `host.toml` files, which must be an absolute path, and answers
/// the drives whose key `store` held. It asks the store nothing for a
/// drive that the cloud made. The writer of an account's `host.toml` calls
/// it after each write: once the Account's file lists the drive, its key
/// has done its work (a-drive-keeps-the-id-it-was-made-with-for-life).
pub fn forget_joined_id_keys(
    folder: &Path,
    store: &dyn IdKeyStore,
) -> Result<Vec<String>, IdKeyError> {
    if !folder.is_absolute() {
        return Err(IdKeyError::RelativeFolder(folder.to_path_buf()));
    }
    let own = folder.join(HOST_TOML);
    let listed = read_host_drives(folder)?;
    let mut forgotten = Vec::new();
    for drive in &listed.drives {
        if drive.account.is_none() || !is_host_drive_id(&drive.id) {
            continue;
        }
        if store.delete_id_key(&IdKeyName::of(&own, &drive.id)?)? {
            forgotten.push(drive.id.clone());
        }
    }
    Ok(forgotten)
}
