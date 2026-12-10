//! What the generator writes, written into folders or held against what
//! they hold.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use crate::check::{check_schema, Form, Refusal, Schema};
use crate::tree::{read_schema, ReadError};
use crate::{rust, typescript, Files, GenerateError};

/// Which side a folder holds: the Rust, or the TypeScript.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `mod.rs` and `v<N>.rs`.
    Rust,
    /// `v<N>.ts`.
    TypeScript,
}

impl Kind {
    /// Whether `name` is a file the generator writes on this side, for some
    /// version.
    fn writes(self, name: &str) -> bool {
        let number = match self {
            Kind::Rust if name == "mod.rs" => return true,
            Kind::Rust => name.strip_suffix(".rs"),
            Kind::TypeScript => name.strip_suffix(".ts"),
        }
        .and_then(|stem| stem.strip_prefix('v'));
        number.is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    }
}

/// The folders the generator writes into, or that the check reads, either
/// of which may be left out, and the form of the schema it reads.
#[derive(Debug, Clone, Copy, Default)]
pub struct Outputs<'a> {
    /// Whether the schema is a store's or a schema of calls.
    pub form: Form,
    /// The folder of the Rust.
    pub rust: Option<&'a Path>,
    /// The folder of the TypeScript.
    pub typescript: Option<&'a Path>,
}

/// One file where a folder differs from what the generator would write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Difference {
    /// The file, in its folder.
    pub path: PathBuf,
    /// How it differs.
    pub how: How,
}

/// How a file differs from what the generator would write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum How {
    /// It holds other bytes.
    Differs,
    /// The generator would write it, and the folder holds none.
    Missing,
    /// It is a file the generator writes, for a version the schema holds
    /// no longer.
    NoVersion,
}

impl fmt::Display for Difference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let how = match self.how {
            How::Differs => "differs from what weir schema gen writes",
            How::Missing => "is missing: weir schema gen writes it",
            How::NoVersion => "names no version of the schema",
        };
        write!(f, "{}: {how}", self.path.display())
    }
}

/// Why the generator wrote nothing, or the check could not compare.
#[derive(Debug)]
pub enum Failure {
    /// The schema's folder, or an output folder, could not be read.
    Read(ReadError),
    /// The schema breaks its form: every refusal.
    Refused(Vec<Refusal>),
    /// The generator could not write from the schema, `node` among it.
    Generate(GenerateError),
    /// A file could not be written.
    Write(PathBuf, io::Error),
    /// The stable check could not read the stable release before from the
    /// repository that holds the schema's folder: the folder lies in no
    /// repository, git cannot be run, the revision names no commit, or the
    /// commit's tree cannot be read
    /// (weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).
    Repository {
        /// The schema's folder, as the caller named it.
        folder: PathBuf,
        /// The revision of the stable release before, as the caller gave it.
        revision: String,
        /// Why, in git's words where git gave some.
        why: String,
    },
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Failure::Read(error) => error.fmt(f),
            Failure::Refused(refusals) => {
                let lines: Vec<String> = refusals.iter().map(Refusal::to_string).collect();
                f.write_str(&lines.join("\n"))
            }
            Failure::Generate(error) => error.fmt(f),
            Failure::Write(path, error) => {
                write!(f, "{} cannot be written: {error}", path.display())
            }
            Failure::Repository {
                folder,
                revision,
                why,
            } => write!(
                f,
                "{}: the stable release {revision} cannot be read: {why}",
                folder.display()
            ),
        }
    }
}

impl std::error::Error for Failure {}

/// Compares the files the generator would write into a folder of `kind`
/// with what the folder at `dir` holds, and writes nothing. It gives each
/// file that differs, each it would write that is missing, and each file of
/// the kind the generator writes, `mod.rs`, `v<N>.rs` or `v<N>.ts`, that it
/// would not write; it leaves each other file alone. A folder that is not
/// there holds nothing.
pub fn compare(files: &Files, dir: &Path, kind: Kind) -> Result<Vec<Difference>, Failure> {
    let failed = |error| {
        Failure::Read(ReadError {
            path: dir.to_path_buf(),
            error,
        })
    };
    let mut held = Vec::new();
    match std::fs::read_dir(dir) {
        Ok(entries) => {
            for entry in entries {
                let name = entry
                    .map_err(failed)?
                    .file_name()
                    .to_string_lossy()
                    .into_owned();
                if kind.writes(&name) {
                    held.push(name);
                }
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(failed(error)),
    }
    let mut differences = Vec::new();
    for (name, text) in files {
        let path = dir.join(name);
        match std::fs::read(&path) {
            Ok(bytes) if bytes == text.as_bytes() => {}
            Ok(_) => differences.push(Difference {
                path,
                how: How::Differs,
            }),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                differences.push(Difference {
                    path,
                    how: How::Missing,
                });
            }
            Err(error) => return Err(Failure::Read(ReadError { path, error })),
        }
    }
    held.sort();
    for name in held {
        if !files.contains_key(&name) {
            differences.push(Difference {
                path: dir.join(name),
                how: How::NoVersion,
            });
        }
    }
    Ok(differences)
}

/// Reads and checks the schema at `schema_dir` as a schema of the form
/// `outputs` names, and writes in memory what
/// the generator writes for each output `outputs` names: the TypeScript
/// runs `node`, and the Rust alone needs nothing outside weir.
fn written(
    schema_dir: &Path,
    outputs: &Outputs,
) -> Result<(Option<Files>, Option<Files>), Failure> {
    let tree = read_schema(schema_dir).map_err(Failure::Read)?;
    let schema: Schema = check_schema(&tree, outputs.form).map_err(Failure::Refused)?;
    let rust = match outputs.rust {
        Some(_) => Some(rust(&schema).map_err(Failure::Generate)?),
        None => None,
    };
    let typescript = match outputs.typescript {
        Some(_) => Some(typescript(&schema).map_err(Failure::Generate)?),
        None => None,
    };
    Ok((rust, typescript))
}

/// Writes what the generator writes from the schema at `schema_dir` into
/// each folder `outputs` names, making each where it is missing. It writes
/// every file only once all of them are written in memory, so a schema
/// refused, or a TypeScript `node` could not write, writes no file.
pub fn generate(schema_dir: &Path, outputs: &Outputs) -> Result<(), Failure> {
    let (rust, typescript) = written(schema_dir, outputs)?;
    let sides = [(outputs.rust, rust), (outputs.typescript, typescript)];
    for (dir, files) in sides {
        let (Some(dir), Some(files)) = (dir, files) else {
            continue;
        };
        std::fs::create_dir_all(dir).map_err(|error| Failure::Write(dir.to_path_buf(), error))?;
        for (name, text) in files {
            let path = dir.join(name);
            std::fs::write(&path, text).map_err(|error| Failure::Write(path, error))?;
        }
    }
    Ok(())
}

/// Compares what the generator would write from the schema at `schema_dir`
/// with each folder `outputs` names, and writes nothing: no difference
/// means each folder holds what the generator writes.
pub fn check(schema_dir: &Path, outputs: &Outputs) -> Result<Vec<Difference>, Failure> {
    let (rust, typescript) = written(schema_dir, outputs)?;
    let mut differences = Vec::new();
    if let (Some(dir), Some(files)) = (outputs.rust, rust) {
        differences.extend(compare(&files, dir, Kind::Rust)?);
    }
    if let (Some(dir), Some(files)) = (outputs.typescript, typescript) {
        differences.extend(compare(&files, dir, Kind::TypeScript)?);
    }
    Ok(differences)
}
