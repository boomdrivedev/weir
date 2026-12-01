//! `host.toml`, a host's attachment to the cloud, read and written at the
//! path its caller gives (host-attachment; design 3).
//!
//! The file names its format, the host's id, its account, the cloud's
//! origin and the drives it serves, and holds no secret
//! (each-key-of-host-toml-names-what-it-holds). weir owns those keys, and a
//! drive is closed. Every other top-level key is a tool's own, which the
//! reader gives as written and the writer writes after weir's keys.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use crate::origin::Origin;

/// The format and major `host.toml` names (every-record-names-its-format-and-major).
pub const FORMAT: &str = "weir-attachment/1";

/// The line a file the attach writes begins with. A file that does not
/// begin with it is a person's or a host configuration's, which weir never
/// writes over: the host's attach writes `host.toml` alone, and only its
/// own.
pub const ATTACH_LINE: &str = "# Written by the host's attach: attach again to change it.";

/// The keys weir owns at the top of `host.toml`.
const OWN_KEYS: [&str; 5] = ["format", "host_id", "account_id", "cloud_origin", "drives"];

/// A host's attachment, as `host.toml` holds it.
#[derive(Debug, Clone, PartialEq)]
pub struct Attachment {
    /// The host's id, `hst-` and 32 lowercase hex digits.
    pub host_id: String,
    /// The id of the account the host is attached to.
    pub account_id: String,
    /// The cloud's origin.
    pub cloud_origin: Origin,
    /// Each drive the host serves, in the order the cloud gave them.
    pub drives: Vec<Drive>,
    /// Each top-level key of a tool's own, with its value, as written.
    pub tools: toml::Table,
}

/// A drive the host serves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drive {
    /// The drive's id.
    pub id: String,
    /// The drive's name, where the cloud gave one.
    pub name: Option<String>,
}

/// One way a `host.toml` breaks its form: the key, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// The key, as `drives[0].id` for a key of a drive, or empty for the
    /// whole file.
    pub key: String,
    /// Why it is refused.
    pub reason: String,
}

impl Refusal {
    fn new(key: &str, reason: impl Into<String>) -> Self {
        Self {
            key: key.to_string(),
            reason: reason.into(),
        }
    }
}

/// Why weir could not read or write `host.toml`, naming the file.
#[derive(Debug)]
pub enum AttachmentError {
    /// The file, or its folder, could not be read or written.
    Io {
        /// The file.
        path: PathBuf,
        /// Why.
        error: io::Error,
    },
    /// The file holds no attachment weir reads, or the attachment given is
    /// none weir writes: every refusal at once.
    Refused {
        /// The file.
        path: PathBuf,
        /// Each refusal, in the order of weir's keys.
        refusals: Vec<Refusal>,
    },
    /// The file at the path does not begin with the attach's line, so weir
    /// leaves it as it is.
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

/// Reads the attachment at `path`. No file at the path is the answer that
/// the host is not attached, `None`, and no error. A file is read whole,
/// and one weir cannot read gives every refusal at once, each naming the
/// file and the key.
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

/// The attachment `text` holds, or every refusal of it.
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

/// The drives `host.toml` names, each a table of `id` and at most `name`.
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
        for key in table.keys() {
            refusals.push(Refusal::new(
                &format!("{at}.{key}"),
                "is no key of a drive, which holds `id` and `name` alone",
            ));
        }
        if let Some(id) = id {
            drives.push(Drive { id, name });
        }
    }
    (refusals.len() == before).then_some(drives)
}

/// Whether `text` is a host's id: `hst-` and 32 lowercase hex digits.
pub(crate) fn is_host_id(text: &str) -> bool {
    text.strip_prefix("hst-").is_some_and(|digits| {
        digits.len() == 32
            && digits
                .bytes()
                .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    })
}

/// The kind of a TOML value, in words.
fn kind(value: &toml::Value) -> &'static str {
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

/// Whether `key` is one of weir's own keys at the top of `host.toml`.
pub(crate) fn is_own_key(key: &str) -> bool {
    OWN_KEYS.contains(&key)
}

/// Answers whether weir could write the attachment at `path`, and writes
/// nothing: it could where no file is at the path, or where the file
/// begins with the attach's line. Any other file is named, for the check
/// before an attach sends its code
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

/// Writes `attachment` to `path`, where [`can_write_attachment`] answers
/// that weir could, and leaves any other file as it was. The file is
/// written whole: a temporary file in the same folder, written, synced and
/// moved onto the path, so a reader finds the file before the write or the
/// file after it, and no temporary file is left behind. The file holds no
/// secret, and its mode is the user's default.
pub fn write_attachment(path: &Path, attachment: &Attachment) -> Result<(), AttachmentError> {
    let text = text(attachment).map_err(|refusals| AttachmentError::Refused {
        path: path.to_path_buf(),
        refusals,
    })?;
    can_write_attachment(path)?;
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
        // The user's umask narrows it, as for any file the user writes.
        builder.permissions(std::fs::Permissions::from_mode(0o666));
    }
    let mut file = builder.tempfile_in(folder).map_err(failed)?;
    io::Write::write_all(&mut file, text.as_bytes()).map_err(failed)?;
    file.as_file().sync_all().map_err(failed)?;
    file.persist(path).map_err(|error| failed(error.error))?;
    Ok(())
}

/// The text of `attachment` as `host.toml`: the attach's line, weir's keys
/// in their order, the drives, then each tool's own key. An attachment weir
/// would not read back gives every refusal.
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
