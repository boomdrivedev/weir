//! The make of a host's drive: its id key, made on the host and kept in
//! the host's credential store, and its entry, added to the host's own
//! `host.toml` (a-drive-keeps-the-id-it-was-made-with-for-life,
//! host-toml-lists-every-drive-the-host-keeps,
//! a-host-with-no-account-keeps-each-of-its-drives-on-the-host).
//!
//! A drive is made only with its key kept and read back, and a make that
//! cannot finish leaves no drive and no key. The file keeps its text byte
//! for byte, a person's comments and order among it, since a person writes
//! it too: the drive's table is added after it. The folder of the host's
//! `host.toml` files is its caller's, read through weir's one reading
//! (every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml,
//! a-hosts-attachment-lies-in-flumes-configuration-folder).

use std::fs::File;
use std::io;
use std::path::Path;

use weir_drive_id::DriveIdKey;
use zeroize::Zeroizing;

use crate::attachment::{write_whole, AttachmentError, Refusal};
use crate::drives::{is_repository, parse_own, read_host_drives, OwnDrive, HOST_TOML, OWN_FORMAT};
use crate::id_key::{IdKeyError, IdKeyName, IdKeyStore};

/// Makes a drive of the host named `name`, keeping `repositories`, each
/// `<owner>/<name>`, in the folder `folder` of the host's `host.toml`
/// files, which must be an absolute path, and answers the drive.
///
/// 1. It makes the folder where none is, and holds an exclusive lock on
///    it to its end, so makes at once take turns.
/// 2. It refuses the host's own `host.toml` where it does not read, an
///    empty name, a name that a drive the host keeps has, and a
///    repository that is not `<owner>/<name>`, each before it makes a
///    key.
/// 3. It makes the drive's id key from 32 bytes of the operating system's
///    random source, keeps it under its name in `store` and reads it back,
///    refusing where the store gives another key or none.
/// 4. It adds the drive's `[[drives]]` table after the text of the host's
///    own `host.toml`, or after `format = "weir-host-drives/1"` where no
///    file is, reads the new text back as the host's own `host.toml`
///    listing the drive, and writes it at once.
///
/// Each refusal after the key was kept deletes the key before it answers.
pub fn make_drive(
    folder: &Path,
    name: &str,
    repositories: &[String],
    store: &dyn IdKeyStore,
) -> Result<OwnDrive, IdKeyError> {
    if !folder.is_absolute() {
        return Err(IdKeyError::RelativeFolder(folder.to_path_buf()));
    }
    let _lock = lock(folder)?;
    let own = folder.join(HOST_TOML);
    let text = match std::fs::read_to_string(&own) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(io_error(&own, error)),
    };
    if let Some(text) = &text {
        parse_own(text).map_err(|refusals| AttachmentError::Refused {
            path: own.clone(),
            refusals,
        })?;
    }
    if name.is_empty() {
        return Err(IdKeyError::EmptyName);
    }
    let listed = read_host_drives(folder)?;
    if let Some(drive) = listed
        .drives
        .iter()
        .find(|drive| drive.name.as_deref() == Some(name))
    {
        return Err(IdKeyError::NameTaken {
            name: name.to_string(),
            drive: drive.id.clone(),
        });
    }
    let wrong: Vec<String> = repositories
        .iter()
        .filter(|repository| !is_repository(repository))
        .cloned()
        .collect();
    if !wrong.is_empty() {
        return Err(IdKeyError::Repositories(wrong));
    }

    let key = make_key()?;
    let drive = OwnDrive {
        id: key.id(),
        name: Some(name.to_string()),
        repositories: repositories.to_vec(),
    };
    let key_name = IdKeyName::of(&own, &drive.id)?;
    let kept = keep_and_read_back(&key_name, &key, store);
    let written = kept.and_then(|()| {
        let text = with_drive(text.as_deref(), &drive);
        read_back(&own, &text, &drive)?;
        write_whole(&own, &text)?;
        Ok(())
    });
    match written {
        Ok(()) => Ok(drive),
        Err(error) => {
            // The key is of no listed drive, so its delete is all that is
            // left to do; a delete that fails leaves a key that no proof
            // uses, and the refusal names what failed first.
            let _ = store.delete_id_key(&key_name);
            Err(error)
        }
    }
}

/// Makes `folder` where none is, and holds an exclusive lock on it until
/// the file that it answers drops, so makes at once take turns. The lock
/// leaves no file behind.
fn lock(folder: &Path) -> Result<File, IdKeyError> {
    std::fs::create_dir_all(folder).map_err(|error| io_error(folder, error))?;
    let opened = File::open(folder).map_err(|error| io_error(folder, error))?;
    opened.lock().map_err(|error| io_error(folder, error))?;
    Ok(opened)
}

/// A drive's id key from 32 bytes of the operating system's random source.
fn make_key() -> Result<DriveIdKey, IdKeyError> {
    let mut seed = Zeroizing::new([0u8; 32]);
    getrandom::fill(seed.as_mut()).map_err(|error| IdKeyError::Random(error.to_string()))?;
    Ok(DriveIdKey::from_seed(&seed))
}

/// Keeps `key` under `name` in `store` and reads it back, refusing where
/// the store gives another key or none.
fn keep_and_read_back(
    name: &IdKeyName,
    key: &DriveIdKey,
    store: &dyn IdKeyStore,
) -> Result<(), IdKeyError> {
    store.keep_id_key(name, key)?;
    match store.read_id_key(name)? {
        Some(read) if read == *key => Ok(()),
        _ => Err(IdKeyError::NotGivenBack {
            drive: name.drive().to_string(),
        }),
    }
}

/// The text of the host's own `host.toml` with `drive`'s table after
/// `text`, the file's text as it was, or after its format where no file is.
fn with_drive(text: Option<&str>, drive: &OwnDrive) -> String {
    let mut written = match text {
        Some(text) => text.to_string(),
        None => format!("format = {}\n", quoted(OWN_FORMAT)),
    };
    if !written.is_empty() && !written.ends_with('\n') {
        written.push('\n');
    }
    if !written.is_empty() {
        written.push('\n');
    }
    let repositories: Vec<String> = drive
        .repositories
        .iter()
        .map(|repository| quoted(repository))
        .collect();
    written.push_str("[[drives]]\n");
    written.push_str(&format!("id = {}\n", quoted(&drive.id)));
    if let Some(name) = &drive.name {
        written.push_str(&format!("name = {}\n", quoted(name)));
    }
    written.push_str(&format!("repositories = [{}]\n", repositories.join(", ")));
    written
}

/// `text` as a TOML string.
fn quoted(text: &str) -> String {
    toml::Value::String(text.to_string()).to_string()
}

/// Reads `text` back as the host's own `host.toml` at `path`, and refuses
/// it where it does not read or does not list `drive` as it is made.
fn read_back(path: &Path, text: &str, drive: &OwnDrive) -> Result<(), AttachmentError> {
    let refused = |refusals| AttachmentError::Refused {
        path: path.to_path_buf(),
        refusals,
    };
    let own = parse_own(text).map_err(refused)?;
    if own.drives.contains(drive) {
        return Ok(());
    }
    Err(refused(vec![Refusal::new(
        "drives",
        format!(
            "does not list the drive {} once its table is added",
            drive.id
        ),
    )]))
}

/// The error of an I/O on `path`.
fn io_error(path: &Path, error: io::Error) -> IdKeyError {
    IdKeyError::File(AttachmentError::Io {
        path: path.to_path_buf(),
        error,
    })
}
