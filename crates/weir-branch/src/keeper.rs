//! The branch's keeper: reading a branch at one tip, the files at that tip,
//! fetching a remote's branches into its copy, and moving the branch from
//! the tip read to the next.
//!
//! A branch lies on a remote, reached from a bare cache the caller names,
//! its copy, or in a repository with no remote. A fetch brings the
//! remote's tips of the branches it covers into the copy's
//! `refs/weir/<branch>`, in one call; a read gives the tip that the last
//! fetch brought, or that the last write from the copy landed, with no
//! call to the remote, and a copy that no fetch has made reads as no tip
//! (sluice-host-alone-fetches-and-only-when-an-act-asks). A tip once read
//! stays readable whole from the copy however the branch moves after.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use time::{OffsetDateTime, UtcOffset};
use weir_bounded::{Count, Halt};

use crate::git::Git;

/// Files by path, each with its full text: those at a tip, or those a
/// write adds or replaces.
pub type Files = BTreeMap<String, String>;

/// Where a branch lies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// On a remote at `url`, reached from the bare cache at `cache`, where
    /// commits are made and the lock lies.
    Remote { cache: PathBuf, url: String },
    /// In the repository whose git directory is `git_dir`, with no remote.
    Local { git_dir: PathBuf },
}

/// A shared branch: its name, where it lies, the most a try of a git call
/// that reaches its remote may take, `weir-bounded`'s limit, which no
/// caller sets, and its caller's halt, at which each try ends when it
/// comes before the limit
/// (weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote,
/// no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit). Its limit
/// counts from each try's start, unless a test holds the count until its
/// call has begun (a-test-halts-a-call-only-once-the-call-has-begun). Two
/// branches are equal when their names, places, limits and counts are and
/// their halts share one flag.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Branch {
    name: String,
    place: Place,
    pub(crate) limit: Duration,
    pub(crate) halt: Halt,
    pub(crate) count: Count,
}

impl Branch {
    /// The branch `name` on the remote at `url`, through the bare cache at
    /// `cache`, made when it is missing: `Remote::new(cache, url).branch(name)`.
    pub fn remote(
        name: impl Into<String>,
        cache: impl Into<PathBuf>,
        url: impl Into<String>,
    ) -> Branch {
        Remote::new(cache, url).branch(name)
    }

    /// The branch `name` of the repository whose git directory is
    /// `git_dir`, which has no remote.
    pub fn local(name: impl Into<String>, git_dir: impl Into<PathBuf>) -> Branch {
        Branch {
            name: name.into(),
            place: Place::Local {
                git_dir: git_dir.into(),
            },
            limit: weir_bounded::TRY_FOR,
            halt: Halt::default(),
            count: Count::default(),
        }
    }

    /// This branch given its caller's `halt`: each try of a write of it, the
    /// push and the fetch after a refused push, ends at the branch's limit
    /// or at that halt, whichever comes first, and one begun with it set
    /// runs no git. A read makes no try. A branch with no remote makes no
    /// try, and its calls run to their end whatever its halt says
    /// (weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote,
    /// no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit).
    pub fn with_halt(self, halt: Halt) -> Branch {
        Branch { halt, ..self }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn place(&self) -> &Place {
        &self.place
    }

    /// The git directory commits are made in and the lock lies in: the
    /// cache, or the repository's own.
    pub fn git_dir(&self) -> &Path {
        match &self.place {
            Place::Remote { cache, .. } => cache,
            Place::Local { git_dir } => git_dir,
        }
    }

    pub(crate) fn head_ref(&self) -> String {
        format!("refs/heads/{}", self.name)
    }

    /// The cache's record of the remote's tip.
    fn cache_ref(&self) -> String {
        format!("refs/weir/{}", self.name)
    }

    /// Whether the name and the address are ones git can be handed safely:
    /// `Err` names the field and why.
    pub(crate) fn check(&self) -> Result<(), (&'static str, String)> {
        check_name(&self.name).map_err(|reason| ("branch", reason))?;
        if let Place::Remote { url, .. } = &self.place {
            check_url(url).map_err(|reason| ("url", reason))?;
        }
        Ok(())
    }
}

/// A remote and its copy: the bare cache at `cache`, the caller's folder,
/// which holds the branches of the remote at `url` that the last fetch of
/// each brought, under `refs/weir/`, and in which commits are made and the
/// writers' lock lies. A read of the copy makes no call to the remote; a
/// fetch alone brings the remote's tips into it
/// (sluice-host-alone-fetches-and-only-when-an-act-asks). Each try of a
/// call that reaches the remote ends at `weir-bounded`'s limit, which no
/// caller sets, or at its caller's halt, whichever comes first
/// (weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote,
/// no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit). Its limit
/// counts from each try's start, unless a test holds the count until its
/// call has begun (a-test-halts-a-call-only-once-the-call-has-begun). Two
/// remotes are equal when their copies, addresses, limits and counts are
/// and their halts share one flag.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Remote {
    cache: PathBuf,
    url: String,
    pub(crate) limit: Duration,
    pub(crate) halt: Halt,
    pub(crate) count: Count,
}

impl Remote {
    /// The remote at `url`, through the bare cache at `cache`, made by the
    /// first fetch or write that finds it missing.
    pub fn new(cache: impl Into<PathBuf>, url: impl Into<String>) -> Remote {
        Remote {
            cache: cache.into(),
            url: url.into(),
            limit: weir_bounded::TRY_FOR,
            halt: Halt::default(),
            count: Count::default(),
        }
    }

    /// This remote given its caller's `halt`: each try of a fetch from it,
    /// and of a write's push or fetch on a branch of it, ends at the
    /// remote's limit or at that halt, whichever comes first, and one begun
    /// with it set runs no git
    /// (weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote,
    /// no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit).
    pub fn with_halt(self, halt: Halt) -> Remote {
        Remote { halt, ..self }
    }

    /// The branch `name` of this remote, through its copy, with its limit
    /// and its halt.
    pub fn branch(&self, name: impl Into<String>) -> Branch {
        Branch {
            name: name.into(),
            place: Place::Remote {
                cache: self.cache.clone(),
                url: self.url.clone(),
            },
            limit: self.limit,
            halt: self.halt.clone(),
            count: self.count.clone(),
        }
    }

    /// The copy's git directory.
    pub fn cache(&self) -> &Path {
        &self.cache
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    /// Brings into the copy, in one call to the remote, the remote's tip of
    /// each branch in `names` and of every branch under each prefix in
    /// `prefixes`, a prefix being a branch's name followed by `/`. The
    /// copy, a bare repository, is made where it is missing. Once the fetch
    /// ends, the copy holds each branch it covers at the remote's tip, holds
    /// none it covers that the remote no longer holds, and holds every
    /// other branch as it was; a name also brings each branch whose name
    /// begins with it. A branch the remote lacks fails no fetch. A fetch of
    /// no name and no prefix runs no git and makes no copy. A name, a prefix
    /// or an address git cannot be handed is refused before git runs, and a
    /// fetch that git refuses, or that stops at its limit or its caller's
    /// halt, fails, each at [`Step::Fetch`]
    /// (sluice-host-alone-fetches-and-only-when-an-act-asks,
    /// no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit,
    /// no-record-of-weirs-holds-a-secret).
    pub fn fetch(&self, names: &[&str], prefixes: &[&str]) -> Result<(), Failure> {
        fetch(self, names, prefixes)
    }

    /// The name of each branch the copy holds under `prefix`, a branch's
    /// name followed by `/`, in name order: those the last fetch of each
    /// brought or the last write from the copy landed, with no call to the
    /// remote. A copy that no fetch has made lists none, and runs no git. A
    /// prefix or an address git cannot be handed is refused at
    /// [`Step::Read`], as is a copy git cannot list
    /// (sluice-host-alone-fetches-and-only-when-an-act-asks).
    pub fn branches(&self, prefix: &str) -> Result<Vec<String>, Failure> {
        let failed = |said: String| Failure::new(Step::Read, said);
        check_prefix(prefix).map_err(failed)?;
        check_url(&self.url).map_err(failed)?;
        if !self.cache.join("HEAD").is_file() {
            return Ok(Vec::new());
        }
        // A pattern that ends with `/` matches each ref under it, and git
        // gives them in refname order.
        let listed = Git::new(&self.cache)
            .text(
                &[
                    "for-each-ref",
                    "--format=%(refname)",
                    &format!("refs/weir/{prefix}"),
                ],
                None,
            )
            .map_err(failed)?;
        Ok(listed
            .lines()
            .filter_map(|reference| reference.strip_prefix("refs/weir/"))
            .map(str::to_string)
            .collect())
    }
}

/// The one fetch of the crate, [`Remote::fetch`]'s and a write's after a
/// refused push: one try of `git fetch --prune` through `weir-bounded`,
/// with a pattern refspec for each name and each prefix. git's `*` matches
/// the empty string, so `l/main*` brings `l/main`; a pattern matching
/// nothing fails no fetch; and `--prune` removes each ref of the copy that
/// a pattern matches and the remote no longer holds, leaving the others.
pub(crate) fn fetch(remote: &Remote, names: &[&str], prefixes: &[&str]) -> Result<(), Failure> {
    let refused = |reason: String| Failure::new(Step::Fetch, reason);
    for name in names {
        check_name(name).map_err(refused)?;
    }
    for prefix in prefixes {
        check_prefix(prefix).map_err(refused)?;
    }
    check_url(&remote.url).map_err(refused)?;
    if names.is_empty() && prefixes.is_empty() {
        return Ok(());
    }
    make_cache(&remote.cache, Step::Fetch)?;
    let mut args = vec![
        "fetch".to_string(),
        "--quiet".to_string(),
        "--prune".to_string(),
        "--no-tags".to_string(),
        "--no-write-fetch-head".to_string(),
        "--".to_string(),
        remote.url.clone(),
    ];
    args.extend(
        names
            .iter()
            .chain(prefixes)
            .map(|covered| format!("+refs/heads/{covered}*:refs/weir/{covered}*")),
    );
    let fetched = Git::new(&remote.cache)
        .reach(
            &args,
            &remote.url,
            remote.limit,
            &remote.halt,
            &remote.count,
        )
        .map_err(refused)?;
    if fetched.ok() {
        Ok(())
    } else {
        Err(refused(fetched.said()))
    }
}

/// Fetches `branch` alone into its copy, through the one fetch, with the
/// branch's limit and halt: a write's fetch after a refused push. A branch
/// with no remote has no copy, and fetches nothing.
pub(crate) fn fetch_branch(branch: &Branch) -> Result<(), Failure> {
    match &branch.place {
        Place::Remote { cache, url } => {
            let remote = Remote {
                cache: cache.clone(),
                url: url.clone(),
                limit: branch.limit,
                halt: branch.halt.clone(),
                count: branch.count.clone(),
            };
            fetch(&remote, &[&branch.name], &[])
        }
        Place::Local { .. } => Ok(()),
    }
}

/// A prefix of branches' names: a name git can be handed followed by one
/// `/`.
fn check_prefix(prefix: &str) -> Result<(), String> {
    match prefix.strip_suffix('/') {
        Some(name) => check_name(name).map_err(|reason| {
            format!("the prefix `{prefix}` is no branch's name followed by `/`: {reason}")
        }),
        None => Err(format!("the prefix `{prefix}` does not end with `/`")),
    }
}

/// A branch's name, as a ref under `refs/heads/` and a refspec's side may
/// hold it.
fn check_name(name: &str) -> Result<(), String> {
    let refused = |why: &str| Err(format!("the branch `{name}` {why}"));
    if name.is_empty() {
        return Err("the branch is named by nothing".to_string());
    }
    if name.starts_with('-') {
        return refused("begins with `-`");
    }
    if name
        .chars()
        .any(|c| c.is_control() || c.is_whitespace() || "~^:?*[\\".contains(c))
    {
        return refused("holds a character no branch's name holds");
    }
    if name.contains("..") || name.contains("@{") || name == "@" {
        return refused("holds `..` or `@{`, or is `@`");
    }
    if name
        .split('/')
        .any(|segment| segment.is_empty() || segment.starts_with('.') || segment.ends_with(".lock"))
    {
        return refused("has an empty segment, one beginning with `.` or one ending `.lock`");
    }
    if name.ends_with('.') {
        return refused("ends with `.`");
    }
    Ok(())
}

/// A remote's address as every read, fetch and write checks it before git
/// runs: not empty, beginning with no `-`, holding no line break, and never
/// holding a password, which would reach a command line
/// (no-record-of-weirs-holds-a-secret). The refusal names the address
/// without the password. A caller that names an address to a person before
/// its first call checks it here.
pub fn check_url(url: &str) -> Result<(), String> {
    if url.is_empty() {
        return Err("the remote's address is empty".to_string());
    }
    if url.starts_with('-') || url.contains(['\n', '\r', '\0']) {
        return Err("the remote's address begins with `-` or holds a line break".to_string());
    }
    if let Some((scheme, rest)) = url.split_once("://") {
        let end = rest.find('/').unwrap_or(rest.len());
        let (authority, path) = rest.split_at(end);
        if let Some((userinfo, host)) = authority.rsplit_once('@') {
            if let Some((user, _)) = userinfo.split_once(':') {
                return Err(format!(
                    "the remote's address `{scheme}://{user}@{host}{path}` holds a password: \
                     a remote is reached through git's credential helpers"
                ));
            }
        }
    }
    Ok(())
}

/// A path a write may add or a reader may ask for: relative, its segments
/// non-empty and none `.`, `..` or `.git`, holding no NUL or line break.
pub(crate) fn check_path(path: &str) -> Result<(), String> {
    if path.is_empty() {
        return Err("is empty".to_string());
    }
    if path.contains(['\0', '\n', '\r']) {
        return Err("holds a NUL or a line break".to_string());
    }
    if path.starts_with('/') {
        return Err("is not relative".to_string());
    }
    for segment in path.split('/') {
        if segment.is_empty() {
            return Err("has an empty segment".to_string());
        }
        if segment == "." || segment == ".." {
            return Err(format!("has the segment `{segment}`"));
        }
        if segment.eq_ignore_ascii_case(".git") {
            return Err("has the segment `.git`".to_string());
        }
    }
    Ok(())
}

/// A step of the protocol, named when it fails.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Read,
    /// The fetch of branches into a remote's copy, [`Remote::fetch`]'s or a
    /// write's after a refused push, which leaves the copy holding each
    /// branch it covers at the remote's tip. A fetch refused before git
    /// runs, or that git refuses, stops or halts, fails here.
    Fetch,
    Lock,
    Check,
    Commit,
    Move,
}

impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Step::Read => "read",
            Step::Fetch => "fetch",
            Step::Lock => "lock",
            Step::Check => "check",
            Step::Commit => "commit",
            Step::Move => "move",
        })
    }
}

/// A step that failed, with git's, `recfix`'s or the lock's words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub step: Step,
    pub said: String,
}

impl Failure {
    pub(crate) fn new(step: Step, said: impl Into<String>) -> Failure {
        Failure {
            step,
            said: said.into(),
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the {} failed: {}", self.step, self.said)
    }
}

impl std::error::Error for Failure {}

/// A file that could not be read at a tip, naming its path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TipError {
    pub path: String,
    pub reason: String,
}

impl fmt::Display for TipError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "`{}` {}", self.path, self.reason)
    }
}

impl std::error::Error for TipError {}

/// The commit a branch was read at, whose files read as they stood there
/// however the branch moves after.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tip {
    commit: String,
    git_dir: PathBuf,
}

impl Tip {
    pub fn commit(&self) -> &str {
        &self.commit
    }

    /// The message of the commit this tip stands at, as git holds it: the
    /// text after the commit's headers and the blank line that ends them,
    /// read from the copy or the repository with no call to the remote
    /// (weir-branch-reads-its-copy-and-a-write-fetches-only-after-a-refused-push).
    /// A message that is not UTF-8 fails at [`Step::Read`].
    pub fn message(&self) -> Result<String, Failure> {
        let failed = |said: String| {
            Failure::new(
                Step::Read,
                format!("the message of {} could not be read: {said}", self.commit),
            )
        };
        let text = self.commit_text().map_err(failed)?;
        match text.split_once("\n\n") {
            Some((_, message)) => Ok(message.to_string()),
            None => Ok(String::new()),
        }
    }

    /// The time of the commit this tip stands at: its committer's date as
    /// git holds it, to the second and at its offset, read from the copy or
    /// the repository with no call to the remote
    /// (weir-branch-reads-its-copy-and-a-write-fetches-only-after-a-refused-push).
    /// A commit whose `committer` header is missing or does not parse fails
    /// at [`Step::Read`], naming the commit.
    pub fn time(&self) -> Result<OffsetDateTime, Failure> {
        let failed = |said: String| {
            Failure::new(
                Step::Read,
                format!("the time of {} could not be read: {said}", self.commit),
            )
        };
        let text = self.commit_text().map_err(failed)?;
        let headers = text
            .split_once("\n\n")
            .map_or(text.as_str(), |(head, _)| head);
        let committer = headers
            .lines()
            .find_map(|line| line.strip_prefix("committer "))
            .ok_or_else(|| failed("it has no committer".to_string()))?;
        committer_date(committer).ok_or_else(|| {
            failed(format!(
                "its committer `{committer}` holds no date git writes"
            ))
        })
    }

    /// The commit this tip stands at, headers and message, as UTF-8 text.
    fn commit_text(&self) -> Result<String, String> {
        let ran = Git::new(&self.git_dir).run(&["cat-file", "commit", &self.commit], None)?;
        if !ran.ok() {
            return Err(ran.said());
        }
        String::from_utf8(ran.out).map_err(|_| "it is not UTF-8".to_string())
    }

    /// The text of the file at `path` at this tip, or none when it holds
    /// no file there.
    pub fn file(&self, path: &str) -> Result<Option<String>, TipError> {
        check_path(path).map_err(|reason| TipError {
            path: path.to_string(),
            reason,
        })?;
        let object = format!("{}:{path}", self.commit);
        let mut texts = self.cat(&[(path.to_string(), object)])?;
        Ok(texts.pop().and_then(|(_, text)| text))
    }

    /// Every file at this tip whose path begins with `prefix`, the empty
    /// prefix naming them all, each with its text.
    pub fn files(&self, prefix: &str) -> Result<Files, TipError> {
        let git = Git::new(&self.git_dir);
        let listed = git
            .run(&["ls-tree", "-r", "-z", "--full-tree", &self.commit], None)
            .map_err(|said| self.unread(prefix, said))?;
        if !listed.ok() {
            return Err(self.unread(prefix, listed.said()));
        }
        let mut wanted = Vec::new();
        for entry in listed.out.split(|&byte| byte == 0) {
            if entry.is_empty() {
                continue;
            }
            // `<mode> <type> <object>\t<path>`
            let tab = entry
                .iter()
                .position(|&byte| byte == b'\t')
                .ok_or_else(|| self.unread(prefix, "git listed an entry with no path"))?;
            let (head, path) = (&entry[..tab], &entry[tab + 1..]);
            let path = String::from_utf8(path.to_vec()).map_err(|_| TipError {
                path: String::from_utf8_lossy(path).into_owned(),
                reason: "is a path that is not UTF-8".to_string(),
            })?;
            let head = String::from_utf8_lossy(head);
            let mut fields = head.split(' ');
            let (_, kind, object) = (fields.next(), fields.next(), fields.next());
            if kind == Some("blob") && path.starts_with(prefix) {
                let object = object.unwrap_or_default().to_string();
                wanted.push((path, object));
            }
        }
        let texts = self.cat(&wanted)?;
        Ok(texts
            .into_iter()
            .filter_map(|(path, text)| text.map(|text| (path, text)))
            .collect())
    }

    fn unread(&self, path: &str, reason: impl Into<String>) -> TipError {
        TipError {
            path: path.to_string(),
            reason: format!("could not be read at {}: {}", self.commit, reason.into()),
        }
    }

    /// The text of each object, by the path it was asked for: none for an
    /// object the tip does not hold, through one `cat-file --batch`.
    fn cat(&self, objects: &[(String, String)]) -> Result<Vec<(String, Option<String>)>, TipError> {
        if objects.is_empty() {
            return Ok(Vec::new());
        }
        let mut input = Vec::new();
        for (_, object) in objects {
            input.extend_from_slice(object.as_bytes());
            input.push(b'\n');
        }
        let first = &objects[0].0;
        let ran = Git::new(&self.git_dir)
            .run(&["cat-file", "--batch"], Some(&input))
            .map_err(|said| self.unread(first, said))?;
        if !ran.ok() {
            return Err(self.unread(first, ran.said()));
        }
        let mut out = ran.out.as_slice();
        let mut texts = Vec::new();
        for (path, _) in objects {
            let end = out
                .iter()
                .position(|&byte| byte == b'\n')
                .ok_or_else(|| self.unread(path, "git's answer ended early"))?;
            let header = String::from_utf8_lossy(&out[..end]).into_owned();
            out = &out[end + 1..];
            if header.ends_with(" missing") {
                texts.push((path.clone(), None));
                continue;
            }
            let mut fields = header.split(' ');
            let (_, kind, size) = (fields.next(), fields.next(), fields.next());
            let size: usize = size
                .and_then(|size| size.parse().ok())
                .ok_or_else(|| self.unread(path, format!("git answered `{header}`")))?;
            if out.len() < size + 1 {
                return Err(self.unread(path, "git's answer ended early"));
            }
            let body = &out[..size];
            out = &out[size + 1..];
            if kind != Some("blob") {
                return Err(TipError {
                    path: path.clone(),
                    reason: format!("is a folder, not a file, at {}", self.commit),
                });
            }
            let text = String::from_utf8(body.to_vec()).map_err(|_| TipError {
                path: path.clone(),
                reason: format!("is not UTF-8 at {}", self.commit),
            })?;
            texts.push((path.clone(), Some(text)));
        }
        Ok(texts)
    }
}

/// The date of a `committer` header's value, `<name> <<email>> <seconds>
/// <offset>`: the seconds since the epoch and the offset, `+hhmm` or
/// `-hhmm`, after the last `>`, as a time at that offset.
fn committer_date(committer: &str) -> Option<OffsetDateTime> {
    let (_, date) = committer.rsplit_once('>')?;
    let mut fields = date.split_whitespace();
    let (seconds, offset) = (fields.next()?, fields.next()?);
    if fields.next().is_some() {
        return None;
    }
    let seconds: i64 = seconds.parse().ok()?;
    let (sign, digits) = match offset.split_at_checked(1)? {
        ("+", digits) => (1, digits),
        ("-", digits) => (-1, digits),
        _ => return None,
    };
    if digits.len() != 4 || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let hours: i8 = digits[..2].parse().ok()?;
    let minutes: i8 = digits[2..].parse().ok()?;
    let offset = UtcOffset::from_hms(sign * hours, sign * minutes, 0).ok()?;
    OffsetDateTime::from_unix_timestamp(seconds)
        .ok()?
        .checked_to_offset(offset)
}

/// Reads `branch`: the commit it stands at, or none when it does not exist.
/// A branch on a remote is read at the tip its copy holds, the one the last
/// fetch of it brought or the last write from the copy landed, with no call
/// to the remote; a copy that no fetch has made reads as no tip, and is not
/// made. Nothing on the branch or in the copy changes
/// (sluice-host-alone-fetches-and-only-when-an-act-asks).
pub fn read(branch: &Branch) -> Result<Option<Tip>, Failure> {
    branch
        .check()
        .map_err(|(_, reason)| Failure::new(Step::Read, reason))?;
    read_tip(branch)
}

/// The history of `branch`: each commit that its tip reaches, once each,
/// in git's topological order, the tip first, each as a [`Tip`] whose
/// files read as they stood at it. A branch on a remote is read from its
/// copy with no call to the remote, and a branch with no tip, or whose
/// copy no fetch has made, gives none
/// (weir-branch-reads-its-copy-and-a-write-fetches-only-after-a-refused-push).
pub fn history(branch: &Branch) -> Result<Vec<Tip>, Failure> {
    let Some(tip) = read(branch)? else {
        return Ok(Vec::new());
    };
    let listed = Git::new(&tip.git_dir)
        .text(&["rev-list", "--topo-order", &tip.commit], None)
        .map_err(|said| Failure::new(Step::Read, said))?;
    Ok(listed
        .lines()
        .map(|commit| Tip {
            commit: commit.to_string(),
            git_dir: tip.git_dir.clone(),
        })
        .collect())
}

/// [`read`], the name and address checked.
pub(crate) fn read_tip(branch: &Branch) -> Result<Option<Tip>, Failure> {
    let failed = |said: String| Failure::new(Step::Read, said);
    let (git_dir, reference) = match &branch.place {
        Place::Local { git_dir } => (git_dir, branch.head_ref()),
        Place::Remote { cache, .. } => {
            if !cache.join("HEAD").is_file() {
                return Ok(None);
            }
            (cache, branch.cache_ref())
        }
    };
    let ran = Git::new(git_dir)
        .run(&["rev-parse", "--verify", "--quiet", &reference], None)
        .map_err(failed)?;
    let commit = match ran.code {
        Some(0) => ran.text(),
        Some(1) if ran.out.is_empty() => return Ok(None),
        _ => return Err(failed(ran.said())),
    };
    Ok(Some(Tip {
        commit,
        git_dir: git_dir.to_path_buf(),
    }))
}

/// Makes the bare cache, and its folder, when it holds no repository yet,
/// a failure failing `step`. A config the folder holds already stays.
pub(crate) fn make_cache(cache: &Path, step: Step) -> Result<(), Failure> {
    if cache.join("HEAD").is_file() {
        return Ok(());
    }
    std::fs::create_dir_all(cache).map_err(|error| {
        Failure::new(
            step,
            format!("the cache {} could not be made: {error}", cache.display()),
        )
    })?;
    let made = Git::new(cache)
        .run(&["init", "--quiet", "--bare"], None)
        .map_err(|said| Failure::new(step, said))?;
    // Another reader on this machine may have made it meanwhile.
    if made.ok() || cache.join("HEAD").is_file() {
        Ok(())
    } else {
        Err(Failure::new(
            step,
            format!(
                "the cache {} could not be made: {}",
                cache.display(),
                made.said()
            ),
        ))
    }
}

/// How a move ended: the branch moved, or refused it with git's words.
pub(crate) enum Moved {
    Moved,
    Refused(String),
}

/// Moves `branch` to `commit` only while it stands at `tip`, none meaning
/// it must not exist: on a remote by a push with the tip as the lease's
/// expected value, never with force, as one try to the branch's limit or
/// its caller's halt, whichever comes first, a stopped or halted one
/// failing the move; with no remote by `update-ref` from the tip, forty
/// zeros for none, whatever the halt says
/// (weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote,
/// a-write-is-one-commit-pushed-with-its-expected-tip,
/// no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit).
pub(crate) fn move_to(
    branch: &Branch,
    tip: Option<&Tip>,
    commit: &str,
    what: &str,
) -> Result<Moved, Failure> {
    let failed = |said: String| Failure::new(Step::Move, said);
    let head = branch.head_ref();
    match &branch.place {
        Place::Remote { cache, url } => {
            let git = Git::new(cache);
            let lease = format!(
                "--force-with-lease={head}:{}",
                tip.map(Tip::commit).unwrap_or_default()
            );
            // One try to the branch's limit or its caller's halt: a stopped
            // or halted push fails the move and is no refusal, so it is
            // never replayed (a-write-lands-only-on-the-tip-it-was-checked-on).
            let pushed = git
                .reach(
                    &[
                        "push",
                        "--porcelain",
                        "--quiet",
                        &lease,
                        "--",
                        url,
                        &format!("{commit}:{head}"),
                    ],
                    url,
                    branch.limit,
                    &branch.halt,
                    &branch.count,
                )
                .map_err(failed)?;
            if !pushed.ok() {
                return Ok(Moved::Refused(pushed.said()));
            }
            // The cache's own record of the remote's tip, not the branch:
            // it follows the push, as a fetch would set it.
            git.text(&["update-ref", &branch.cache_ref(), commit], None)
                .map_err(failed)?;
            Ok(Moved::Moved)
        }
        Place::Local { git_dir } => {
            let zeros = "0".repeat(40);
            let old = tip.map(Tip::commit).unwrap_or(&zeros);
            let moved = Git::new(git_dir)
                .run(&["update-ref", "-m", what, &head, commit, old], None)
                .map_err(failed)?;
            if moved.ok() {
                Ok(Moved::Moved)
            } else {
                Ok(Moved::Refused(moved.said()))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::silent::{self, Silent};

    #[test]
    fn a_password_in_the_address_is_refused_without_it() {
        let refused = check_url("https://bot:s3cret@example.org/inbox.git").unwrap_err();
        assert!(
            refused.contains("https://bot@example.org/inbox.git"),
            "{refused}"
        );
        assert!(!refused.contains("s3cret"), "{refused}");
        assert!(check_url("https://bot@example.org/inbox.git").is_ok());
        assert!(check_url("git@example.org:inbox.git").is_ok());
        assert!(check_url("/srv/inbox.git").is_ok());
        assert!(check_url("--upload-pack=x").is_err());
    }

    #[test]
    fn a_path_a_write_may_add() {
        assert!(check_path("inbox/moves/moves.rec").is_ok());
        for path in [
            "",
            "/inbox/a",
            "inbox//a",
            "inbox/",
            "./a",
            "a/../b",
            ".git/config",
            "a/.GIT/x",
            "a\nb",
            "a\0b",
        ] {
            assert!(check_path(path).is_err(), "{path:?} taken");
        }
    }

    #[test]
    fn a_remote_that_never_answers_a_fetch() {
        let silent = Silent::new();
        // Ended at the remote's own limit, which its words name, and not
        // by the remote: the limit ended it.
        let failure = silent
            .limited(|remote| remote.fetch(&["inbox"], &[]))
            .unwrap_err();
        assert_eq!(failure.step, Step::Fetch, "{failure}");
        for named in ["git fetch", silent::URL, "300ms"] {
            assert!(failure.said.contains(named), "{named} unnamed: {failure}");
        }
        assert!(silent.called_is_gone(), "the call's process is left");
    }

    /// A commit of the empty tree in the silent remote's cache.
    fn an_empty_commit(silent: &Silent) -> String {
        let git = Git::new(silent.cache())
            .env("GIT_AUTHOR_NAME", "a test")
            .env("GIT_AUTHOR_EMAIL", "test@example.org")
            .env("GIT_COMMITTER_NAME", "a test")
            .env("GIT_COMMITTER_EMAIL", "test@example.org");
        let tree = git.text(&["mktree"], Some(b"")).expect("the empty tree");
        git.text(&["commit-tree", &tree, "-m", "a write"], None)
            .expect("a commit of the empty tree")
    }

    #[test]
    fn a_read_makes_no_call() {
        let silent = Silent::new();
        let commit = an_empty_commit(&silent);
        Git::new(silent.cache())
            .text(&["update-ref", "refs/weir/inbox", &commit], None)
            .expect("the copy holds the branch");
        let tip = silent
            .limited(|remote| read(&remote.branch("inbox")))
            .unwrap()
            .expect("a tip");
        assert_eq!(tip.commit(), commit);
        assert!(!silent.was_called(), "the silent remote was called");
    }

    #[test]
    fn a_remote_that_never_answers_a_push() {
        let silent = Silent::new();
        let commit = an_empty_commit(&silent);
        let moved =
            silent.limited(|remote| move_to(&remote.branch("inbox"), None, &commit, "a write"));
        let failure = match moved {
            Err(failure) => failure,
            Ok(Moved::Moved) => panic!("the branch moved on a silent remote"),
            Ok(Moved::Refused(said)) => panic!("a stopped push taken as a refusal: {said}"),
        };
        assert_eq!(failure.step, Step::Move, "{failure}");
        for named in ["git push", silent::URL, "300ms"] {
            assert!(failure.said.contains(named), "{named} unnamed: {failure}");
        }
        assert!(silent.called_is_gone(), "the call's process is left");
    }

    #[test]
    fn a_halt_ends_a_fetch_its_remote_never_answers() {
        let silent = Silent::new();
        let halt = Halt::default();
        let remote = silent.remote_halted_by(halt.clone());
        // Stopped as its caller asked, and not at its limit: the halt ended it,
        // once the remote held the call.
        let fetched = silent.halted_once_called(&halt, || remote.fetch(&["inbox"], &[]));
        let failure = fetched.unwrap_err();
        assert_eq!(failure.step, Step::Fetch, "{failure}");
        for named in ["git fetch", silent::URL, "was stopped as its caller asked"] {
            assert!(failure.said.contains(named), "{named} unnamed: {failure}");
        }
        for unnamed in ["30s", "the most a try may take"] {
            assert!(
                !failure.said.contains(unnamed),
                "{unnamed} named: {failure}"
            );
        }
        assert!(silent.called_is_gone(), "the call's process is left");
    }

    #[test]
    fn a_fetch_begun_with_its_halt_set_reaches_no_remote() {
        let silent = Silent::new();
        let halt = Halt::default();
        halt.halt();
        let failure = silent
            .remote_halted_by(halt)
            .fetch(&["inbox"], &[])
            .unwrap_err();
        assert_eq!(failure.step, Step::Fetch, "{failure}");
        for named in ["git fetch", "was stopped as its caller asked"] {
            assert!(failure.said.contains(named), "{named} unnamed: {failure}");
        }
        assert!(!silent.was_called(), "the silent remote was called");
    }

    #[test]
    fn a_halt_ends_a_push_its_remote_never_answers() {
        let silent = Silent::new();
        let commit = an_empty_commit(&silent);
        let halt = Halt::default();
        let branch = silent.branch_halted_by(halt.clone());
        // Stopped as its caller asked, and not at its limit: the halt ended it,
        // once the remote held the call.
        let moved = silent.halted_once_called(&halt, || move_to(&branch, None, &commit, "a write"));
        let failure = match moved {
            Err(failure) => failure,
            Ok(Moved::Moved) => panic!("the branch moved on a silent remote"),
            Ok(Moved::Refused(said)) => panic!("a halted push taken as a refusal: {said}"),
        };
        assert_eq!(failure.step, Step::Move, "{failure}");
        for named in ["git push", silent::URL, "was stopped as its caller asked"] {
            assert!(failure.said.contains(named), "{named} unnamed: {failure}");
        }
        assert!(silent.called_is_gone(), "the call's process is left");
    }

    #[test]
    fn a_branch_name_git_can_be_handed() {
        assert!(check_name("inbox").is_ok());
        assert!(check_name("weir/inbox").is_ok());
        for name in [
            "", "-x", "a:b", "a b", "a..b", "a/", "/a", ".a", "a.lock", "a@{1", "@", "a.",
        ] {
            assert!(check_name(name).is_err(), "{name:?} taken");
        }
    }
}
