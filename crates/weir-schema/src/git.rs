//! The releases of the git repository that holds a schema's folder, read
//! through the `git` on the caller's `PATH`
//! (weir-schema-holds-each-released-version-to-its-first-release-tag-through-git).
//!
//! Each command runs at the repository's root, in one language, with the
//! variables that would point git at another repository, work tree, index
//! or object store removed, so a task run from a hook reads the folder's
//! own repository. No command reaches a remote or writes, and each ends
//! before the call returns (no-crate-keeps-state-or-outlives-its-call).
//! git runs through std's `Command`, as `node` does for the TypeScript: the
//! check runs in a gate task's process, which has no resident to start it.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Seek, SeekFrom, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::released::{releases as release_tags, Release};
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

/// Runs `git <args>` in the folder `at`, `input` on its standard input,
/// and gives what it wrote on standard output. `Err` is git's words, on one
/// line: it could not be run, or it exited other than 0.
fn git(at: &Path, args: &[&str], input: Option<&[u8]>) -> Result<Vec<u8>, String> {
    let mut command = Command::new("git");
    command.current_dir(at).args(args);
    for name in REDIRECTS {
        command.env_remove(name);
    }
    command
        .env("LC_ALL", "C")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_LITERAL_PATHSPECS", "1");
    let call = format!("git {}", args.first().copied().unwrap_or_default());
    match input {
        // The input goes through an unnamed file, so git never waits on a
        // pipe that this call has not read.
        Some(input) => {
            let file = (|| {
                let mut file = tempfile::tempfile()?;
                file.write_all(input)?;
                file.seek(SeekFrom::Start(0))?;
                Ok::<_, std::io::Error>(file)
            })()
            .map_err(|error| format!("{call}: its input could not be written: {error}"))?;
            command.stdin(Stdio::from(file));
        }
        None => {
            command.stdin(Stdio::null());
        }
    }
    let output = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|error| format!("git could not be run from PATH: {error}"))?;
    if output.status.success() {
        return Ok(output.stdout);
    }
    let said: Vec<String> = String::from_utf8_lossy(&output.stderr)
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect();
    Err(if said.is_empty() {
        format!("{call} ended with {}, saying nothing", output.status)
    } else {
        format!("{call}: {}", said.join(" / "))
    })
}

/// Each release of the repository that holds the folder `schema_dir`, in
/// the order of their numbers, with the folder as each release held it at
/// the path it has now. `Err` is git's words.
pub(crate) fn releases(schema_dir: &Path) -> Result<Vec<Release>, String> {
    let shown = git(
        schema_dir,
        &["rev-parse", "--show-toplevel", "--show-prefix"],
        None,
    )?;
    let shown = String::from_utf8_lossy(&shown);
    let mut lines = shown.lines();
    let (Some(root), prefix) = (lines.next(), lines.next().unwrap_or_default()) else {
        return Err("git rev-parse named no repository".into());
    };
    let root = PathBuf::from(root);
    let refs = git(
        &root,
        &["for-each-ref", "--format=%(refname:strip=2)", "refs/tags"],
        None,
    )?;
    let refs = String::from_utf8_lossy(&refs);
    let tags = release_tags(refs.lines());

    let mut listed = Vec::new();
    for tag in &tags {
        let at = format!("refs/tags/{}", tag.name);
        let mut args = vec!["ls-tree", "-r", "-z", at.as_str(), "--"];
        if !prefix.is_empty() {
            args.push(prefix);
        }
        listed.push(files(&git(&root, &args, None)?, prefix));
    }

    let ids: BTreeSet<&str> = listed
        .iter()
        .flat_map(|files| files.values().map(String::as_str))
        .collect();
    let objects = read_objects(&root, &ids)?;
    Ok(tags
        .into_iter()
        .zip(&listed)
        .map(|(tag, files)| {
            let tree = files.iter().fold(Tree::new(), |tree, (path, id)| {
                tree.file(path, objects[id.as_str()].clone())
            });
            Release { tag, tree }
        })
        .collect())
}

/// Each file `git ls-tree -r -z` listed under the folder `prefix`, by its
/// path in the folder, with its object's id. An entry that is no file, a
/// submodule's commit, is left out.
fn files(listed: &[u8], prefix: &str) -> BTreeMap<String, String> {
    let mut files = BTreeMap::new();
    for record in listed.split(|byte| *byte == 0) {
        let record = String::from_utf8_lossy(record);
        let Some((meta, path)) = record.split_once('\t') else {
            continue;
        };
        let mut meta = meta.split(' ');
        let (Some(_mode), Some("blob"), Some(id)) = (meta.next(), meta.next(), meta.next()) else {
            continue;
        };
        if let Some(path) = path.strip_prefix(prefix).filter(|path| !path.is_empty()) {
            files.insert(path.to_string(), id.to_string());
        }
    }
    files
}

/// The bytes of each object `ids` names, each read once, through one
/// `git cat-file --batch`.
fn read_objects<'a>(
    root: &Path,
    ids: &BTreeSet<&'a str>,
) -> Result<BTreeMap<&'a str, Vec<u8>>, String> {
    if ids.is_empty() {
        return Ok(BTreeMap::new());
    }
    let input: String = ids.iter().map(|id| format!("{id}\n")).collect();
    let out = git(root, &["cat-file", "--batch"], Some(input.as_bytes()))?;
    let mut objects = BTreeMap::new();
    let mut rest = out.as_slice();
    for id in ids {
        let unread = || format!("git cat-file: the object {id} could not be read");
        let end = rest
            .iter()
            .position(|byte| *byte == b'\n')
            .ok_or_else(unread)?;
        let header = String::from_utf8_lossy(&rest[..end]);
        let size: usize = header
            .split(' ')
            .nth(2)
            .and_then(|size| size.parse().ok())
            .ok_or_else(|| format!("git cat-file: {header}"))?;
        let body = rest.get(end + 1..end + 1 + size).ok_or_else(unread)?;
        objects.insert(*id, body.to_vec());
        rest = rest.get(end + 2 + size..).unwrap_or_default();
    }
    Ok(objects)
}
