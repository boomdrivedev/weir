//! The host's drives: the host's own `host.toml`, which lists each drive
//! that no account holds and names the default drive, and the list of
//! every drive that the host keeps, read from the folder of the host's
//! `host.toml` files (host-toml-lists-every-drive-the-host-keeps,
//! weir-attach-lists-the-hosts-drives-and-takes-each-tools-drive).
//!
//! The folder holds the host's own `host.toml` at its top, and each
//! account's `host.toml` at `accounts/<account id>/host.toml`
//! (a-hosts-attachment-lies-in-flumes-configuration-folder). weir forms the
//! folder, as [`HostFolder`](crate::HostFolder), and the reads here take its
//! path.
//!
//! A drive of an account's file carries the stores that its table lists,
//! none where it gives none, and syncs those alone; a drive of the host's
//! own file alone syncs no store, and no drive syncs
//! [`LEDGER`](crate::LEDGER), whose copy follows the file's account
//! (a-store-syncs-with-its-object-while-host-toml-names-its-drive).

use std::io;
use std::path::{Path, PathBuf};

use crate::attachment::{drive_syncs, kind, read_attachment, texts, AttachmentError, Refusal};

/// The name of each `host.toml` of the folder: the host's own, at its top,
/// and each account's, in the account's folder under [`ACCOUNTS`].
pub const HOST_TOML: &str = "host.toml";

/// The folder, at the top of the folder of the host's files, that holds
/// one folder for each account, named for the account's id, each with its
/// `host.toml`.
pub const ACCOUNTS: &str = "accounts";

/// The format and major version that the host's own `host.toml` records
/// (every-record-names-its-format-and-major).
pub const OWN_FORMAT: &str = "weir-host-drives/1";

// The one form of a drive's id, which weir-drive-id owns, so the host's
// files and a store's opening take one form of id
// (a-rule-two-tools-apply-has-one-owner).
pub use weir_drive_id::is_drive_id;

/// The host's own `host.toml`: the default drive, and each drive that no
/// account holds (host-toml-lists-every-drive-the-host-keeps).
#[derive(Debug, Clone, PartialEq)]
pub struct OwnDrives {
    /// The id of the host's default drive, where the file names one.
    pub default_drive: Option<String>,
    /// Each drive that no account holds, in the file's order.
    pub drives: Vec<OwnDrive>,
    /// The tools' own top-level keys and their values, unchanged.
    pub tools: toml::Table,
}

/// A drive of the host's own `host.toml`: one that no account holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnDrive {
    /// The drive's id (a-drive-keeps-the-id-it-was-made-with-for-life).
    pub id: String,
    /// The drive's name, where the file gives one.
    pub name: Option<String>,
    /// The repositories that the drive keeps, each `<owner>/<name>`, in
    /// the file's order.
    pub repositories: Vec<String>,
}

/// Reads the host's own `host.toml` at `path`. Where no file is there, the
/// host lists no drive of its own: the result is `Ok(None)`, not an error.
/// A file that does not read is refused with every problem at once, each
/// naming the file and the key, in the order `format`, `default_drive`,
/// `drives`.
pub fn read_own_drives(path: &Path) -> Result<Option<OwnDrives>, AttachmentError> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(AttachmentError::Io {
                path: path.to_path_buf(),
                error,
            })
        }
    };
    parse_own(&text)
        .map(Some)
        .map_err(|refusals| AttachmentError::Refused {
            path: path.to_path_buf(),
            refusals,
        })
}

/// Parses `text` as the host's own `host.toml`, or gives every problem
/// with it.
pub(crate) fn parse_own(text: &str) -> Result<OwnDrives, Vec<Refusal>> {
    let mut table: toml::Table = match toml::from_str(text) {
        Ok(table) => table,
        Err(error) => {
            let reason = format!("is not TOML: {}", error.message());
            return Err(vec![Refusal::new("", reason)]);
        }
    };
    let mut refusals = Vec::new();
    match table.remove("format") {
        None => refusals.push(Refusal::new("format", "is missing")),
        Some(toml::Value::String(format)) if format == OWN_FORMAT => {}
        Some(toml::Value::String(format)) => refusals.push(Refusal::new(
            "format",
            format!("is `{format}`, and weir reads `{OWN_FORMAT}`"),
        )),
        Some(other) => refusals.push(Refusal::new(
            "format",
            format!("is {}, and weir reads text", kind(&other)),
        )),
    }
    let default_drive = match table.remove("default_drive") {
        None => None,
        Some(toml::Value::String(id)) if is_drive_id(&id) => Some(id),
        Some(toml::Value::String(id)) => {
            refusals.push(Refusal::new("default_drive", not_an_id(&id)));
            None
        }
        Some(other) => {
            refusals.push(Refusal::new(
                "default_drive",
                format!("is {}, and weir reads text", kind(&other)),
            ));
            None
        }
    };
    let drives = own_drives(table.remove("drives"), &mut refusals);
    if !refusals.is_empty() {
        return Err(refusals);
    }
    Ok(OwnDrives {
        default_drive,
        drives,
        tools: table,
    })
}

/// Parses the `drives` array of the host's own `host.toml`. Each drive is
/// a table with an `id`, an optional `name` and optional `repositories`,
/// and nothing else, and no two drives share an id.
fn own_drives(value: Option<toml::Value>, refusals: &mut Vec<Refusal>) -> Vec<OwnDrive> {
    let tables = match value {
        None => return Vec::new(),
        Some(toml::Value::Array(items)) => items,
        Some(other) => {
            refusals.push(Refusal::new(
                "drives",
                format!("is {}, and weir reads an array of tables", kind(&other)),
            ));
            return Vec::new();
        }
    };
    let mut drives: Vec<OwnDrive> = Vec::new();
    for (index, item) in tables.into_iter().enumerate() {
        let at = format!("drives[{index}]");
        let toml::Value::Table(mut table) = item else {
            refusals.push(Refusal::new(
                &at,
                format!("is {}, and a drive is a table", kind(&item)),
            ));
            continue;
        };
        let id = match table.remove("id") {
            Some(toml::Value::String(id)) if is_drive_id(&id) => {
                if drives.iter().any(|drive| drive.id == id) {
                    refusals.push(Refusal::new(
                        &format!("{at}.id"),
                        format!("is `{id}`, which an earlier drive of the file holds"),
                    ));
                    None
                } else {
                    Some(id)
                }
            }
            Some(toml::Value::String(id)) => {
                refusals.push(Refusal::new(&format!("{at}.id"), not_an_id(&id)));
                None
            }
            Some(other) => {
                refusals.push(Refusal::new(
                    &format!("{at}.id"),
                    format!("is {}, and weir reads text", kind(&other)),
                ));
                None
            }
            None => {
                refusals.push(Refusal::new(&format!("{at}.id"), "is missing"));
                None
            }
        };
        let name = match table.remove("name") {
            None => None,
            Some(toml::Value::String(name)) => Some(name),
            Some(other) => {
                refusals.push(Refusal::new(
                    &format!("{at}.name"),
                    format!("is {}, and weir reads text", kind(&other)),
                ));
                None
            }
        };
        let repositories = match table.remove("repositories").map(texts) {
            None => Vec::new(),
            Some(Ok(repositories)) => {
                let wrong: Vec<String> = repositories
                    .iter()
                    .filter(|repository| !is_repository(repository))
                    .map(|repository| format!("`{repository}`"))
                    .collect();
                if !wrong.is_empty() {
                    refusals.push(Refusal::new(
                        &format!("{at}.repositories"),
                        format!(
                            "holds {}, and a repository is `<owner>/<name>`",
                            wrong.join(", ")
                        ),
                    ));
                }
                repositories
            }
            Some(Err(reason)) => {
                refusals.push(Refusal::new(&format!("{at}.repositories"), reason));
                Vec::new()
            }
        };
        for key in table.keys() {
            refusals.push(Refusal::new(
                &format!("{at}.{key}"),
                "is no key of a drive of the host's own file, which holds `id`, `name` and `repositories` alone",
            ));
        }
        if let Some(id) = id {
            drives.push(OwnDrive {
                id,
                name,
                repositories,
            });
        }
    }
    drives
}

/// Why `text` is refused as a drive's id.
fn not_an_id(text: &str) -> String {
    format!("is `{text}`, and a drive's id is letters, digits, `-` and `_`")
}

/// Whether `text` is a repository: `<owner>/<name>`, each part one or more
/// of `A-Za-z0-9._-`, the form of the host calls' shared `repository`.
pub(crate) fn is_repository(text: &str) -> bool {
    let part = |part: &str| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    };
    text.split_once('/')
        .is_some_and(|(owner, name)| part(owner) && part(name))
}

/// The key of an account's `host.toml` that gives each drive's registered
/// repositories, under the drive's id
/// (the-host-link-carries-each-repositorys-id-and-earlier-names).
const REGISTERED_REPOSITORIES: &str = "registered_repositories";

/// Every drive that the host keeps, read from the folder that its caller
/// gives (host-toml-lists-every-drive-the-host-keeps).
#[derive(Debug)]
pub struct HostDrives {
    /// The host's own `host.toml`, at the top of the folder, read or not.
    pub own: PathBuf,
    /// Whether the host's own `host.toml` is there and reads. Where it is
    /// there and does not read, it is in [`HostDrives::unread`].
    pub own_read: bool,
    /// The id of the host's default drive, as the host's own file names it.
    pub default_drive: Option<String>,
    /// Each drive that the host keeps, each once: each account's drives,
    /// the accounts in the order of their folders' names and each file's
    /// drives in its order, then the host's own drives.
    pub drives: Vec<KeptDrive>,
    /// Each `host.toml` of the folder that does not read, with its
    /// refusals, in the order the files were read.
    pub unread: Vec<AttachmentError>,
}

/// A drive that the host keeps, as the list gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptDrive {
    /// The drive's id (a-drive-keeps-the-id-it-was-made-with-for-life).
    pub id: String,
    /// The drive's name, where its file gives one.
    pub name: Option<String>,
    /// The repositories that the drive keeps.
    pub repositories: Vec<Repository>,
    /// The account's `host.toml` that names the drive, where one does. A
    /// drive of the host's own file has none.
    pub account: Option<DriveAccount>,
}

/// A repository that a drive keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Repository {
    /// The repository's `<owner>/<name>`.
    pub address: String,
    /// The repository's earlier names, each `<owner>/<name>`
    /// (the-host-link-carries-each-repositorys-id-and-earlier-names).
    pub was: Vec<String>,
}

/// The account's `host.toml` that names a drive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveAccount {
    /// The account's `host.toml`.
    pub host_toml: PathBuf,
    /// The id of the account, as its file gives it.
    pub account_id: String,
    /// The stores that the cloud keeps for the drive, as the file gives
    /// them, none where the drive's table gives none.
    pub stores: Vec<String>,
}

impl KeptDrive {
    /// Whether the drive keeps `repository`, `<owner>/<name>`: where the
    /// address or an earlier name of one of its repositories is it, in any
    /// case, as GitHub names a repository
    /// (a-repository-keeps-its-drive-through-a-move-on-github).
    pub fn keeps(&self, repository: &str) -> bool {
        self.repositories.iter().any(|kept| {
            std::iter::once(&kept.address)
                .chain(&kept.was)
                .any(|name| name.eq_ignore_ascii_case(repository))
        })
    }

    /// Whether the store `store` of the drive syncs: where an account's
    /// `host.toml` names the drive and lists the store among its stores,
    /// and never for [`LEDGER`](crate::LEDGER), whose copy follows the
    /// account (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
    pub fn syncs(&self, store: &str) -> bool {
        self.account
            .as_ref()
            .is_some_and(|account| drive_syncs(&account.stores, store))
    }
}

/// The path of each account's `host.toml` in `folder`, whether or not the
/// file is there, in the order of the accounts' folders' names. Where
/// `accounts` is there and cannot be listed, it is refused, naming it.
pub(crate) fn account_files(folder: &Path) -> Result<Vec<PathBuf>, AttachmentError> {
    let accounts = folder.join(ACCOUNTS);
    let failed = |error: io::Error| AttachmentError::Io {
        path: accounts.clone(),
        error,
    };
    let mut names = Vec::new();
    match std::fs::read_dir(&accounts) {
        Ok(entries) => {
            for entry in entries {
                let entry = entry.map_err(failed)?;
                if entry.path().is_dir() {
                    names.push(entry.file_name());
                }
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(failed(error)),
    }
    names.sort();
    Ok(names
        .into_iter()
        .map(|name| accounts.join(name).join(HOST_TOML))
        .collect())
}

/// Lists every drive that the host keeps, from `folder`: each account's
/// `host.toml` at `accounts/<account id>/host.toml`, the accounts in the
/// order of their folders' names, then the host's own `host.toml` at the
/// folder's top. A file that is not there gives no drive. A file that does
/// not read gives no drive and is given in [`HostDrives::unread`], so a
/// host with one broken file keeps its other drives and no drive is passed
/// over in silence. Where `accounts` is there and cannot be listed, the
/// list is refused, naming it.
pub fn read_host_drives(folder: &Path) -> Result<HostDrives, AttachmentError> {
    let mut drives: Vec<KeptDrive> = Vec::new();
    let mut unread = Vec::new();
    let mut keep = |drive: KeptDrive| {
        if !drives.iter().any(|kept| kept.id == drive.id) {
            drives.push(drive);
        }
    };
    for host_toml in account_files(folder)? {
        match read_attachment(&host_toml) {
            Ok(Some(attachment)) => {
                for drive in &attachment.drives {
                    keep(KeptDrive {
                        id: drive.id.clone(),
                        name: drive.name.clone(),
                        repositories: registered(&attachment.tools, &drive.id),
                        account: Some(DriveAccount {
                            host_toml: host_toml.clone(),
                            account_id: attachment.account_id.clone(),
                            stores: drive.stores.clone(),
                        }),
                    });
                }
            }
            Ok(None) => {}
            Err(error) => unread.push(error),
        }
    }
    let own = folder.join(HOST_TOML);
    let mut default_drive = None;
    let mut own_read = false;
    match read_own_drives(&own) {
        Ok(Some(drives)) => {
            own_read = true;
            default_drive = drives.default_drive;
            for drive in drives.drives {
                keep(KeptDrive {
                    id: drive.id,
                    name: drive.name,
                    repositories: drive
                        .repositories
                        .into_iter()
                        .map(|address| Repository {
                            address,
                            was: Vec::new(),
                        })
                        .collect(),
                    account: None,
                });
            }
        }
        Ok(None) => {}
        Err(error) => unread.push(error),
    }
    Ok(HostDrives {
        own,
        own_read,
        default_drive,
        drives,
        unread,
    })
}

/// The repositories that an account's `registered_repositories` gives the
/// drive `drive`: an array of addresses, each with no earlier name, or a
/// table of each address to its record, whose `was` array gives its
/// earlier names (the-host-link-carries-each-repositorys-id-and-earlier-names).
/// Any other value gives the drive no repository.
fn registered(tools: &toml::Table, drive: &str) -> Vec<Repository> {
    let Some(value) = tools
        .get(REGISTERED_REPOSITORIES)
        .and_then(toml::Value::as_table)
        .and_then(|table| table.get(drive))
    else {
        return Vec::new();
    };
    if let Some(addresses) = value.as_array() {
        let addresses: Option<Vec<Repository>> = addresses
            .iter()
            .map(|address| {
                address.as_str().map(|address| Repository {
                    address: address.to_string(),
                    was: Vec::new(),
                })
            })
            .collect();
        return addresses.unwrap_or_default();
    }
    let Some(table) = value.as_table() else {
        return Vec::new();
    };
    table
        .iter()
        .map(|(address, record)| Repository {
            address: address.clone(),
            was: record
                .get("was")
                .and_then(toml::Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|earlier| earlier.as_str().map(str::to_string))
                .collect(),
        })
        .collect()
}
