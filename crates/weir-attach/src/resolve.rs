//! Which drive a tool takes: the drive it names, else its variable's, else
//! the drive that keeps the repository it runs in, else the host's default
//! drive, each read against the list of the host's drives
//! (a-tool-takes-the-named-drive-else-its-repositorys-else-the-default,
//! weir-attach-lists-the-hosts-drives-and-takes-each-tools-drive).
//!
//! The rule reads only the list that its caller gives: no file, no
//! environment variable and no setting. Each tool reads its own flag and
//! its own variable, and gives their values.

use std::fmt;
use std::path::PathBuf;

use crate::drives::{is_drive_id, HostDrives, KeptDrive, OWN_FORMAT};

/// What a tool gives to take its drive. An empty value is one not given.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DriveAsk<'a> {
    /// The drive that the tool names, as its `--drive` gives it: an id or
    /// a name.
    pub named: Option<&'a str>,
    /// The value of the tool's drive variable: an id or a name.
    pub variable: Option<&'a str>,
    /// The repository that the tool runs in, `<owner>/<name>`.
    pub repository: Option<&'a str>,
}

/// Which of the four gave a tool its drive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriveFrom {
    /// The drive that the tool names.
    Named,
    /// The drive that the tool's variable names.
    Variable,
    /// The drive that keeps the repository that the tool runs in.
    Repository,
    /// The host's default drive.
    Default,
}

/// The drive that a tool takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TakenDrive {
    /// The drive's id.
    pub id: String,
    /// Which of the four gave it.
    pub from: DriveFrom,
    /// The drive's entry in the list of the host's drives. `None` where
    /// the tool named an id that no `host.toml` of the host lists, as a CI
    /// job does with no `host.toml`
    /// (a-ci-job-reaches-its-drives-timber-store-by-its-forge-identity).
    pub kept: Option<KeptDrive>,
}

/// Why weir took no drive for a tool. Each variant holds what its words
/// name, and the words name no flag and no variable: each tool says its
/// own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DriveError {
    /// The tool, or its variable, named a name that two or more listed
    /// drives hold.
    OneNameTwoDrives {
        /// Whether the tool or its variable named it.
        from: DriveFrom,
        /// The name.
        name: String,
        /// The id of each listed drive of that name, in the list's order.
        ids: Vec<String>,
    },
    /// The tool, or its variable, named text that no listed drive has as
    /// its id or its name, and that is not of a drive id's form.
    NotADrive {
        /// Whether the tool or its variable named it.
        from: DriveFrom,
        /// The text.
        text: String,
    },
    /// Two or more listed drives keep the repository that the tool runs
    /// in.
    TwoDrivesKeep {
        /// The repository, as the tool gave it.
        repository: String,
        /// The id of each listed drive that keeps it, in the list's order.
        ids: Vec<String>,
    },
    /// The host's own `host.toml` names no default drive, or is not there.
    NoDefault {
        /// The host's own `host.toml`.
        own: PathBuf,
        /// Whether the host's own `host.toml` is there.
        there: bool,
        /// The repository that the tool runs in, which no listed drive
        /// keeps, where it gave one.
        repository: Option<String>,
    },
    /// The host's own `host.toml` names a default drive that no
    /// `host.toml` of the host lists.
    DefaultNotKept {
        /// The host's own `host.toml`.
        own: PathBuf,
        /// The default drive's id, as the file names it.
        id: String,
        /// The repository that the tool runs in, which no listed drive
        /// keeps, where it gave one.
        repository: Option<String>,
    },
    /// A `host.toml` of the host does not read, and weir finds the drive
    /// asked for in no file that reads, so the file that does not read
    /// could hold it
    /// (a-drives-store-syncs-through-the-first-accounts-host-toml-that-names-it).
    Unread {
        /// Which of the four asked for the drive.
        from: DriveFrom,
        /// What was asked: the name or the id that the tool or its
        /// variable gave, the repository, or the default drive's id where
        /// the host's own file names one.
        asked: Option<String>,
        /// The words of each `host.toml` that does not read, each naming
        /// the file and its refusals, in the order the files were read.
        unread: Vec<String>,
    },
}

impl fmt::Display for DriveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DriveError::OneNameTwoDrives { from, name, ids } => write!(
                f,
                "{}, and the host lists {} drives of that name, {}: name the drive by its id",
                asked(*from, Some(name)),
                ids.len(),
                listing(ids)
            ),
            DriveError::NotADrive { from, text } => write!(
                f,
                "{}, and the host lists no drive of that id or that name, and `{text}` is not a drive's id, which is letters, digits, `-` and `_`",
                asked(*from, Some(text))
            ),
            DriveError::TwoDrivesKeep { repository, ids } => write!(
                f,
                "no drive was named, and the host lists {} drives that keep `{repository}`, {}: name the drive",
                ids.len(),
                listing(ids)
            ),
            DriveError::NoDefault {
                own,
                there: true,
                repository,
            } => write!(
                f,
                "{}, and {} names no default drive: give it a `default_drive`",
                unnamed(repository.as_deref()),
                own.display()
            ),
            DriveError::NoDefault {
                own,
                there: false,
                repository,
            } => write!(
                f,
                "{}, and the host keeps no default drive: write {} with `format = \"{OWN_FORMAT}\"` and a `default_drive`",
                unnamed(repository.as_deref()),
                own.display()
            ),
            DriveError::DefaultNotKept {
                own,
                id,
                repository,
            } => write!(
                f,
                "{}, and the default drive `{id}` that {} names is listed by no host.toml of the host",
                unnamed(repository.as_deref()),
                own.display()
            ),
            DriveError::Unread {
                from,
                asked: what,
                unread,
            } => write!(
                f,
                "{}, and no host.toml of the host that reads lists it, beside a host.toml that does not read:\n{}",
                asked(*from, what.as_deref()),
                unread.join("\n")
            ),
        }
    }
}

impl std::error::Error for DriveError {}

/// What the tool asked for, as the words of a refusal begin.
fn asked(from: DriveFrom, what: Option<&str>) -> String {
    match (from, what) {
        (DriveFrom::Named, Some(text)) => format!("the drive `{text}` was named"),
        (DriveFrom::Variable, Some(text)) => format!("the variable named the drive `{text}`"),
        (DriveFrom::Repository, Some(repository)) => {
            format!("no drive was named, and the drive that keeps `{repository}` was asked for")
        }
        (DriveFrom::Default, Some(id)) => {
            format!("no drive was named, and the default drive `{id}` was asked for")
        }
        _ => "no drive was named, and the default drive was asked for".to_string(),
    }
}

/// What a tool that names no drive asked for, as the words of a refusal of
/// the default begin.
fn unnamed(repository: Option<&str>) -> String {
    match repository {
        Some(repository) => format!("no drive was named, and no drive keeps `{repository}`"),
        None => "no drive was named, and no repository was given".to_string(),
    }
}

/// The ids, each in backticks: `` `d1` and `d2` ``, or `` `d1`, `d2` and `d3` ``.
fn listing(ids: &[String]) -> String {
    let quoted: Vec<String> = ids.iter().map(|id| format!("`{id}`")).collect();
    match quoted.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
        None => String::new(),
    }
}

/// The value given, where it is not empty.
fn given(value: Option<&str>) -> Option<&str> {
    value.filter(|value| !value.is_empty())
}

impl HostDrives {
    /// Takes a tool's drive from what it gives: the drive it names, else
    /// its variable's, else the one listed drive that keeps its
    /// repository, else the host's default drive
    /// (a-tool-takes-the-named-drive-else-its-repositorys-else-the-default).
    ///
    /// A named drive, or a variable's, is the listed drive of that id, else
    /// the one listed drive of that name, else an id that no `host.toml`
    /// lists, taken as given. Where a `host.toml` of the host does not
    /// read, each drive that weir finds in no file that reads is refused,
    /// naming that file, and a drive that a file that reads lists is taken
    /// whatever the other holds.
    pub fn take_drive(&self, ask: &DriveAsk<'_>) -> Result<TakenDrive, DriveError> {
        if let Some(text) = given(ask.named) {
            return self.by_id_or_name(text, DriveFrom::Named);
        }
        if let Some(text) = given(ask.variable) {
            return self.by_id_or_name(text, DriveFrom::Variable);
        }
        let repository = given(ask.repository);
        if let Some(repository) = repository {
            let keeping: Vec<&KeptDrive> = self
                .drives
                .iter()
                .filter(|drive| drive.keeps(repository))
                .collect();
            match keeping[..] {
                [drive] => return Ok(taken(drive, DriveFrom::Repository)),
                [] if !self.unread.is_empty() => {
                    return Err(self.unread(DriveFrom::Repository, Some(repository)))
                }
                [] => {}
                _ => {
                    return Err(DriveError::TwoDrivesKeep {
                        repository: repository.to_string(),
                        ids: keeping.iter().map(|drive| drive.id.clone()).collect(),
                    })
                }
            }
        }
        self.default(repository)
    }

    /// The listed drive whose id is `text`, else the one listed drive whose
    /// name it is, else the drive of that id that the host does not list.
    fn by_id_or_name(&self, text: &str, from: DriveFrom) -> Result<TakenDrive, DriveError> {
        if let Some(drive) = self.drives.iter().find(|drive| drive.id == text) {
            return Ok(taken(drive, from));
        }
        let named: Vec<&KeptDrive> = self
            .drives
            .iter()
            .filter(|drive| drive.name.as_deref() == Some(text))
            .collect();
        match named[..] {
            [drive] => Ok(taken(drive, from)),
            [] if !self.unread.is_empty() => Err(self.unread(from, Some(text))),
            [] if is_drive_id(text) => Ok(TakenDrive {
                id: text.to_string(),
                from,
                kept: None,
            }),
            [] => Err(DriveError::NotADrive {
                from,
                text: text.to_string(),
            }),
            _ => Err(DriveError::OneNameTwoDrives {
                from,
                name: text.to_string(),
                ids: named.iter().map(|drive| drive.id.clone()).collect(),
            }),
        }
    }

    /// The listed drive whose id the host's own `host.toml` gives as its
    /// `default_drive`, in whichever file the drive is listed.
    fn default(&self, repository: Option<&str>) -> Result<TakenDrive, DriveError> {
        let id = self.default_drive.as_deref();
        if let Some(drive) = id.and_then(|id| self.drives.iter().find(|drive| drive.id == id)) {
            return Ok(taken(drive, DriveFrom::Default));
        }
        if !self.unread.is_empty() {
            return Err(self.unread(DriveFrom::Default, id));
        }
        let own = self.own.clone();
        let repository = repository.map(str::to_string);
        Err(match id {
            None => DriveError::NoDefault {
                own,
                there: self.own_read,
                repository,
            },
            Some(id) => DriveError::DefaultNotKept {
                own,
                id: id.to_string(),
                repository,
            },
        })
    }

    /// The refusal of a drive that a file that does not read could hold.
    fn unread(&self, from: DriveFrom, asked: Option<&str>) -> DriveError {
        DriveError::Unread {
            from,
            asked: asked.map(str::to_string),
            unread: self.unread.iter().map(ToString::to_string).collect(),
        }
    }
}

/// The listed drive `drive`, taken from `from`.
fn taken(drive: &KeptDrive, from: DriveFrom) -> TakenDrive {
    TakenDrive {
        id: drive.id.clone(),
        from,
        kept: Some(drive.clone()),
    }
}
