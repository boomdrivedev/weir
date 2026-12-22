//! `host.toml`, the record of a host's attachment to the cloud, read and
//! written at the path the caller gives.
//!
//! The file records its format, the host's id, its account, the cloud's
//! origin and the drives the host serves, and holds no secret
//! (each-key-of-host-toml-names-what-it-holds). Those top-level keys are
//! weir's, and a drive's table holds `id`, `name` and `stores`, the stores
//! that the cloud keeps for the drive, and no other key. A drive holds the
//! stores that its table lists, and none where it gives no `stores`; weir
//! writes `stores` for each drive, `stores = []` where it holds none. Any
//! other top-level key belongs to a tool: reading returns it unchanged, and
//! writing puts it after weir's keys.
//!
//! A store of a drive syncs while the file names the drive and lists the
//! store, and the ledger's copy, [`LEDGER`] with the account's id in place
//! of a drive's, while the file names its account, whatever its drives
//! list (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
//! [`Attachment::syncs`] gives that one answer.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use crate::origin::Origin;

/// The format and major version that `host.toml` records
/// (every-record-names-its-format-and-major).
pub const FORMAT: &str = "weir-attachment/1";

/// The first line of every file that the attach writes. A file that does
/// not start with this line was written by a person or by a host's
/// configuration, and weir never overwrites it: the attach writes only
/// `host.toml`, and only a `host.toml` that it wrote itself.
pub const ATTACH_LINE: &str = "# Written by the host's attach: attach again to change it.";

/// The name of the store whose copy is the account's ledger. It opens with
/// the account's id in place of a drive's, and syncs while `host.toml`
/// names its account, never through a drive's stores
/// (the-ledgers-copy-opens-as-the-store-ledger-of-its-account,
/// a-store-syncs-with-its-object-while-host-toml-names-its-drive).
pub const LEDGER: &str = "ledger";

/// weir's own top-level keys in `host.toml`.
const OWN_KEYS: [&str; 5] = ["format", "host_id", "account_id", "cloud_origin", "drives"];

/// A host's attachment, as recorded in `host.toml`.
#[derive(Debug, Clone, PartialEq)]
pub struct Attachment {
    /// The host's id: `hst-` followed by 32 lowercase hex digits.
    pub host_id: String,
    /// The id of the account the host is attached to.
    pub account_id: String,
    /// The cloud's origin.
    pub cloud_origin: Origin,
    /// The drives the host serves, in the order the cloud listed them.
    pub drives: Vec<Drive>,
    /// The tools' own top-level keys and their values, unchanged.
    pub tools: toml::Table,
}

impl Attachment {
    /// Whether the store `name` of `scope` syncs through this file: for
    /// [`LEDGER`], whether `scope` is the file's account; for any other
    /// store, whether a drive of the file whose id is `scope` lists it
    /// (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
    pub fn syncs(&self, name: &str, scope: &str) -> bool {
        if name == LEDGER {
            return self.account_id == scope;
        }
        self.drives
            .iter()
            .any(|drive| drive.id == scope && drive_syncs(&drive.stores, name))
    }
}

/// A drive the host serves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drive {
    /// The drive's id.
    pub id: String,
    /// The drive's name, if the cloud gave one.
    pub name: Option<String>,
    /// The names of the stores that the cloud keeps for the drive, in the
    /// file's order. A drive whose table gives no `stores` holds none.
    pub stores: Vec<String>,
}

impl Drive {
    /// Whether the drive holds the store `store`: whether its `stores`
    /// names it.
    pub fn holds(&self, store: &str) -> bool {
        self.stores.iter().any(|name| name == store)
    }
}

/// Whether a drive whose stores are `stores` makes the store `name` sync:
/// where the stores list it and it is not [`LEDGER`], whose copy follows
/// the account and not a drive
/// (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
pub(crate) fn drive_syncs(stores: &[String], name: &str) -> bool {
    name != LEDGER && stores.iter().any(|store| store == name)
}

/// One problem with a `host.toml`: the key at fault, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// The key, written as `drives[0].id` for a key inside a drive. Empty
    /// when the problem is with the whole file.
    pub key: String,
    /// Why the key is refused.
    pub reason: String,
}

impl Refusal {
    pub(crate) fn new(key: &str, reason: impl Into<String>) -> Self {
        Self {
            key: key.to_string(),
            reason: reason.into(),
        }
    }
}

/// Why weir could not read or write a `host.toml`. Each variant names the
/// file.
#[derive(Debug)]
pub enum AttachmentError {
    /// The file, or its folder, could not be read or written.
    Io {
        /// The file.
        path: PathBuf,
        /// The I/O error.
        error: io::Error,
    },
    /// The file is not a valid attachment, or the attachment to write is
    /// not valid. Every problem is reported at once.
    Refused {
        /// The file.
        path: PathBuf,
        /// Each problem, in the order of weir's keys.
        refusals: Vec<Refusal>,
    },
    /// The file at the path does not start with [`ATTACH_LINE`], so weir
    /// leaves it alone.
    NotTheAttachs {
        /// The file.
        path: PathBuf,
    },
}

impl fmt::Display for AttachmentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AttachmentError::Io { path, error } => {
                write!(f, "{} cannot be read or written: {error}", path.display())
            }
            AttachmentError::Refused { path, refusals } => {
                let lines: Vec<String> = refusals
                    .iter()
                    .map(|refusal| {
                        if refusal.key.is_empty() {
                            format!("{}: {}", path.display(), refusal.reason)
                        } else {
                            format!("{}: {}: {}", path.display(), refusal.key, refusal.reason)
                        }
                    })
                    .collect();
                f.write_str(&lines.join("\n"))
            }
            AttachmentError::NotTheAttachs { path } => write!(
                f,
                "{} was not written by the host's attach, which writes only a file that begins with `{ATTACH_LINE}`, and is left as it is",
                path.display()
            ),
        }
    }
}

impl std::error::Error for AttachmentError {}

/// Reads the attachment at `path`. When no file is there, the host is not
/// attached: the result is `Ok(None)`, not an error. An invalid file is
/// refused with every problem at once, each naming the file and the key.
pub fn read_attachment(path: &Path) -> Result<Option<Attachment>, AttachmentError> {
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
    parse(&text)
        .map(Some)
        .map_err(|refusals| AttachmentError::Refused {
            path: path.to_path_buf(),
            refusals,
        })
}

/// Parses `text` as an attachment, or returns every problem with it.
pub(crate) fn parse(text: &str) -> Result<Attachment, Vec<Refusal>> {
    let mut table: toml::Table = match toml::from_str(text) {
        Ok(table) => table,
        Err(error) => {
            let reason = format!("is not TOML: {}", error.message());
            return Err(vec![Refusal::new("", reason)]);
        }
    };
    let mut refusals = Vec::new();
    let mut text_of = |key: &str| -> Option<String> {
        match table.remove(key) {
            None => {
                refusals.push(Refusal::new(key, "is missing"));
                None
            }
            Some(toml::Value::String(text)) => Some(text),
            Some(other) => {
                refusals.push(Refusal::new(
                    key,
                    format!("is {}, and weir reads text", kind(&other)),
                ));
                None
            }
        }
    };
    let format = text_of("format");
    let host_id = text_of("host_id");
    let account_id = text_of("account_id");
    let cloud_origin = text_of("cloud_origin");
    if let Some(format) = &format {
        if format != FORMAT {
            refusals.push(Refusal::new(
                "format",
                format!("is `{format}`, and weir reads `{FORMAT}`"),
            ));
        }
    }
    if let Some(host_id) = &host_id {
        if !is_host_id(host_id) {
            refusals.push(Refusal::new(
                "host_id",
                format!("is `{host_id}`, and a host's id is `hst-` and 32 lowercase hex digits"),
            ));
        }
    }
    if account_id.as_deref() == Some("") {
        refusals.push(Refusal::new("account_id", "is empty"));
    }
    let origin = cloud_origin.and_then(|text| match Origin::read(&text) {
        Ok(origin) => Some(origin),
        Err(error) => {
            refusals.push(Refusal::new("cloud_origin", error.to_string()));
            None
        }
    });
    let drives = drives(table.remove("drives"), &mut refusals);
    if !refusals.is_empty() {
        refusals.sort_by_key(|refusal| {
            let top = refusal.key.split(['.', '[']).next().unwrap_or_default();
            OWN_KEYS.iter().position(|key| *key == top)
        });
        return Err(refusals);
    }
    match (host_id, account_id, origin, drives) {
        (Some(host_id), Some(account_id), Some(cloud_origin), Some(drives)) => Ok(Attachment {
            host_id,
            account_id,
            cloud_origin,
            drives,
            tools: table,
        }),
        _ => Err(vec![Refusal::new("", "could not be read")]),
    }
}

/// Parses the `drives` array. Each drive is a table with an `id`, an
/// optional `name` and optional `stores`, and nothing else. A drive whose
/// table gives no `stores` reads as one whose stores are empty.
fn drives(value: Option<toml::Value>, refusals: &mut Vec<Refusal>) -> Option<Vec<Drive>> {
    let tables = match value {
        None => {
            refusals.push(Refusal::new("drives", "is missing"));
            return None;
        }
        Some(toml::Value::Array(items)) => items,
        Some(other) => {
            refusals.push(Refusal::new(
                "drives",
                format!("is {}, and weir reads an array of tables", kind(&other)),
            ));
            return None;
        }
    };
    let before = refusals.len();
    let mut drives = Vec::new();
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
            Some(toml::Value::String(id)) if !id.is_empty() => Some(id),
            Some(toml::Value::String(_)) => {
                refusals.push(Refusal::new(&format!("{at}.id"), "is empty"));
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
        let stores = match table.remove("stores") {
            None => Vec::new(),
            Some(value) => match texts(value) {
                Ok(stores) => stores,
                Err(reason) => {
                    refusals.push(Refusal::new(&format!("{at}.stores"), reason));
                    Vec::new()
                }
            },
        };
        for key in table.keys() {
            refusals.push(Refusal::new(
                &format!("{at}.{key}"),
                "is no key of a drive, which holds `id`, `name` and `stores` alone",
            ));
        }
        if let Some(id) = id {
            drives.push(Drive { id, name, stores });
        }
    }
    (refusals.len() == before).then_some(drives)
}

/// The texts of an array of text, or why `value` is not one.
pub(crate) fn texts(value: toml::Value) -> Result<Vec<String>, String> {
    let toml::Value::Array(items) = value else {
        return Err(format!(
            "is {}, and weir reads an array of text",
            kind(&value)
        ));
    };
    items
        .into_iter()
        .map(|item| match item {
            toml::Value::String(text) => Ok(text),
            other => Err(format!(
                "holds {}, and weir reads an array of text",
                kind(&other)
            )),
        })
        .collect()
}

/// Whether `text` is a host's id: `hst-` followed by 32 lowercase hex
/// digits.
pub(crate) fn is_host_id(text: &str) -> bool {
    text.strip_prefix("hst-").is_some_and(|digits| {
        digits.len() == 32
            && digits
                .bytes()
                .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    })
}

/// The type of a TOML value, as an error message describes it.
pub(crate) fn kind(value: &toml::Value) -> &'static str {
    match value {
        toml::Value::String(_) => "text",
        toml::Value::Integer(_) => "a whole number",
        toml::Value::Float(_) => "a number",
        toml::Value::Boolean(_) => "true or false",
        toml::Value::Datetime(_) => "a date",
        toml::Value::Array(_) => "an array",
        toml::Value::Table(_) => "a table",
    }
}

/// Whether `key` is one of weir's own top-level keys in `host.toml`.
pub(crate) fn is_own_key(key: &str) -> bool {
    OWN_KEYS.contains(&key)
}

/// Checks, without writing anything, whether weir may write an attachment
/// at `path`: it may when no file is there, or when the file starts with
/// [`ATTACH_LINE`]. Any other file is refused by name. An attach runs this
/// check before it sends its code
/// (an-enrollment-checks-the-host-before-it-sends-the-token).
pub fn can_write_attachment(path: &Path) -> Result<(), AttachmentError> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(AttachmentError::Io {
                path: path.to_path_buf(),
                error,
            })
        }
    };
    let rest = bytes.strip_prefix(ATTACH_LINE.as_bytes());
    let begins = rest.is_some_and(|rest| {
        rest.is_empty() || rest.starts_with(b"\n") || rest.starts_with(b"\r\n")
    });
    if begins {
        Ok(())
    } else {
        Err(AttachmentError::NotTheAttachs {
            path: path.to_path_buf(),
        })
    }
}

/// Writes `attachment` to `path` if [`can_write_attachment`] allows it,
/// and otherwise leaves the existing file alone. The write is atomic: the
/// text goes to a temporary file in the same folder, which is synced and
/// then renamed onto the path. A reader sees either the old file or the
/// new one, and no temporary file is left behind. The file holds no
/// secret, so it gets the user's default mode.
pub fn write_attachment(path: &Path, attachment: &Attachment) -> Result<(), AttachmentError> {
    let text = text(attachment).map_err(|refusals| AttachmentError::Refused {
        path: path.to_path_buf(),
        refusals,
    })?;
    can_write_attachment(path)?;
    write_whole(path, &text)
}

/// Writes `text` to `path` at once: to a temporary file in the same
/// folder, which is synced and then renamed onto the path. A reader sees
/// either the old file or the new one, and no temporary file is left
/// behind. The file holds no secret, so it gets the user's default mode.
pub(crate) fn write_whole(path: &Path, text: &str) -> Result<(), AttachmentError> {
    let failed = |error: io::Error| AttachmentError::Io {
        path: path.to_path_buf(),
        error,
    };
    let folder = match path.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => folder,
        _ => Path::new("."),
    };
    let mut builder = tempfile::Builder::new();
    builder.prefix(".host.toml.");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // The user's umask narrows this, as it does for any file the user
        // writes.
        builder.permissions(std::fs::Permissions::from_mode(0o666));
    }
    let mut file = builder.tempfile_in(folder).map_err(failed)?;
    io::Write::write_all(&mut file, text.as_bytes()).map_err(failed)?;
    file.as_file().sync_all().map_err(failed)?;
    file.persist(path).map_err(|error| failed(error.error))?;
    Ok(())
}

/// The text of `host.toml` for `attachment`: [`ATTACH_LINE`], weir's keys
/// in order, the drives, then the tools' own keys. An attachment that weir
/// could not read back is refused with every problem.
pub(crate) fn text(attachment: &Attachment) -> Result<String, Vec<Refusal>> {
    let mut refusals = Vec::new();
    if !is_host_id(&attachment.host_id) {
        refusals.push(Refusal::new(
            "host_id",
            format!(
                "is `{}`, and a host's id is `hst-` and 32 lowercase hex digits",
                attachment.host_id
            ),
        ));
    }
    if attachment.account_id.is_empty() {
        refusals.push(Refusal::new("account_id", "is empty"));
    }
    for (index, drive) in attachment.drives.iter().enumerate() {
        if drive.id.is_empty() {
            refusals.push(Refusal::new(&format!("drives[{index}].id"), "is empty"));
        }
    }
    for key in attachment.tools.keys().filter(|key| is_own_key(key)) {
        refusals.push(Refusal::new(
            key,
            "is weir's own key, given again as a tool's own",
        ));
    }
    if !refusals.is_empty() {
        return Err(refusals);
    }

    #[derive(serde::Serialize)]
    struct Written<'a> {
        format: &'a str,
        host_id: &'a str,
        account_id: &'a str,
        cloud_origin: &'a str,
        drives: Vec<WrittenDrive<'a>>,
        #[serde(flatten)]
        tools: &'a toml::Table,
    }
    #[derive(serde::Serialize)]
    struct WrittenDrive<'a> {
        id: &'a str,
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<&'a str>,
        stores: &'a [String],
    }
    let written = Written {
        format: FORMAT,
        host_id: &attachment.host_id,
        account_id: &attachment.account_id,
        cloud_origin: attachment.cloud_origin.as_str(),
        drives: attachment
            .drives
            .iter()
            .map(|drive| WrittenDrive {
                id: &drive.id,
                name: drive.name.as_deref(),
                stores: &drive.stores,
            })
            .collect(),
        tools: &attachment.tools,
    };
    let body = toml::to_string(&written).map_err(|error| {
        vec![Refusal::new(
            "",
            format!("cannot be written as TOML: {error}"),
        )]
    })?;
    Ok(format!("{ATTACH_LINE}\n{body}"))
}
