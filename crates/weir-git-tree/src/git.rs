//! git, asked about the checkout that holds a folder and never one that
//! the environment names: where the checkout is, the id of its tracked
//! files as they are on disk, and the files whose change moves that id.

use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The variables with which an environment names another checkout, its
/// parts or another reading of its paths. git runs without them, and with
/// every other, so it reads the user's own configuration, under which the
/// checkout was written.
const ANOTHER_CHECKOUTS: [&str; 15] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_IMPLICIT_WORK_TREE",
    "GIT_COMMON_DIR",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_QUARANTINE_PATH",
    "GIT_NAMESPACE",
    "GIT_PREFIX",
    "GIT_ATTR_SOURCE",
    "GIT_LITERAL_PATHSPECS",
    "GIT_GLOB_PATHSPECS",
    "GIT_NOGLOB_PATHSPECS",
    "GIT_ICASE_PATHSPECS",
];

/// An environment as a value, so that a test gives one and changes none.
pub(crate) type Environment = Vec<(OsString, OsString)>;

/// The checkout that holds a folder, and where its git folder keeps each
/// part that a build reads.
pub(crate) struct Checkout<'a> {
    environment: &'a Environment,
    root: PathBuf,
    index: PathBuf,
    objects: PathBuf,
    log: PathBuf,
    head: PathBuf,
    refs: PathBuf,
}

impl<'a> Checkout<'a> {
    /// The checkout that holds `folder`, or git's words where none does.
    pub(crate) fn holding(folder: &Path, environment: &'a Environment) -> Result<Self, String> {
        let mut args = vec!["rev-parse", "--path-format=absolute", "--show-toplevel"];
        for part in ["index", "objects", "logs/HEAD", "HEAD", "refs"] {
            args.extend(["--git-path", part]);
        }
        let said = text(git(folder, environment, &[], &args)?)?;
        let paths: Vec<PathBuf> = said.lines().map(PathBuf::from).collect();
        let [root, index, objects, log, head, refs] = <[PathBuf; 6]>::try_from(paths)
            .map_err(|_| format!("git gave no path for each part of the checkout: {said}"))?;
        Ok(Checkout {
            environment,
            root,
            index,
            objects,
            log,
            head,
            refs,
        })
    }

    /// The id of the checkout's tracked files as they are on disk. git
    /// writes a new index and new objects to answer, so it is given a copy
    /// of the index and an empty folder of objects, both in `scratch`,
    /// which this makes and removes.
    pub(crate) fn tree_id(&self, scratch: &Path) -> Result<String, String> {
        let failed = |error: io::Error| format!("{}: {error}", scratch.display());
        if scratch.exists() {
            fs::remove_dir_all(scratch).map_err(failed)?;
        }
        let id = self.tree_id_in(scratch);
        fs::remove_dir_all(scratch).map_err(failed)?;
        id
    }

    fn tree_id_in(&self, scratch: &Path) -> Result<String, String> {
        let objects = scratch.join("objects");
        fs::create_dir_all(&objects).map_err(|error| format!("{}: {error}", objects.display()))?;
        let index = scratch.join("index");
        copy_with_its_time(&self.index, &index)
            .map_err(|error| format!("{}: {error}", self.index.display()))?;
        let alternates = quoted(&self.objects)?;
        let with = [
            ("GIT_INDEX_FILE", index.as_os_str()),
            ("GIT_OBJECT_DIRECTORY", objects.as_os_str()),
            (
                "GIT_ALTERNATE_OBJECT_DIRECTORIES",
                OsStr::new(alternates.as_str()),
            ),
        ];
        // A split index and a monitor of files would each write in the
        // checkout's own git folder.
        let own = ["-c", "core.splitIndex=false", "-c", "core.fsmonitor=false"];
        let run = |args: &[&str]| {
            git(
                &self.root,
                self.environment,
                &with,
                &[own.as_slice(), args].concat(),
            )
        };
        run(&["add", "--update"])?;
        Ok(text(run(&["write-tree"])?)?.trim().to_string())
    }

    /// The files whose change is a move of HEAD or an edit of a tracked
    /// file under `paths`, git pathspecs from the checkout's root. git
    /// writes a line to HEAD's log at each move of HEAD; where it keeps no
    /// log, `HEAD` and the folder `refs` change in its place. Each path is
    /// there, since a build that watches a missing file runs its script
    /// every time.
    pub(crate) fn watched(&self, paths: &[&str]) -> Result<Vec<PathBuf>, String> {
        let mut watched = if self.log.is_file() {
            vec![self.log.clone()]
        } else {
            vec![self.head.clone(), self.refs.clone()]
        };
        let args = [["ls-files", "-z", "--"].as_slice(), paths].concat();
        let listed = git(&self.root, self.environment, &[], &args)?;
        watched.extend(
            listed
                .split(|byte| *byte == 0)
                .filter(|name| !name.is_empty())
                .map(|name| self.root.join(String::from_utf8_lossy(name).as_ref())),
        );
        // A file in conflict is listed once for each side.
        watched.dedup();
        watched.retain(|path| path.exists());
        Ok(watched)
    }
}

/// Copies the index at `from`, where there is one, and gives the copy the
/// time of the original. git trusts a file's size and time only where the
/// file is older than the index, so a newer copy would hide a change of the
/// same length made in the second of the index's last write.
fn copy_with_its_time(from: &Path, to: &Path) -> io::Result<()> {
    let mut original = match File::open(from) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        opened => opened?,
    };
    let mut copy = File::create(to)?;
    io::copy(&mut original, &mut copy)?;
    copy.set_modified(original.metadata()?.modified()?)
}

/// `path` as git reads one of a list of paths, in quotes, so that a colon
/// in it ends no path.
fn quoted(path: &Path) -> Result<String, String> {
    let text = path
        .to_str()
        .ok_or_else(|| format!("{} is not UTF-8", path.display()))?;
    Ok(format!(
        "\"{}\"",
        text.replace('\\', "\\\\").replace('"', "\\\"")
    ))
}

fn text(bytes: Vec<u8>) -> Result<String, String> {
    String::from_utf8(bytes).map_err(|error| format!("git's answer is not UTF-8: {error}"))
}

/// What git prints for `args` in `folder`, with `environment` but for the
/// names of another checkout, and with the variables `with`; or git's own
/// words where it fails.
fn git(
    folder: &Path,
    environment: &Environment,
    with: &[(&str, &OsStr)],
    args: &[&str],
) -> Result<Vec<u8>, String> {
    let kept = environment
        .iter()
        .filter(|(name, _)| !ANOTHER_CHECKOUTS.iter().any(|other| name == other));
    let output = Command::new("git")
        .arg("-C")
        .arg(folder)
        .args(args)
        .env_clear()
        .envs(kept.map(|(name, value)| (name, value)))
        .envs(with.iter().copied())
        .output()
        .map_err(|error| format!("git did not run: {error}"))?;
    if output.status.success() {
        return Ok(output.stdout);
    }
    let words = String::from_utf8_lossy(&output.stderr).trim().to_string();
    Err(if words.is_empty() {
        format!("git ended with {}", output.status)
    } else {
        words
    })
}
