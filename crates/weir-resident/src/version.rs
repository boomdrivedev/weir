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
//!
//! A version is a SemVer version with no build metadata, and two versions
//! compare by SemVer precedence, a prerelease below its release, so a
//! bolt's prerelease lies between main's last release and the coming one
//! (a-tool-reads-its-version-from-the-package-that-installed-it,
//! a-bolts-version-is-the-coming-version-the-bolts-name-and-a-count).
//! Any other text, and a version that is not given, is no version, which
//! is older than every version and neither older nor newer than no
//! version.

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

/// A version of a tool: a SemVer version with no build metadata, three
/// release numbers and, where a `-` follows them, a prerelease, as
/// `0.39.0` or `0.31.0-bolt.reads-its-store.2`. Versions order by SemVer
/// precedence, a prerelease below its release
/// (a-tool-reads-its-version-from-the-package-that-installed-it,
/// a-bolts-version-is-the-coming-version-the-bolts-name-and-a-count).
/// With no build metadata, `semver`'s own order is that precedence, and
/// two versions of one precedence are one version.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version(semver::Version);

impl Version {
    /// The release of the three numbers `major`, `minor` and `patch`.
    pub fn new(major: u64, minor: u64, patch: u64) -> Version {
        Version(semver::Version::new(major, minor, patch))
    }

    /// The version that `text` writes as SemVer, or none where `semver`
    /// refuses the text or the version holds build metadata. A tool's
    /// installer writes its version with no `v`, and no version that
    /// timber names holds build metadata
    /// (a-tool-reads-its-version-from-the-package-that-installed-it).
    pub fn parse(text: &str) -> Option<Version> {
        let version = semver::Version::parse(text).ok()?;
        version.build.is_empty().then_some(Version(version))
    }
}

impl fmt::Display for Version {
    /// The version as SemVer writes it, which reads back as the same
    /// version.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Whether `this` is older than `than`, in `Option`'s order: no version
/// is older than every version, and neither older nor newer than no
/// version (a-tool-reads-its-version-from-the-package-that-installed-it).
pub(crate) fn older(this: Option<&Version>, than: Option<&Version>) -> bool {
    this < than
}

/// Whether `this` is newer than `than`, in `Option`'s order: every
/// version is newer than no version
/// (a-tool-reads-its-version-from-the-package-that-installed-it).
pub(crate) fn newer(this: Option<&Version>, than: Option<&Version>) -> bool {
    this > than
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
/// has run, as a tool of no version is older than every version, or the
/// record of that version does not read
/// (an-older-client-never-ends-a-newer-resident,
/// a-tool-reads-its-version-from-the-package-that-installed-it). Its
/// words name the record's file, which a person removes to start a
/// resident on purpose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The tool's version is older than the record's, or the tool gives no
    /// version and the record is there.
    Older {
        /// The tool's version, or none.
        own: Option<Version>,
        /// The record, of a newer version, boxed so that a refusal stays
        /// small beside the start that it answers.
        newest: Box<Newest>,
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
                match own {
                    Some(own) => write!(f, "{own} is older than {}", newest.version)?,
                    None => write!(
                        f,
                        "this tool gives no version, so it is older than {}",
                        newest.version
                    )?,
                }
                f.write_str(", which has run as this resident")?;
                if let Some(program) = &newest.program {
                    write!(f, " ({})", program.display())?;
                }
                write!(
                    f,
                    ": run {} or newer, or remove {} to run ",
                    newest.version,
                    file.display()
                )?;
                match own {
                    Some(own) => write!(f, "{own} on purpose"),
                    None => f.write_str("it on purpose"),
                }
            }
            Refused::Unread(unread) => write!(f, "{unread}; remove it to start a resident"),
        }
    }
}

impl std::error::Error for Refused {}

/// The record in `state`, where a tool of the version `own`, or of none,
/// may start a resident, or why it starts none. A tool older than the
/// record starts none, so a tool of no version starts one only where no
/// record is there; a record that does not read refuses every tool
/// (an-older-client-never-ends-a-newer-resident,
/// a-tool-reads-its-version-from-the-package-that-installed-it).
pub(crate) fn admit(state: &Path, own: Option<&Version>) -> Result<Option<Newest>, Refused> {
    match Newest::read(state).map_err(Refused::Unread)? {
        Some(newest) if older(own, Some(&newest.version)) => Err(Refused::Older {
            own: own.cloned(),
            newest: Box::new(newest),
            file: Newest::file(state),
        }),
        newest => Ok(newest),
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
/// record in the state folder `state`, in the order where no version is
/// older than every version
/// (an-older-client-never-ends-a-newer-resident,
/// a-tool-reads-its-version-from-the-package-that-installed-it):
///
/// | A resident answers | client | Reach |
/// |---|---|---|
/// | yes | newer than the resident, and not older than the record | [`Reach::TakeOver`] |
/// | yes | any other | [`Reach::Use`] |
/// | no | not older than the record, or no record is there | [`Reach::Start`] |
/// | no | older than the record, or the record does not read | [`Reach::StartNone`] |
///
/// So a client of a version takes over from a resident of no version
/// where it is not older than the record. A client of no version uses any
/// resident as it is, and starts one only where no record is there.
pub fn reach(state: &Path, own: &str, answered: Option<&str>) -> Reach {
    let own = Version::parse(own);
    match answered {
        Some(resident) => {
            let not_older_than_record = match Newest::read(state) {
                Ok(newest) => !older(own.as_ref(), newest.as_ref().map(|newest| &newest.version)),
                Err(_) => false,
            };
            if newer(own.as_ref(), Version::parse(resident).as_ref()) && not_older_than_record {
                Reach::TakeOver
            } else {
                Reach::Use
            }
        }
        None => match admit(state, own.as_ref()) {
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
