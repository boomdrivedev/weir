//! What a client and a resident both read of a tool's versions: the
//! comparison of two versions, the record of the newest version that has
//! run as the tool's resident, and what a client does with the resident
//! that answers it, or with none
//! (an-older-client-never-ends-a-newer-resident).
//!
//! The tool gives its version as text, as a `hello` and an ask carry it,
//! and weir-resident reads none of its own: a build names its revision and
//! no version, and where a tool reads its version is the tool's
//! (a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).
//! Text that is no version is not older and not newer than any version.

use std::cmp::Ordering;
use std::fmt;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// The folder of a tool's state that holds the record of the newest
/// version and the mark of the run.
pub const FOLDER: &str = "resident";

/// The file in [`FOLDER`] that holds the record of the newest version.
pub const FILE: &str = "newest";

/// The format and major of the record of the newest version
/// (every-record-names-its-format-and-major).
pub const FORMAT: &str = "weir-newest/1";

/// A version of a tool: three release numbers, as `0.39.0`, ordered
/// number by number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version {
    numbers: [u64; 3],
}

impl Version {
    /// The version of the three numbers `major`, `minor` and `patch`.
    pub fn new(major: u64, minor: u64, patch: u64) -> Version {
        Version {
            numbers: [major, minor, patch],
        }
    }

    /// The version that `text` writes as three decimal numbers joined by
    /// dots, or none for any other text: an empty text, two or four
    /// numbers, an empty number, a sign, a number past `u64`, or a
    /// pre-release.
    pub fn parse(text: &str) -> Option<Version> {
        let mut numbers = [0u64; 3];
        let mut parts = text.split('.');
        for number in &mut numbers {
            let part = parts.next()?;
            if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            *number = part.parse().ok()?;
        }
        match parts.next() {
            Some(_) => None,
            None => Some(Version { numbers }),
        }
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [major, minor, patch] = self.numbers;
        write!(f, "{major}.{minor}.{patch}")
    }
}

/// Whether `this` is older than `than`. No version is older or newer than
/// any.
pub(crate) fn older(this: Option<Version>, than: Option<Version>) -> bool {
    compare(this, than) == Some(Ordering::Less)
}

/// Whether `this` is newer than `than`. No version is older or newer than
/// any.
pub(crate) fn newer(this: Option<Version>, than: Option<Version>) -> bool {
    compare(this, than) == Some(Ordering::Greater)
}

/// The order of `this` and `than`, where both are versions.
fn compare(this: Option<Version>, than: Option<Version>) -> Option<Ordering> {
    Some(this?.cmp(&than?))
}

/// The record of the newest version that has run as the tool's resident,
/// `resident/newest` in its state folder: the version and the executable
/// of that run (an-older-client-never-ends-a-newer-resident).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Newest {
    /// The newest version that has run.
    pub version: Version,
    /// The executable of that run, where it gave one.
    pub program: Option<PathBuf>,
}

impl Newest {
    /// The record's file in the state folder `state`.
    pub fn file(state: &Path) -> PathBuf {
        state.join(FOLDER).join(FILE)
    }

    /// The record in the state folder `state`: none where its file is not
    /// there, and [`Unread`] where it is there and does not read, which a
    /// record of a later major is (every-record-names-its-format-and-major).
    pub fn read(state: &Path) -> Result<Option<Newest>, Unread> {
        let file = Newest::file(state);
        let unread = |why: String| Unread {
            file: file.clone(),
            why,
        };
        let text = match std::fs::read_to_string(&file) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(unread(error.to_string())),
        };
        let fields = fields(&text, FORMAT).map_err(unread)?;
        let (mut version, mut program) = (None, None);
        for (name, value) in fields {
            match name {
                "version" => version = Some(value),
                "program" => program = Some(PathBuf::from(value)),
                _ => {}
            }
        }
        let version = match version {
            None => return Err(unread("it names no version".to_string())),
            Some(text) => Version::parse(text)
                .ok_or_else(|| unread(format!("its version `{text}` is no version")))?,
        };
        Ok(Some(Newest { version, program }))
    }

    /// Raises the record in the state folder `state` to this one, where
    /// the record names an older version or is not there, and gives
    /// whether it wrote. It never lowers the record, and leaves one that
    /// does not read as it is (an-older-client-never-ends-a-newer-resident).
    /// It writes the record whole: a temporary file in `resident/`,
    /// persisted over the record by a rename, so that a reader reads the
    /// old record or the new one, never a part. It makes `resident/` in a
    /// state folder that stands, and never makes the state folder.
    pub fn raise(&self, state: &Path) -> Result<bool, Unraised> {
        if let Some(newest) = Newest::read(state).map_err(Unraised::Unread)? {
            if newest.version >= self.version {
                return Ok(false);
            }
        }
        let mut text = format!("format: {FORMAT}\nversion: {}\n", self.version);
        if let Some(program) = &self.program {
            text.push_str(&format!(
                "program: {}\n",
                one_line(&program.display().to_string())
            ));
        }
        folder(state)
            .and_then(|_| write_whole(&Newest::file(state), text.as_bytes()))
            .map_err(|(path, error)| Unraised::Io { path, error })?;
        Ok(true)
    }
}

/// Why the record of the newest version was not raised.
#[derive(Debug)]
pub enum Unraised {
    /// The record does not read, and stays as it is.
    Unread(Unread),
    /// A file or a folder could not be written or made.
    Io {
        /// The file or the folder, or the state folder where it is gone.
        path: PathBuf,
        /// What went wrong.
        error: io::Error,
    },
}

impl fmt::Display for Unraised {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unraised::Unread(unread) => unread.fmt(f),
            Unraised::Io { path, error } => write!(f, "{}: {error}", path.display()),
        }
    }
}

impl std::error::Error for Unraised {}

/// Why a record of weir-resident's did not read: its file and what is
/// wrong with it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unread {
    /// The record's file.
    pub file: PathBuf,
    /// What is wrong with it.
    pub why: String,
}

impl fmt::Display for Unread {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the record {} does not read: {}",
            self.file.display(),
            self.why
        )
    }
}

impl std::error::Error for Unread {}

/// Why a tool starts no resident: it is older than the newest version that
/// has run, or the record of that version does not read
/// (an-older-client-never-ends-a-newer-resident). Its words name the
/// record's file, which a person removes to start a resident on purpose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The tool's version is older than the record's.
    Older {
        /// The tool's version.
        own: Version,
        /// The record, of a newer version.
        newest: Newest,
        /// The record's file.
        file: PathBuf,
    },
    /// The record does not read.
    Unread(Unread),
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refused::Older { own, newest, file } => {
                write!(
                    f,
                    "{own} is older than {}, which has run as this resident",
                    newest.version
                )?;
                if let Some(program) = &newest.program {
                    write!(f, " ({})", program.display())?;
                }
                write!(
                    f,
                    ": run {} or newer, or remove {} to run {own} on purpose",
                    newest.version,
                    file.display()
                )
            }
            Refused::Unread(unread) => write!(f, "{unread}; remove it to start a resident"),
        }
    }
}

impl std::error::Error for Refused {}

/// The record in `state`, where a tool of the version `own` may start a
/// resident, or why it starts none.
pub(crate) fn admit(state: &Path, own: Option<Version>) -> Result<Option<Newest>, Refused> {
    let newest = Newest::read(state).map_err(Refused::Unread)?;
    match (own, newest) {
        (Some(own), Some(newest)) if own < newest.version => Err(Refused::Older {
            own,
            newest,
            file: Newest::file(state),
        }),
        (_, newest) => Ok(newest),
    }
}

/// What a client does with the resident that answers it, or where none
/// answers (an-older-client-never-ends-a-newer-resident).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reach {
    /// Use the resident as it is.
    Use,
    /// Ask the resident, one time, to take over from it. What the client
    /// does after the answer is its socket code's.
    TakeOver,
    /// Start a resident: none answers.
    Start,
    /// Start none, for the reason that a run's start would refuse with.
    StartNone(Refused),
}

/// What a client of the version `own` does, given the version that the
/// resident's `hello` gave, or none where no resident answers, and the
/// record in the state folder `state`. A client newer than the resident
/// and not older than the record takes over, and every other client uses
/// the resident as it is. Where no resident answers, a client starts one
/// unless it is older than the record or the record does not read.
pub fn reach(state: &Path, own: &str, answered: Option<&str>) -> Reach {
    let own = Version::parse(own);
    match answered {
        Some(resident) => {
            let not_older_than_record = match Newest::read(state) {
                Ok(newest) => !older(own, newest.map(|newest| newest.version)),
                Err(_) => false,
            };
            if newer(own, Version::parse(resident)) && not_older_than_record {
                Reach::TakeOver
            } else {
                Reach::Use
            }
        }
        None => match admit(state, own) {
            Ok(_) => Reach::Start,
            Err(refused) => Reach::StartNone(refused),
        },
    }
}

/// The fields of a record of weir-resident's, `name: value` on each line,
/// after its first, which must be its format `format`: what is wrong
/// where it is not.
pub(crate) fn fields<'a>(
    text: &'a str,
    format: &str,
) -> Result<impl Iterator<Item = (&'a str, &'a str)>, String> {
    let mut fields = text.lines().filter_map(|line| line.split_once(": "));
    match fields.next() {
        None => Err("it holds no field".to_string()),
        Some(("format", found)) if found == format => Ok(fields),
        Some(("format", found)) => Err(format!("its format is `{found}`, not `{format}`")),
        Some((name, _)) => Err(format!("its first field is `{name}`, not `format`")),
    }
}

/// `words` with each line break a space, so that they stay one line.
pub(crate) fn one_line(words: &str) -> String {
    words.replace("\r\n", " ").replace(['\n', '\r'], " ")
}

/// The folder `resident/` of the state folder `state`, made where it is
/// not. The state folder is never made: where it is gone, the error names
/// it.
pub(crate) fn folder(state: &Path) -> Result<PathBuf, (PathBuf, io::Error)> {
    let folder = state.join(FOLDER);
    match std::fs::create_dir(&folder) {
        Ok(()) => Ok(folder),
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(folder),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Err((state.to_path_buf(), error)),
        Err(error) => Err((folder, error)),
    }
}

/// Writes `bytes` to `file` whole, through a temporary file in its folder
/// persisted over it by a rename, synced before the rename.
pub(crate) fn write_whole(file: &Path, bytes: &[u8]) -> Result<(), (PathBuf, io::Error)> {
    let folder = file.parent().unwrap_or(Path::new("."));
    let failed = |error: io::Error| (file.to_path_buf(), error);
    let mut temporary = tempfile::Builder::new()
        .prefix(".weir-")
        .tempfile_in(folder)
        .map_err(|error| (folder.to_path_buf(), error))?;
    temporary.write_all(bytes).map_err(failed)?;
    temporary.as_file().sync_all().map_err(failed)?;
    temporary
        .persist(file)
        .map_err(|error| failed(error.error))?;
    Ok(())
}
