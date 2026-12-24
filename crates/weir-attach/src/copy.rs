//! The copy of another folder's `host.toml` files and their keys into the
//! folder of the host's, for a host that was attached before its tools read
//! that folder (a-hosts-attachment-lies-in-flumes-configuration-folder).
//! Each key is named by the path of its file
//! (a-hosts-key-is-kept-under-the-path-of-its-host-toml), so a file moved by
//! hand loses its key: the copy keeps each key again under the new path's
//! name, inside the credential store, and the host stays the same host in
//! the cloud.
//!
//! A file's keys are kept and read back before the file is written
//! (weir-attach-reads-back-each-secret-it-keeps), so a file that stands has
//! its keys. The other folder, its files and its keys stay as they were. No
//! answer holds a byte of a key (no-record-of-weirs-holds-a-secret).

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use weir_bounded::Halt;
use weir_drive_id::is_host_drive_id;

use crate::attachment::{parse, write_whole, AttachmentError, Refusal};
use crate::drives::{account_files, parse_own};
use crate::folder::{FolderError, HostFolder};
use crate::id_key::{IdKeyError, IdKeyName, IdKeyStore};
use crate::key::{key_of, KeyError, KeyName};
use crate::keychain::KeyStore;
use crate::lock::lock_awaited;

/// One `host.toml` of the folder copied, and what the copy did with it. Its
/// text is one line that names the file.
#[derive(Debug)]
pub struct FileCopy {
    /// The file in the folder copied.
    pub from: PathBuf,
    /// What the copy did with it.
    pub end: CopyEnd,
}

/// What a copy did with one file.
#[derive(Debug)]
pub enum CopyEnd {
    /// The file and its keys stand at this path of the host's folder.
    Copied(PathBuf),
    /// A file stands at this path already. It and its key stay as they were.
    Standing(PathBuf),
    /// The file was not copied, and none was written for it.
    NotCopied(NotCopied),
}

/// Why a file was not copied.
#[derive(Debug)]
pub enum NotCopied {
    /// The file does not read, or its copy could not be written.
    File(AttachmentError),
    /// The file lies in a folder whose name is no account's id.
    Folder(FolderError),
    /// The host's key is not kept, is another host's, or did not read back.
    Key(KeyError),
    /// The id key of a drive could not be read or kept.
    IdKey(IdKeyError),
    /// The credential store did not give back the id key of this drive.
    IdKeyNotGivenBack(String),
}

/// Why a copy did not begin. It wrote nothing.
#[derive(Debug)]
pub enum CopyRefused {
    /// The folder to copy is not there, or is no folder.
    NoFolder(PathBuf),
    /// The folder to copy is the host's own.
    SameFolder(PathBuf),
    /// A folder could not be read, made or locked.
    Files(AttachmentError),
    /// The caller's halt ended the copy before it began.
    Halted,
}

/// Copies the host's own `host.toml` and each account's from the folder
/// `from` into the host's folder `to`, byte for byte, each file's keys kept
/// again first under the new path's names in `keys` and `id_keys`: an
/// account's host key, and the id key of each drive that the own file lists
/// and `id_keys` holds. It answers each file of `from`, the own file first.
///
/// A file that stands in `to` stays as it is, with its key. A file that is
/// not copied does not stop the others. The copy holds the lock of `to`,
/// and ends its reads of keys at `halt`.
pub async fn copy_attachments(
    from: &HostFolder,
    to: &HostFolder,
    keys: &dyn KeyStore,
    id_keys: &dyn IdKeyStore,
    halt: &Halt,
) -> Result<Vec<FileCopy>, CopyRefused> {
    if !from.path().is_dir() {
        return Err(CopyRefused::NoFolder(from.path().to_path_buf()));
    }
    if is_one_folder(from.path(), to.path()) {
        return Err(CopyRefused::SameFolder(from.path().to_path_buf()));
    }
    let accounts = account_files(from.path())?;
    let Some(_lock) = lock_awaited(to.path(), halt).await? else {
        return Err(CopyRefused::Halted);
    };
    let mut copies = Vec::new();
    let own = from.own();
    if let Some(end) = copy_own(&own, &to.own(), id_keys) {
        copies.push(FileCopy { from: own, end });
    }
    for account in accounts {
        if let Some(end) = copy_account(&account, to, keys, halt).await {
            copies.push(FileCopy { from: account, end });
        }
    }
    Ok(copies)
}

/// Whether the two paths name one folder, by a link or as written.
fn is_one_folder(one: &Path, two: &Path) -> bool {
    one == two
        || matches!(
            (one.canonicalize(), two.canonicalize()),
            (Ok(one), Ok(two)) if one == two
        )
}

/// Copies the host's own file `from` to `to`, or answers `None` where
/// `from` is not there.
fn copy_own(from: &Path, to: &Path, id_keys: &dyn IdKeyStore) -> Option<CopyEnd> {
    let text = match text_to_copy(from, to)? {
        Ok(text) => text,
        Err(end) => return Some(end),
    };
    let mut kept = Vec::new();
    let copied = keep_id_keys(&text, from, to, id_keys, &mut kept)
        .and_then(|()| write(to, &text).map_err(NotCopied::File));
    if copied.is_err() {
        // No file names these keys, and `from` still has each.
        for name in &kept {
            let _ = id_keys.delete_id_key(name);
        }
    }
    Some(ended(copied, to))
}

/// Keeps the id key of each drive that the own file's `text` lists, which
/// `id_keys` holds under `from`, again under `to`, and reads it back. Each
/// name that it kept a key under goes to `kept`.
fn keep_id_keys(
    text: &str,
    from: &Path,
    to: &Path,
    id_keys: &dyn IdKeyStore,
    kept: &mut Vec<IdKeyName>,
) -> Result<(), NotCopied> {
    let own = parse_own(text).map_err(|refusals| refused(from, refusals))?;
    let drives = own
        .drives
        .iter()
        .filter(|drive| is_host_drive_id(&drive.id));
    for drive in drives {
        let Some(key) = id_keys.read_id_key(&IdKeyName::of(from, &drive.id)?)? else {
            continue;
        };
        let name = IdKeyName::of(to, &drive.id)?;
        kept.push(name.clone());
        id_keys.keep_id_key(&name, &key)?;
        if id_keys.read_id_key(&name)?.as_ref() != Some(&key) {
            return Err(NotCopied::IdKeyNotGivenBack(drive.id.clone()));
        }
    }
    Ok(())
}

/// Copies the account's file `from` into `to`, or answers `None` where
/// `from` is not there.
async fn copy_account(
    from: &Path,
    to: &HostFolder,
    keys: &dyn KeyStore,
    halt: &Halt,
) -> Option<CopyEnd> {
    let id = from.parent().and_then(Path::file_name).unwrap_or_default();
    let to = match to.account(&id.to_string_lossy()) {
        Ok(to) => to,
        Err(error) => return Some(CopyEnd::NotCopied(NotCopied::Folder(error))),
    };
    let text = match text_to_copy(from, &to)? {
        Ok(text) => text,
        Err(end) => return Some(end),
    };
    let copied = copy_with_key(&text, from, &to, keys, halt).await;
    Some(ended(copied, &to))
}

/// Keeps the host's key of the account's file `from`, which holds `text`,
/// again under `to`, reads it back, and writes `text` to `to`. Where it
/// fails, it puts back the key that `to`'s name held before.
async fn copy_with_key(
    text: &str,
    from: &Path,
    to: &Path,
    keys: &dyn KeyStore,
    halt: &Halt,
) -> Result<(), NotCopied> {
    let attachment = parse(text).map_err(|refusals| refused(from, refusals))?;
    let key = key_of(from, &attachment, keys, halt).await?;
    let name = KeyName::of(to)?;
    let before = keys.read(&name, halt).await?;
    let copied = async {
        keys.keep(&name, &key)?;
        if keys.read(&name, halt).await?.as_ref() != Some(&key) {
            return Err(KeyError::NotGivenBack(to.to_path_buf()).into());
        }
        write(to, text).map_err(NotCopied::File)
    }
    .await;
    if let (Err(_), Some(before)) = (&copied, &before) {
        let _ = keys.keep(&name, before);
    }
    copied
}

/// The text of `from` to write at `to`, or the end of a file that is not to
/// be written, or `None` where `from` is not there.
fn text_to_copy(from: &Path, to: &Path) -> Option<Result<String, CopyEnd>> {
    let not_copied = |path: &Path, error| {
        let path = path.to_path_buf();
        Some(Err(CopyEnd::NotCopied(NotCopied::File(
            AttachmentError::Io { path, error },
        ))))
    };
    let text = match std::fs::read_to_string(from) {
        Ok(text) => Ok(text),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
        Err(error) => Err(error),
    };
    // A link that leads nowhere stands too.
    match std::fs::symlink_metadata(to) {
        Ok(_) => return Some(Err(CopyEnd::Standing(to.to_path_buf()))),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return not_copied(to, error),
    }
    match text {
        Ok(text) => Some(Ok(text)),
        Err(error) => not_copied(from, error),
    }
}

/// Writes `text` whole to `to`, its folder made where none is.
fn write(to: &Path, text: &str) -> Result<(), AttachmentError> {
    if let Some(folder) = to.parent() {
        std::fs::create_dir_all(folder).map_err(|error| AttachmentError::Io {
            path: folder.to_path_buf(),
            error,
        })?;
    }
    write_whole(to, text)
}

/// The end of a file copied to `to`.
fn ended(copied: Result<(), NotCopied>, to: &Path) -> CopyEnd {
    match copied {
        Ok(()) => CopyEnd::Copied(to.to_path_buf()),
        Err(why) => CopyEnd::NotCopied(why),
    }
}

/// Why the file `from` does not read.
fn refused(from: &Path, refusals: Vec<Refusal>) -> NotCopied {
    NotCopied::File(AttachmentError::Refused {
        path: from.to_path_buf(),
        refusals,
    })
}

impl fmt::Display for FileCopy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let from = self.from.display();
        match &self.end {
            CopyEnd::Copied(to) => write!(f, "{}: copied from {from}", to.display()),
            CopyEnd::Standing(to) => write!(
                f,
                "{}: stands already, so {from} was not copied over it",
                to.display()
            ),
            CopyEnd::NotCopied(why) => {
                // Its reasons are one a line, and this is one line.
                let why = why.to_string().replace('\n', "; ");
                write!(f, "{from}: not copied: {why}")
            }
        }
    }
}

impl fmt::Display for NotCopied {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NotCopied::File(error) => error.fmt(f),
            NotCopied::Folder(error) => error.fmt(f),
            NotCopied::Key(error) => error.fmt(f),
            NotCopied::IdKey(error) => error.fmt(f),
            NotCopied::IdKeyNotGivenBack(drive) => write!(
                f,
                "the credential store kept the id key of the drive {drive} and did not give the same key back"
            ),
        }
    }
}

impl std::error::Error for NotCopied {}

impl fmt::Display for CopyRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CopyRefused::NoFolder(path) => {
                write!(f, "{} is no folder, so nothing was copied", path.display())
            }
            CopyRefused::SameFolder(path) => write!(
                f,
                "{} is the folder to copy into, so nothing was copied",
                path.display()
            ),
            CopyRefused::Files(error) => error.fmt(f),
            CopyRefused::Halted => f.write_str("the copy was stopped as its caller asked"),
        }
    }
}

impl std::error::Error for CopyRefused {}

impl From<AttachmentError> for CopyRefused {
    fn from(error: AttachmentError) -> CopyRefused {
        CopyRefused::Files(error)
    }
}

impl From<KeyError> for NotCopied {
    fn from(error: KeyError) -> NotCopied {
        NotCopied::Key(error)
    }
}

impl From<IdKeyError> for NotCopied {
    fn from(error: IdKeyError) -> NotCopied {
        NotCopied::IdKey(error)
    }
}
