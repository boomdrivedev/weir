//! A schema set: the schemas of one version of their publisher, each a
//! folder of the set that holds version folders `v<N>`, read from a folder
//! or from the tip of a branch in a remote's copy
//! (schema-set, weir-checks-and-publishes-each-schema-set).
//!
//! The set compare holds each version of each schema of a stable set to a
//! candidate, where it only grows, through the stable check's hold of one
//! schema's versions, and gives each growth; a version that only the
//! candidate holds is not compared (a-released-schema-version-only-grows,
//! weir-checks-and-publishes-each-schema-set). The beta
//! check holds each version of a candidate stable set to the history of
//! the `beta` branch: some commit of it held that schema's version with the
//! same files
//! (a-schema-version-is-marked-stable-only-with-the-files-it-had-on-beta).
//!
//! A publish is one whole write of the shared-branch protocol, a commit
//! whose tree is exactly the set and whose message names the set's version
//! and the digest of the version's index
//! (weir-checks-and-publishes-each-schema-set). Onto `stable` it runs the set compare and the
//! beta check in the write's form, so a moved branch is compared again on
//! the tip the write lands on
//! (a-write-lands-only-on-the-tip-it-was-checked-on). Every read is of the
//! copy, with no call; a publish alone fetches, once, before its push
//! (weir-branch-reads-its-copy-and-a-write-fetches-only-after-a-refused-push).

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;
use std::time::Duration;

use time::OffsetDateTime;
use weir_branch::{Ask, Remote, Tip, WriteError, Written};

use crate::check::version_number;
use crate::stable::{hold, Change, Growth};
use crate::tree::{read_schema, Entry, ReadError, Tree};

/// A schema set as read: every file of it, and each schema it holds, by
/// its path in the set, in path order. A schema is a folder of the set,
/// outside a version's folder, that directly holds a folder `v<N>` with a
/// file beneath it; each such folder is one of its versions. The set's
/// own folder is none of its schemas.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Set {
    tree: Tree,
    schemas: Vec<String>,
}

impl Set {
    /// The set that `tree` holds, its schemas found by walking it from its
    /// root into every folder but a version's.
    pub fn new(tree: Tree) -> Set {
        let mut schemas = Vec::new();
        for (name, entry) in tree.children("") {
            if matches!(entry, Entry::Folder) {
                walk(&tree, name, &mut schemas);
            }
        }
        schemas.sort();
        Set { tree, schemas }
    }

    /// Every file and folder of the set.
    pub fn tree(&self) -> &Tree {
        &self.tree
    }

    /// The path of each schema of the set, in path order.
    pub fn schemas(&self) -> &[String] {
        &self.schemas
    }

    /// The number of each version of the schema at `schema`, from the
    /// lowest: none where the set holds no such schema.
    pub fn versions(&self, schema: &str) -> Vec<u32> {
        if !self.schemas.iter().any(|path| path == schema) {
            return Vec::new();
        }
        versions_in(&self.tree, schema)
    }

    /// Each file of version `version` of the schema at `schema`, by its
    /// path in the version's folder, in path order.
    pub fn files(&self, schema: &str, version: u32) -> BTreeMap<&str, &[u8]> {
        self.tree.files_in(&format!("{schema}/v{version}"))
    }

    /// Whether the set holds no version of any schema.
    pub fn is_empty(&self) -> bool {
        self.schemas.is_empty()
    }
}

/// The number of each folder `v<N>` directly in `folder` that holds a file
/// beneath it, from the lowest.
fn versions_in(tree: &Tree, folder: &str) -> Vec<u32> {
    let mut numbers: Vec<u32> = tree
        .children(folder)
        .into_iter()
        .filter_map(|(name, entry)| {
            let number = version_number(name)?;
            let held = matches!(entry, Entry::Folder)
                && !tree.files_in(&format!("{folder}/{name}")).is_empty();
            held.then_some(number)
        })
        .collect();
    numbers.sort_unstable();
    numbers
}

/// Finds each schema at or below `folder`: `folder` itself where it holds
/// a version, then each folder in it but its versions.
fn walk(tree: &Tree, folder: &str, schemas: &mut Vec<String>) {
    let versions = versions_in(tree, folder);
    if !versions.is_empty() {
        schemas.push(folder.to_string());
    }
    for (name, entry) in tree.children(folder) {
        let is_version = version_number(name).is_some_and(|number| versions.contains(&number));
        if matches!(entry, Entry::Folder) && !is_version {
            walk(tree, &format!("{folder}/{name}"), schemas);
        }
    }
}

/// Reads the schema set in the folder at `dir`: every folder and file
/// beneath it, and each schema they hold. It checks nothing.
pub fn read_set(dir: &Path) -> Result<Set, ReadError> {
    read_schema(dir).map(Set::new)
}

/// The answer of the set compare: each version of each schema of the
/// stable set that it compared, each way the candidate changed them other
/// than by growth, and each growth (a-released-schema-version-only-grows,
/// weir-checks-and-publishes-each-schema-set).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SetCompare {
    /// Each schema of the stable set, by its path, with each of its
    /// versions' numbers: in the order of the schemas' paths, then of the
    /// versions' numbers.
    pub versions: Vec<(String, u32)>,
    /// Each difference, in the order of the schemas' paths, then in the
    /// order the stable check gives a schema's. None means each version of
    /// the stable set is in the candidate as the stable set held it, or
    /// only grew.
    pub changes: Vec<SetChange>,
    /// Each growth of a version of the stable set, whether or not a change
    /// fails the compare: in the order of the schemas' paths, then in the
    /// order the stable check gives a schema's.
    pub grown: Vec<SetGrowth>,
}

/// One way the candidate changed a version of a schema of the stable set
/// other than by growth (a-released-schema-version-only-grows).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetChange {
    /// The schema, by its path in the set.
    pub schema: String,
    /// The change, as the stable check names it, its release the stable
    /// set's name.
    pub change: Change,
}

impl fmt::Display for SetChange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: ", self.schema)?;
        self.change.say(f, "the stable set")
    }
}

/// One growth of a version of a schema of the stable set
/// (a-released-schema-version-only-grows).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetGrowth {
    /// The schema, by its path in the set.
    pub schema: String,
    /// The growth, as the stable check gives it.
    pub growth: Growth,
}

impl fmt::Display for SetGrowth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.schema, self.growth)
    }
}

/// Holds `candidate` to `stable`, the stable set its caller names `name`:
/// each version of each schema of `stable` is held to the candidate's
/// folder at the same schema's path, an empty one where the candidate
/// holds none there, and passes where it only grew, as the stable check
/// holds one schema's; each growth is given with its schema. No version
/// that only the candidate holds is compared, and no file that lies in no
/// version (a-released-schema-version-only-grows,
/// weir-checks-and-publishes-each-schema-set,
/// weir-schema-holds-each-stable-version-to-the-stable-release-its-caller-names).
pub fn compare_sets(stable: &Set, name: &str, candidate: &Set) -> SetCompare {
    compare_sets_but(stable, name, candidate, &[])
}

/// Holds `candidate` to `stable` as [`compare_sets`] does, but for each
/// schema whose path is in `starts_over`: a store that its maker starts
/// over, whose versions of before are not compared
/// (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format).
pub fn compare_sets_but(
    stable: &Set,
    name: &str,
    candidate: &Set,
    starts_over: &[String],
) -> SetCompare {
    let mut compared = SetCompare::default();
    let held = |schema: &&String| !starts_over.contains(schema);
    for schema in stable.schemas().iter().filter(held) {
        let carried = stable.tree().subtree(schema);
        let now = candidate.tree().subtree(schema);
        let held = hold(&now, &carried, name);
        compared
            .versions
            .extend(held.versions.iter().map(|number| (schema.clone(), *number)));
        compared
            .changes
            .extend(held.changes.into_iter().map(|change| SetChange {
                schema: schema.clone(),
                change,
            }));
        compared
            .grown
            .extend(held.grown.into_iter().map(|growth| SetGrowth {
                schema: schema.clone(),
                growth,
            }));
    }
    compared
}

/// The set at a branch's tip in its copy: the tip's commit, none where the
/// copy holds no such branch, and the set its files hold, one that holds
/// no version where there is no tip.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Head {
    /// The commit the copy's branch stands at.
    pub commit: Option<String>,
    /// The set at that commit.
    pub set: Set,
}

impl Head {
    /// What a caller that calls the branch `branch` calls this set: the
    /// branch and its commit, or that the remote holds no such branch.
    pub fn named(&self, branch: &str) -> String {
        match &self.commit {
            Some(commit) => format!("{branch} at {commit}"),
            None => format!("{branch}, which the remote does not hold"),
        }
    }
}

/// Why a branch's set, its history or its head's names could not be read
/// from its copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BranchError {
    /// The copy could not be read.
    Read(weir_branch::Failure),
    /// A file at a tip could not be read as text, named with the tip.
    File(weir_branch::TipError),
    /// The first line of the message of the commit at the branch's tip is
    /// no publish's.
    NotPublished {
        /// The commit.
        commit: String,
        /// Its message's first line.
        line: String,
    },
}

impl fmt::Display for BranchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BranchError::Read(failure) => failure.fmt(f),
            BranchError::File(error) => error.fmt(f),
            BranchError::NotPublished { commit, line } => write!(
                f,
                "the commit {commit} is no publish of a schema set: its message begins `{line}`"
            ),
        }
    }
}

impl std::error::Error for BranchError {}

/// The set that the files at `tip` hold. A file that is not UTF-8 fails,
/// naming the file and the tip, since a branch's files are text.
fn set_of(tip: &Tip) -> Result<Set, BranchError> {
    let files = tip.files("").map_err(BranchError::File)?;
    Ok(Set::new(
        files
            .into_iter()
            .fold(Tree::new(), |tree, (path, text)| tree.file(&path, text)),
    ))
}

/// Reads the set at `branch`'s tip in its copy, with no call to the remote
/// (weir-branch-reads-its-copy-and-a-write-fetches-only-after-a-refused-push).
/// A branch the copy does not hold gives no commit and a set that holds no
/// version.
pub fn set_at(branch: &weir_branch::Branch) -> Result<Head, BranchError> {
    match weir_branch::read(branch).map_err(BranchError::Read)? {
        Some(tip) => Ok(Head {
            commit: Some(tip.commit().to_string()),
            set: set_of(&tip)?,
        }),
        None => Ok(Head::default()),
    }
}

/// A version of a candidate stable set that no commit of the `beta`
/// branch held with the same files
/// (a-schema-version-is-marked-stable-only-with-the-files-it-had-on-beta).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotHeld {
    /// The schema, by its path in the set.
    pub schema: String,
    /// The number of the version.
    pub version: u32,
}

impl fmt::Display for NotHeld {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: version {}: no set of the beta branch held it with these files",
            self.schema, self.version
        )
    }
}

/// Holds each version of each schema of `candidate`, a set to be marked
/// stable, to the history of `beta` in its copy, read with no call to the
/// remote: a version passes where some commit of that history holds the
/// same schema's version, file for file and byte for byte, and each other
/// gives one [`NotHeld`], in the order of the schemas' paths, then of the
/// versions' numbers. A branch the copy does not hold holds none
/// (a-schema-version-is-marked-stable-only-with-the-files-it-had-on-beta,
/// weir-branch-reads-its-copy-and-a-write-fetches-only-after-a-refused-push).
pub fn beta_check(
    candidate: &Set,
    beta: &weir_branch::Branch,
) -> Result<Vec<NotHeld>, BranchError> {
    let mut wanted: Vec<NotHeld> = candidate
        .schemas()
        .iter()
        .flat_map(|schema| {
            candidate
                .versions(schema)
                .into_iter()
                .map(|version| NotHeld {
                    schema: schema.clone(),
                    version,
                })
        })
        .collect();
    if wanted.is_empty() {
        return Ok(wanted);
    }
    for tip in weir_branch::history(beta).map_err(BranchError::Read)? {
        let held = set_of(&tip)?;
        wanted.retain(|version| {
            let folder = format!("{}/v{}", version.schema, version.version);
            held.tree().files_in(&folder) != candidate.files(&version.schema, version.version)
        });
        if wanted.is_empty() {
            break;
        }
    }
    Ok(wanted)
}

/// The branch of a schema set's repository that a publish writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetBranch {
    /// `beta`, whose versions may change from one set to the next.
    Beta,
    /// `stable`, whose versions only grow once a set holds them
    /// (a-released-schema-version-only-grows).
    Stable,
}

impl SetBranch {
    /// The branch's name.
    pub fn name(self) -> &'static str {
        match self {
            SetBranch::Beta => "beta",
            SetBranch::Stable => "stable",
        }
    }
}

/// A publish asked for: the version of the set and the digest of the
/// version's index, each one word as its caller gives it, who asked, the
/// age past which the writers' lock is stale, and the clock the commit and
/// the lock are dated by (weir-checks-and-publishes-each-schema-set,
/// every-writes-commit-names-what-it-did-and-who-asked,
/// no-crate-keeps-state-or-outlives-its-call).
pub struct PublishAsk<'a> {
    /// The set's version, as its caller names it.
    pub version: &'a str,
    /// The digest of the version's index, as its caller names it.
    pub index: &'a str,
    /// Who asked.
    pub who: &'a str,
    /// The age past which the writers' lock is stale.
    pub stale_after: Duration,
    /// The clock.
    pub clock: &'a dyn Fn() -> OffsetDateTime,
}

/// A publish that ended well.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Published {
    /// The set landed as this commit.
    Landed(String),
    /// The branch's head, at `at`, already holds the set as the same
    /// version from the same index digest, and nothing was written.
    Held {
        /// The commit the branch stands at.
        at: Option<String>,
    },
}

/// A publish that did not land, the branch unmoved by it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PublishError {
    /// The set or the ask, refused before anything was read or called:
    /// the field and why.
    Asked {
        /// `set`, `version`, `index`, `who` or `what`.
        field: &'static str,
        /// Why.
        reason: String,
    },
    /// The fetch of the branches into the copy failed.
    Fetch(weir_branch::Failure),
    /// The copy could not be read: a tip's set or message, or the history
    /// of `beta`.
    Read(BranchError),
    /// A publish onto `stable` refused at the tip `at`: each difference
    /// from the set there, and each version that no set of `beta` held.
    Refused {
        /// The commit `stable` stood at, none where it had no tip.
        at: Option<String>,
        /// Each difference from the set at `at`.
        changes: Vec<SetChange>,
        /// Each version that no set of `beta` held with the same files.
        not_held: Vec<NotHeld>,
    },
    /// The write did not land.
    Write(Box<WriteError>),
}

impl PublishError {
    /// Its words, one line each: each difference and each version not
    /// held of a refusal, or the one line of any other.
    pub fn lines(&self) -> Vec<String> {
        match self {
            PublishError::Refused {
                changes, not_held, ..
            } => changes
                .iter()
                .map(ToString::to_string)
                .chain(not_held.iter().map(ToString::to_string))
                .collect(),
            other => vec![other.to_string().replace('\n', " ")],
        }
    }
}

impl fmt::Display for PublishError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PublishError::Asked { field, reason } => write!(
                f,
                "the publish was refused before anything ran: `{field}`: {reason}"
            ),
            PublishError::Fetch(failure) => failure.fmt(f),
            PublishError::Read(error) => error.fmt(f),
            PublishError::Refused {
                at,
                changes,
                not_held,
            } => {
                let at = match at {
                    Some(commit) => format!("the tip {commit}"),
                    None => "no tip".to_string(),
                };
                write!(
                    f,
                    "the publish was refused at {at}: {} changes of a stable version, \
                     and {} versions that no set of the beta branch held",
                    changes.len(),
                    not_held.len()
                )
            }
            PublishError::Write(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for PublishError {}

/// The first line of a publish's message: what its write did, naming the
/// version and the digest of the version's index
/// (weir-checks-and-publishes-each-schema-set).
fn what(version: &str, index: &str) -> String {
    format!("publish the schema set of {version} from the index {index}")
}

/// The version and the index digest that a publish's message names on its
/// first line, or none where the first line is no publish's: a line that
/// names an archive is none.
fn named(message: &str) -> Option<(&str, &str)> {
    let line = message.lines().next()?;
    let (version, index) = line
        .strip_prefix("publish the schema set of ")?
        .split_once(" from the index ")?;
    let word = |part: &str| !part.is_empty() && !part.contains(char::is_whitespace);
    (word(version) && word(index)).then_some((version, index))
}

/// A version or an index digest: one word, not empty, beginning with no
/// `-`.
fn one_word(field: &'static str, value: &str) -> Result<(), PublishError> {
    let asked = |reason: String| Err(PublishError::Asked { field, reason });
    if value.is_empty() {
        return asked("is empty".to_string());
    }
    if value.contains(|c: char| c.is_whitespace() || c.is_control()) {
        return asked(format!("{value:?} holds a space or a line break"));
    }
    if value.starts_with('-') {
        return asked(format!("{value:?} begins with `-`"));
    }
    Ok(())
}

/// The set's files as text, once the set and the ask pass: refused where
/// the set holds no version, a file of it is not UTF-8, the version or the
/// index digest is no one word, or who asked is not as a write takes it.
fn checked(
    set: &Set,
    ask: &PublishAsk<'_>,
    write: &Ask<'_>,
) -> Result<weir_branch::Files, PublishError> {
    let refused = |reason: String| PublishError::Asked {
        field: "set",
        reason,
    };
    if set.is_empty() {
        return Err(refused("holds no version".to_string()));
    }
    let mut files = weir_branch::Files::new();
    for (path, bytes) in set.tree().all_files() {
        let text = String::from_utf8(bytes.to_vec())
            .map_err(|_| refused(format!("the file `{path}` is not UTF-8")))?;
        files.insert(path.to_string(), text);
    }
    one_word("version", ask.version)?;
    one_word("index", ask.index)?;
    write.check().map_err(|error| match error {
        WriteError::Asked { field, reason } => PublishError::Asked { field, reason },
        other => PublishError::Write(Box::new(other)),
    })?;
    Ok(files)
}

/// Publishes `set` onto `branch` of the remote that `remote` reaches
/// through its copy, as one whole write of the shared-branch protocol:
/// one commit whose tree holds exactly the set's files, whose message's
/// first line names the version and the digest of the version's index as
/// given, landing only on the tip it was formed on
/// (weir-checks-and-publishes-each-schema-set,
/// a-write-lands-only-on-the-tip-it-was-checked-on).
///
/// It refuses the set and the ask before any call. Then it fetches the
/// branch, and `beta` too for [`SetBranch::Stable`], into the copy in one
/// call. Formed on each tip, it writes nothing where the tip's message
/// names the same version and index digest and its files are the set's. Onto
/// `stable` it runs, at each try, the set compare against the set at the
/// tip, which passes each version of it that only grew, and the beta check
/// against `beta`'s history, read once since `beta` only grows, and is
/// refused with each line where either fails
/// (a-released-schema-version-only-grows,
/// a-schema-version-is-marked-stable-only-with-the-files-it-had-on-beta,
/// weir-branch-reads-its-copy-and-a-write-fetches-only-after-a-refused-push).
pub fn publish(
    remote: &Remote,
    branch: SetBranch,
    set: &Set,
    ask: &PublishAsk<'_>,
) -> Result<Published, PublishError> {
    let what = what(ask.version, ask.index);
    let write = Ask {
        what: &what,
        who: ask.who,
        bound: None,
        stale_after: ask.stale_after,
        clock: ask.clock,
    };
    let files = checked(set, ask, &write)?;
    let names: &[&str] = match branch {
        SetBranch::Beta => &["beta"],
        SetBranch::Stable => &["stable", "beta"],
    };
    remote.fetch(names, &[]).map_err(PublishError::Fetch)?;
    let not_held = match branch {
        SetBranch::Beta => Vec::new(),
        SetBranch::Stable => beta_check(set, &remote.branch("beta")).map_err(PublishError::Read)?,
    };

    // Why the form refused the write, which the protocol carries as words.
    let caught = RefCell::new(None);
    let form = |tip: Option<&Tip>| {
        let refuse = |error: PublishError| {
            let said = error.to_string();
            *caught.borrow_mut() = Some(error);
            Err(said)
        };
        if let Some(tip) = tip {
            let message = match tip.message() {
                Ok(message) => message,
                Err(failure) => return refuse(PublishError::Read(BranchError::Read(failure))),
            };
            if named(&message) == Some((ask.version, ask.index)) {
                match tip.files("") {
                    Ok(held) if held == files => return Ok(weir_branch::Files::new()),
                    Ok(_) => {}
                    Err(error) => return refuse(PublishError::Read(BranchError::File(error))),
                }
            }
        }
        if branch == SetBranch::Stable {
            let (head, name) = match tip {
                Some(tip) => match set_of(tip) {
                    Ok(head) => (head, format!("stable at {}", tip.commit())),
                    Err(error) => return refuse(PublishError::Read(error)),
                },
                None => (Set::default(), "stable".to_string()),
            };
            let changes = compare_sets(&head, &name, set).changes;
            if !changes.is_empty() || !not_held.is_empty() {
                return refuse(PublishError::Refused {
                    at: tip.map(|tip| tip.commit().to_string()),
                    changes,
                    not_held: not_held.clone(),
                });
            }
        }
        Ok(files.clone())
    };
    match weir_branch::write_whole(&remote.branch(branch.name()), &write, form) {
        Ok(Written::Landed(landed)) => Ok(Published::Landed(landed.commit)),
        Ok(Written::Nothing(nothing)) => Ok(Published::Held { at: nothing.at }),
        Err(error) => match (error, caught.into_inner()) {
            (WriteError::Refused { .. }, Some(caught)) => Err(caught),
            (error, _) => Err(PublishError::Write(Box::new(error))),
        },
    }
}

/// What the commit at a branch's head names, and when it was made: the
/// version of the set it published, the digest of the version's index,
/// and the commit's time, which is when the branch got the set
/// (weir-checks-and-publishes-each-schema-set).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Publication {
    /// The commit.
    pub commit: String,
    /// The version, as the publish was given it.
    pub version: String,
    /// The digest of the version's index, as the publish was given it.
    pub index: String,
    /// The commit's time, its committer's date at its offset, to the second.
    pub at: OffsetDateTime,
}

/// Reads the version and the index digest that the commit at `branch`'s
/// tip in its copy names on its message's first line, the commit, and the
/// commit's time, each from the copy with no call to the remote
/// (weir-checks-and-publishes-each-schema-set,
/// weir-branch-reads-its-copy-and-a-write-fetches-only-after-a-refused-push).
/// A branch the copy does not hold names none; a tip whose first line is
/// no publish's, one that names an archive among them, fails, naming the
/// commit.
pub fn published(branch: &weir_branch::Branch) -> Result<Option<Publication>, BranchError> {
    let Some(tip) = weir_branch::read(branch).map_err(BranchError::Read)? else {
        return Ok(None);
    };
    let message = tip.message().map_err(BranchError::Read)?;
    let commit = tip.commit().to_string();
    match named(&message) {
        Some((version, index)) => Ok(Some(Publication {
            version: version.to_string(),
            index: index.to_string(),
            at: tip.time().map_err(BranchError::Read)?,
            commit,
        })),
        None => Err(BranchError::NotPublished {
            commit,
            line: message.lines().next().unwrap_or_default().to_string(),
        }),
    }
}
