//! The host's drives: the host's own `host.toml`, which lists each drive
//! that no account holds and names the default drive, and the list of
//! every drive that the host keeps, read from the folder that its caller
//! gives (host-toml-lists-every-drive-the-host-keeps,
//! weir-attach-lists-the-hosts-drives-and-takes-each-tools-drive).
//!
//! The folder holds the host's own `host.toml` at its top, and each
//! account's `host.toml` at `accounts/<account id>/host.toml`
//! (a-hosts-attachment-lies-in-flumes-configuration-folder). weir names no
//! folder of a host's: the caller gives it.

use std::io;
use std::path::Path;

use crate::attachment::{kind, texts, AttachmentError, Refusal};

/// The name of each `host.toml` of the folder: the host's own, at its top,
/// and each account's, in the account's folder under [`ACCOUNTS`].
pub const HOST_TOML: &str = "host.toml";

/// The folder, at the top of the folder that the caller gives, that holds
/// one folder for each account, named for the account's id, each with its
/// `host.toml`.
pub const ACCOUNTS: &str = "accounts";

/// The format and major version that the host's own `host.toml` records
/// (every-record-names-its-format-and-major).
pub const OWN_FORMAT: &str = "weir-host-drives/1";

/// Whether `text` is a drive's id: not empty, and each character an ASCII
/// letter, a digit, `-` or `_`. That is the set of characters LiveStore
/// allows in a store's id, so the host's files and a store's opening take
/// one form of id.
pub fn is_drive_id(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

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
fn parse_own(text: &str) -> Result<OwnDrives, Vec<Refusal>> {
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
