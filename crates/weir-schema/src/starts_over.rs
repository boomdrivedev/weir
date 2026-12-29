//! A store that starts over in the published set: its versions of before
//! go, and its new ones come in as if for the first time, each marked beta.
//! Every other file of the set stays byte for byte, since the new set is
//! the published one with that store's folder replaced and nothing else
//! taken from the folder its maker brings
//! (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format).
//! Every other case is the set compare's, where a stable version only
//! grows (a-released-schema-version-only-grows).
//!
//! It is worked out whole before anything is written, so a caller that
//! only asks and a caller that writes say the same. The write lands on the
//! commit it was worked out on, or not at all
//! (a-write-lands-only-on-the-tip-it-was-checked-on).

use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

use time::{Date, OffsetDateTime, UtcOffset};
use weir_branch::{Ask, Files, Remote, Tip, WriteError, Written};

use crate::marks::MARKS;
use crate::set::{set_at, BranchError, Published, Set};

/// The file at the published set's root that keeps a line for each store
/// that started over.
pub const STARTED_OVER: &str = "started-over.md";

/// What stands above the lines of [`STARTED_OVER`].
const HEADING: &str = "# Stores that started over\n\n\
    Each line names a store whose versions of before left this set, and when. \
    A reader whose pin is older finds them at the commit that the line names.\n\n";

/// The branch of the published set that a store starts over on: the one
/// whose `marks.json` files mark each version.
const MAIN: &str = "main";

/// The path in a set of the store named `store`, `stores/<store>`; `Err`
/// says why it is no store's name.
pub fn store_path(store: &str) -> Result<String, String> {
    let word = !store.is_empty()
        && !store.starts_with(['.', '-'])
        && store
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || ".-_".contains(c));
    if word {
        Ok(format!("stores/{store}"))
    } else {
        Err(format!(
            "`{store}` is no store's name: `timber` names `stores/timber`"
        ))
    }
}

/// What happens where a store starts over, worked out and not written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartOver {
    /// The store, by its path in the set.
    pub store: String,
    /// The published set, as its caller names it.
    pub set: String,
    /// Each file that goes, by its path in the set, in path order.
    pub goes: Vec<String>,
    /// Each file whose bytes change, the store's marks among them.
    pub changes: Vec<String>,
    /// Each file that comes.
    pub comes: Vec<String>,
    /// The number of each version the store then holds, each marked beta.
    pub versions: Vec<u32>,
    /// How many files of the set stay byte for byte: every one outside the
    /// store's folder but [`STARTED_OVER`].
    pub stays: usize,
    /// The line that [`STARTED_OVER`] gains.
    pub line: String,
    /// Every file of the set afterwards.
    files: Files,
}

impl StartOver {
    /// Whether the published set already holds the store as the maker
    /// brings it, marked beta, so that nothing is to be written.
    pub fn is_held(&self) -> bool {
        self.goes.is_empty() && self.changes.is_empty() && self.comes.is_empty()
    }

    /// Every file of the set afterwards, by its path, with its text.
    pub fn files(&self) -> &Files {
        &self.files
    }

    /// What happens, one line each: how many files go, change and come,
    /// then each of them, the versions marked beta, the line that the set
    /// keeps, and how many other files stay.
    pub fn lines(&self) -> Vec<String> {
        let StartOver { store, set, .. } = self;
        if self.is_held() {
            return vec![format!(
                "{set} already holds {store} as the folder does, marked beta, so nothing changes"
            )];
        }
        let mut lines = vec![format!(
            "{store} starts over in {set}: files that go: {}, that change: {}, that come: {}",
            self.goes.len(),
            self.changes.len(),
            self.comes.len()
        )];
        for (word, paths) in [
            ("goes", &self.goes),
            ("changes", &self.changes),
            ("comes", &self.comes),
        ] {
            lines.extend(paths.iter().map(|path| format!("{word}: {path}")));
        }
        lines.push(format!("marked beta: version {}", numbers(&self.versions)));
        lines.push(format!("{STARTED_OVER} gains: {}", self.line));
        lines.push(format!(
            "every other file stays byte for byte: {}",
            self.stays
        ));
        lines
    }
}

/// Why a store does not start over, nothing written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartOverRefusal {
    /// The name given is no store's.
    Name(String),
    /// The published set holds no version of the store.
    NotPublished {
        /// The store, by its path in the set.
        store: String,
        /// The published set, as its caller names it.
        set: String,
    },
    /// The folder its maker brings holds no version of the store.
    NotBrought {
        /// The store, by its path in the set.
        store: String,
    },
    /// The folder holds a file outside the store other than as the
    /// published set does.
    Other {
        /// The file, by its path in the set.
        path: String,
        /// What would happen to it: `change`, `come` or `go`.
        would: &'static str,
        /// The store that starts over.
        store: String,
    },
    /// A file is not UTF-8, and a branch's files are text.
    NotText {
        /// The file, by its path in the set.
        path: String,
    },
}

impl fmt::Display for StartOverRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StartOverRefusal::Name(why) => f.write_str(why),
            StartOverRefusal::NotPublished { store, set } => {
                write!(
                    f,
                    "{set} holds no version of {store}, so it cannot start over"
                )
            }
            StartOverRefusal::NotBrought { store } => write!(
                f,
                "the folder holds no version of {store}, so it cannot start over"
            ),
            StartOverRefusal::Other { path, would, store } => {
                write!(f, "{path}: would {would}, and only {store} starts over")
            }
            StartOverRefusal::NotText { path } => write!(f, "{path}: is not UTF-8"),
        }
    }
}

/// Version numbers as words: `1, 2, 3`.
fn numbers(versions: &[u32]) -> String {
    let words: Vec<String> = versions.iter().map(ToString::to_string).collect();
    words.join(", ")
}

/// The marks of `versions`, each beta, as the cloud publishes a
/// `marks.json`.
fn marks_of(versions: &[u32]) -> String {
    let entries: Vec<String> = versions
        .iter()
        .map(|version| format!("  {{\n    \"version\": {version},\n    \"mark\": \"beta\"\n  }}"))
        .collect();
    format!("[\n{}\n]\n", entries.join(",\n"))
}

/// Each file outside `store` that `brought` holds other than as
/// `published` does. A file that `brought` does not hold stays, unless it
/// lies in a schema that `brought` holds, where it would go; that schema's
/// marks are the published set's own, so a folder without them is as it
/// should be.
fn others(published: &Set, store: &str, brought: &Set) -> Vec<StartOverRefusal> {
    let outside = |path: &str| {
        path.strip_prefix(store)
            .is_none_or(|below| !below.is_empty() && !below.starts_with('/'))
    };
    let (held, given) = (published.tree().all_files(), brought.tree().all_files());
    let mut found: BTreeMap<String, &'static str> = BTreeMap::new();
    for (path, bytes) in given.iter().filter(|(path, _)| outside(path)) {
        match held.get(path) {
            Some(was) if was == bytes => {}
            Some(_) => {
                found.insert((*path).to_string(), "change");
            }
            None => {
                found.insert((*path).to_string(), "come");
            }
        }
    }
    for schema in brought.schemas().iter().filter(|schema| outside(schema)) {
        for below in published.tree().files_in(schema).into_keys() {
            let path = format!("{schema}/{below}");
            if below != MARKS && outside(&path) && !given.contains_key(path.as_str()) {
                found.insert(path, "go");
            }
        }
    }
    found
        .into_iter()
        .map(|(path, would)| StartOverRefusal::Other {
            path,
            would,
            store: store.to_string(),
        })
        .collect()
}

/// Works out what happens where the store named `store` starts over in
/// `published`, the published set that its caller calls `set` and that
/// stands at the commit `at` where it is a branch's: the store's folder is
/// replaced by the one in `brought`, each of its versions marked beta, and
/// [`STARTED_OVER`] gains a line that names the store, the day `on` and
/// the versions of before. It writes nothing.
///
/// `brought` may hold the store alone or any more of the set. Each file
/// outside the store that it holds is held to the published one, and one
/// that differs, comes or goes is refused
/// (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format,
/// a-released-schema-version-only-grows).
pub fn start_over(
    published: &Set,
    set: &str,
    at: Option<&str>,
    store: &str,
    brought: &Set,
    on: Date,
) -> Result<StartOver, Vec<StartOverRefusal>> {
    let store = store_path(store).map_err(|why| vec![StartOverRefusal::Name(why)])?;
    let (before, versions) = (published.versions(&store), brought.versions(&store));
    let mut refusals = Vec::new();
    if before.is_empty() {
        refusals.push(StartOverRefusal::NotPublished {
            store: store.clone(),
            set: set.to_string(),
        });
    }
    if versions.is_empty() {
        refusals.push(StartOverRefusal::NotBrought {
            store: store.clone(),
        });
    }
    if !refusals.is_empty() {
        return Err(refusals);
    }
    refusals = others(published, &store, brought);

    let was = published.tree().files_in(&store);
    let marks = marks_of(&versions);
    let mut is = brought.tree().files_in(&store);
    is.insert(MARKS, marks.as_bytes());
    let path = |below: &&str| format!("{store}/{below}");
    let goes: Vec<String> = was
        .keys()
        .filter(|below| !is.contains_key(*below))
        .map(path)
        .collect();
    let comes: Vec<String> = is
        .keys()
        .filter(|below| !was.contains_key(*below))
        .map(path)
        .collect();
    let changes: Vec<String> = is
        .iter()
        .filter(|(below, bytes)| was.get(*below).is_some_and(|was| was != *bytes))
        .map(|(below, _)| path(below))
        .collect();

    let mut files = Files::new();
    let mut take = |path: String, bytes: &[u8]| match std::str::from_utf8(bytes) {
        Ok(text) => {
            files.insert(path, text.to_string());
        }
        Err(_) => refusals.push(StartOverRefusal::NotText { path }),
    };
    let folder = format!("{store}/");
    let mut stays = 0;
    for (path, bytes) in published.tree().all_files() {
        if !path.starts_with(&folder) {
            stays += usize::from(path != STARTED_OVER);
            take(path.to_string(), bytes);
        }
    }
    for (below, bytes) in &is {
        take(format!("{folder}{below}"), bytes);
    }
    if !refusals.is_empty() {
        return Err(refusals);
    }

    let last = at
        .map(|commit| format!(", last held at commit {commit}"))
        .unwrap_or_default();
    let line = format!(
        "- {on}: {store} started over. Gone: its versions of before, {}{last}. \
         New, marked beta: version {}.",
        numbers(&before),
        numbers(&versions)
    );
    let mut worked_out = StartOver {
        store,
        set: set.to_string(),
        goes,
        changes,
        comes,
        versions,
        stays,
        line,
        files,
    };
    if !worked_out.is_held() {
        let kept = worked_out
            .files
            .entry(STARTED_OVER.to_string())
            .or_insert_with(|| HEADING.to_string());
        if !kept.is_empty() && !kept.ends_with('\n') {
            kept.push('\n');
        }
        kept.push_str(&worked_out.line);
        kept.push('\n');
    }
    Ok(worked_out)
}

/// A start-over asked for: the store by its name, what its caller calls
/// the repository's `main`, who asked, the age past which the writers'
/// lock is stale, and the clock that the commit, the lock and the kept
/// line are dated by
/// (every-writes-commit-names-what-it-did-and-who-asked).
pub struct StartOverAsk<'a> {
    /// The store's name, `timber` for `stores/timber`.
    pub store: &'a str,
    /// What the caller calls the repository's `main`.
    pub set: &'a str,
    /// Who asked.
    pub who: &'a str,
    /// The age past which the writers' lock is stale.
    pub stale_after: Duration,
    /// The clock.
    pub clock: &'a dyn Fn() -> OffsetDateTime,
}

/// A start-over that did not land, the branch unmoved by it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StartOverError {
    /// Each reason why the store does not start over.
    Refused(Vec<StartOverRefusal>),
    /// The fetch of `main` into the copy failed.
    Fetch(weir_branch::Failure),
    /// The copy could not be read.
    Read(BranchError),
    /// What happens could not be said, so nothing was written.
    NotSaid(String),
    /// The write did not land, a `main` that moved since it was read among
    /// the reasons.
    Write(Box<WriteError>),
}

impl fmt::Display for StartOverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StartOverError::Refused(refusals) => {
                let lines: Vec<String> = refusals.iter().map(ToString::to_string).collect();
                f.write_str(&lines.join("\n"))
            }
            StartOverError::Fetch(failure) => failure.fmt(f),
            StartOverError::Read(error) => error.fmt(f),
            StartOverError::NotSaid(why) => f.write_str(why),
            StartOverError::Write(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for StartOverError {}

/// Starts a store over on `main` of the remote that `remote` reaches
/// through its copy. It fetches `main` once, works out [`start_over`] on
/// its head and hands it to `say`; only once `say` has said it does it
/// write, as one whole write of the shared-branch protocol. Where `main`
/// moved in between, what was said no longer holds, so the write is
/// refused and nothing lands
/// (a-write-lands-only-on-the-tip-it-was-checked-on). Where the set
/// already holds the store as `brought` does, it says so and writes
/// nothing.
pub fn publish_start_over(
    remote: &Remote,
    brought: &Set,
    ask: &StartOverAsk<'_>,
    say: &mut dyn FnMut(&StartOver) -> Result<(), String>,
) -> Result<Published, StartOverError> {
    let path = store_path(ask.store).map_err(|why| refused_alone(StartOverRefusal::Name(why)))?;
    let what = format!("start {path} over in the published set, marked beta");
    let write = Ask {
        what: &what,
        who: ask.who,
        bound: None,
        stale_after: ask.stale_after,
        clock: ask.clock,
    };
    let not_written = |error| StartOverError::Write(Box::new(error));
    write.check().map_err(not_written)?;
    remote.fetch(&[MAIN], &[]).map_err(StartOverError::Fetch)?;
    let branch = remote.branch(MAIN);
    let head = set_at(&branch).map_err(StartOverError::Read)?;
    let worked_out = start_over(
        &head.set,
        &head.named(ask.set),
        head.commit.as_deref(),
        ask.store,
        brought,
        (ask.clock)().to_offset(UtcOffset::UTC).date(),
    )
    .map_err(StartOverError::Refused)?;
    say(&worked_out).map_err(StartOverError::NotSaid)?;
    if worked_out.is_held() {
        return Ok(Published::Held { at: head.commit });
    }
    let form = |tip: Option<&Tip>| {
        if tip.map(Tip::commit) == head.commit.as_deref() {
            Ok(worked_out.files.clone())
        } else {
            Err(format!(
                "{MAIN} moved after what goes, changes and comes was said, so run it again"
            ))
        }
    };
    match weir_branch::write_whole(&branch, &write, form).map_err(not_written)? {
        Written::Landed(landed) => Ok(Published::Landed(landed.commit)),
        Written::Nothing(nothing) => Ok(Published::Held { at: nothing.at }),
    }
}

/// One reason alone.
fn refused_alone(refusal: StartOverRefusal) -> StartOverError {
    StartOverError::Refused(vec![refusal])
}
