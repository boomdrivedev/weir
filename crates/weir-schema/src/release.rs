//! The schema's folder at the stable release before, read through git from
//! the repository that holds the folder on the disk
//! (weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).
//!
//! Each git command runs at the repository's root, in one language, with
//! the variables that would point git at another repository, work tree,
//! index or object store removed, so a task run from a hook reads the
//! folder's own repository. No command reaches a remote or writes, and
//! each ends before the call returns
//! (no-crate-keeps-state-or-outlives-its-call).

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use crate::tree::Tree;

/// The variables that would point git at another repository, work tree,
/// index or object store than the one that holds the schema's folder.
const REDIRECTS: [&str; 7] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_COMMON_DIR",
    "GIT_QUARANTINE_PATH",
];

/// Runs git in `dir` with `args`, `input` on its standard input, and gives
/// what it printed and how it ended, or why it could not be run.
fn git(dir: &Path, args: &[&str], input: Option<Vec<u8>>) -> Result<Output, String> {
    let mut command = Command::new("git");
    command.args(args).current_dir(dir);
    for name in REDIRECTS {
        command.env_remove(name);
    }
    command
        .env("LC_ALL", "C")
        .env("GIT_LITERAL_PATHSPECS", "1")
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command
        .spawn()
        .map_err(|error| format!("git could not be run from PATH: {error}"))?;
    let writer = input.and_then(|input| {
        let mut stdin = child.stdin.take()?;
        Some(std::thread::spawn(move || stdin.write_all(&input)))
    });
    let output = child
        .wait_with_output()
        .map_err(|error| format!("git did not end: {error}"))?;
    if let Some(writer) = writer {
        if !matches!(writer.join(), Ok(Ok(()))) && output.status.success() {
            return Err(format!("git {} did not read its input", args[0]));
        }
    }
    Ok(output)
}

/// What git said on standard error, on one line, or `none` where it said
/// nothing.
fn words(output: &Output, none: &str) -> String {
    let text = String::from_utf8_lossy(&output.stderr);
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    if lines.is_empty() {
        none.to_string()
    } else {
        lines.join(" / ")
    }
}

/// The root of the repository that holds `schema_dir`, and the folder's
/// path in it, written with `/` and ending in `/`, or empty at the root.
fn repository(schema_dir: &Path) -> Result<(PathBuf, String), String> {
    let output = git(
        schema_dir,
        &["rev-parse", "--show-toplevel", "--show-prefix"],
        None,
    )?;
    if !output.status.success() {
        return Err(words(&output, "it lies in no git repository"));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let mut lines = text.lines();
    match (lines.next(), lines.next()) {
        (Some(root), prefix) if !root.is_empty() => {
            Ok((PathBuf::from(root), prefix.unwrap_or("").to_string()))
        }
        _ => Err("it lies in no work tree of a git repository".to_string()),
    }
}

/// The commit that `release` names in the repository at `root`.
fn commit(root: &Path, release: &str) -> Result<String, String> {
    let revision = format!("{release}^{{commit}}");
    let output = git(
        root,
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            "--end-of-options",
            &revision,
        ],
        None,
    )?;
    let id = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if !output.status.success() || id.is_empty() {
        return Err(words(&output, "it names no commit of the repository"));
    }
    Ok(id)
}

/// Each blob under `prefix` at `commit`: its object id and its path below
/// `prefix`.
fn blobs(root: &Path, commit: &str, prefix: &str) -> Result<Vec<(String, String)>, String> {
    let mut args = vec!["ls-tree", "-r", "-z", commit, "--"];
    if !prefix.is_empty() {
        args.push(prefix);
    }
    let output = git(root, &args, None)?;
    if !output.status.success() {
        return Err(words(&output, "git ls-tree failed and said nothing"));
    }
    let mut found = Vec::new();
    for record in output.stdout.split(|&byte| byte == 0) {
        if record.is_empty() {
            continue;
        }
        let record = String::from_utf8_lossy(record);
        let Some((meta, path)) = record.split_once('\t') else {
            return Err(format!("git ls-tree wrote what weir cannot read: {record}"));
        };
        let mut fields = meta.split(' ');
        let (Some(_mode), Some(kind), Some(object)) = (fields.next(), fields.next(), fields.next())
        else {
            return Err(format!("git ls-tree wrote what weir cannot read: {record}"));
        };
        if kind != "blob" {
            continue;
        }
        if let Some(below) = path.strip_prefix(prefix) {
            found.push((object.to_string(), below.to_string()));
        }
    }
    Ok(found)
}

/// The bytes of each object in `objects`, in their order, read in one run
/// of `git cat-file --batch`.
fn contents(root: &Path, objects: &[&str]) -> Result<Vec<Vec<u8>>, String> {
    if objects.is_empty() {
        return Ok(Vec::new());
    }
    let input: Vec<u8> = objects
        .iter()
        .flat_map(|object| format!("{object}\n").into_bytes())
        .collect();
    let output = git(root, &["cat-file", "--batch"], Some(input))?;
    if !output.status.success() {
        return Err(words(&output, "git cat-file failed and said nothing"));
    }
    let unreadable = || "git cat-file wrote what weir cannot read".to_string();
    let mut rest = output.stdout.as_slice();
    let mut read = Vec::new();
    for object in objects {
        let end = rest
            .iter()
            .position(|&byte| byte == b'\n')
            .ok_or_else(unreadable)?;
        let header = String::from_utf8_lossy(&rest[..end]).into_owned();
        rest = &rest[end + 1..];
        let mut fields = header.split(' ');
        let (Some(_), Some(kind), Some(size)) = (fields.next(), fields.next(), fields.next())
        else {
            return Err(format!("the object {object} cannot be read: {header}"));
        };
        let size: usize = size.parse().map_err(|_| unreadable())?;
        if kind != "blob" || rest.len() < size + 1 {
            return Err(format!("the object {object} cannot be read: {header}"));
        }
        read.push(rest[..size].to_vec());
        rest = &rest[size + 1..];
    }
    Ok(read)
}

/// The schema's folder at `schema_dir` as the revision `release` holds it,
/// read from the git repository that holds the folder, at the path the
/// folder has in it now: each file by its path below the folder. A
/// revision that holds no folder there gives an empty tree. Where the
/// folder lies in no repository, git cannot be run, `release` names no
/// commit, or the commit's tree cannot be read, it gives git's words.
pub(crate) fn read_release(schema_dir: &Path, release: &str) -> Result<Tree, String> {
    let (root, prefix) = repository(schema_dir)?;
    let commit = commit(&root, release)?;
    let blobs = blobs(&root, &commit, &prefix)?;
    let objects: Vec<&str> = blobs.iter().map(|(object, _)| object.as_str()).collect();
    let bytes = contents(&root, &objects)?;
    Ok(blobs
        .iter()
        .zip(bytes)
        .fold(Tree::new(), |tree, ((_, path), bytes)| {
            tree.file(path, bytes)
        }))
}
