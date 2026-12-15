//! The pack's protocol cases, `pack/branch/<case>/case.toml`, read and run
//! against the crate
//! (every-pack-case-is-one-folder-under-its-shape-and-cites-what-it-exercises,
//! every-profile-host-and-adapter-passes-the-pack).
//!
//! A case is data alone, so any implementation of the protocol runs it the
//! same way: a runner makes a bare repository standing for the remote, or
//! for a repository with no remote, in a temporary folder, seeds the
//! branch `inbox` with the case's start, and, where the branch has a
//! remote, fetches `inbox` into the writer's copy once and then lands each
//! write the case lands after that fetch with git's plumbing, so the
//! copy's tip is the start and the remote's may be past it
//! (sluice-host-alone-fetches-and-only-when-an-act-asks). It then places
//! the lock the case names, asks for each write in turn, lands each
//! meanwhile write itself with git's plumbing after the writer's read, and
//! compares each outcome and its tries, every commit after the start and
//! the last tip's files with what the case expects.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use serde::Deserialize;
use time::format_description::well_known::Rfc3339;
use weir_branch::{write, Ask, Branch, Files, Remote, Tip, WriteError, Written, LOCK};

use super::common::{bare, commits_since, land, message, now, parents, recfix_says, tip};

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    satisfies: Vec<u32>,
    remote: bool,
    bound: Option<u32>,
    stale_after_seconds: u64,
    start: Option<BTreeMap<String, String>>,
    after_fetch: Option<Vec<AfterFetch>>,
    lock: Option<StartLock>,
    write: Vec<CaseWrite>,
    expect: Expect,
}

/// A write another machine lands on the remote after the copy's fetch,
/// before the case's first write.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AfterFetch {
    who: String,
    what: String,
    add: Option<Add>,
    append: Option<Append>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct StartLock {
    holder: String,
    age_seconds: u64,
    let_go_after_ms: Option<u64>,
}

/// A write's form: an add or an append, exactly one.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Add {
    path: String,
    text: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Append {
    path: String,
    text: String,
    refused_when: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CaseWrite {
    who: String,
    what: String,
    add: Option<Add>,
    append: Option<Append>,
    #[serde(default)]
    meanwhile: Vec<Meanwhile>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Meanwhile {
    #[serde(rename = "try")]
    on_try: Option<u32>,
    #[serde(default)]
    every_try: bool,
    who: String,
    what: String,
    add: Option<Add>,
    append: Option<Append>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Expect {
    write: Vec<ExpectWrite>,
    #[serde(default)]
    commit: Vec<ExpectCommit>,
    tip: Option<BTreeMap<String, String>>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ExpectWrite {
    outcome: String,
    tries: u32,
    reason_holds: Option<String>,
    broke: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ExpectCommit {
    what: String,
    asked_by: String,
}

/// A form a write takes, from an add or an append.
enum Rule<'a> {
    Add(&'a Add),
    Append(&'a Append),
}

fn rule<'a>(
    add: &'a Option<Add>,
    append: &'a Option<Append>,
    named: &str,
) -> Result<Rule<'a>, String> {
    match (add, append) {
        (Some(add), None) => Ok(Rule::Add(add)),
        (None, Some(append)) => Ok(Rule::Append(append)),
        _ => Err(format!(
            "{named} holds neither or both of `add` and `append`"
        )),
    }
}

impl Rule<'_> {
    /// The write formed from the files at a tip, `file` reading one: an add
    /// writes nothing over a path the tip holds, a held key
    /// (an-inbox-holds-one-capture-per-key); an append is refused naming the
    /// line the tip's text holds, a standing move
    /// (a-signal-has-at-most-one-standing-move).
    fn form(&self, file: impl Fn(&str) -> Result<Option<String>, String>) -> Result<Files, String> {
        let mut files = Files::new();
        match self {
            Rule::Add(add) => {
                if file(&add.path)?.is_none() {
                    files.insert(add.path.clone(), add.text.clone());
                }
            }
            Rule::Append(append) => {
                let before = file(&append.path)?.unwrap_or_default();
                if let Some(line) = &append.refused_when {
                    if before.lines().any(|held| held == line) {
                        return Err(line.clone());
                    }
                }
                files.insert(append.path.clone(), format!("{before}{}", append.text));
            }
        }
        Ok(files)
    }
}

/// The folder of the pack's protocol cases.
fn pack() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../pack/branch")
}

/// Reads the case `name` from its text: every field one the format names,
/// `satisfies` never empty, and each write's form one of the two.
fn read_case(name: &str, text: &str) -> Result<Case, String> {
    let at = format!("pack/branch/{name}");
    let case: Case = toml::from_str(text).map_err(|error| format!("{at}: {error}"))?;
    if case.satisfies.is_empty() {
        return Err(format!("{at}: `satisfies` cites no clause"));
    }
    if case.write.is_empty() {
        return Err(format!("{at}: no write is asked for"));
    }
    if let Some(after_fetch) = &case.after_fetch {
        if !case.remote {
            return Err(format!(
                "{at}: `after_fetch` names writes landed after the copy's fetch, and the \
                 branch has no remote"
            ));
        }
        for (n, after) in after_fetch.iter().enumerate() {
            rule(
                &after.add,
                &after.append,
                &format!("{at}: after_fetch {}", n + 1),
            )?;
        }
    }
    if case.expect.write.len() != case.write.len() {
        return Err(format!(
            "{at}: {} writes and {} expected",
            case.write.len(),
            case.expect.write.len()
        ));
    }
    for (n, write) in case.write.iter().enumerate() {
        rule(&write.add, &write.append, &format!("{at}: write {}", n + 1))?;
        for meanwhile in &write.meanwhile {
            let named = format!("{at}: write {}'s meanwhile", n + 1);
            rule(&meanwhile.add, &meanwhile.append, &named)?;
            if meanwhile.on_try.is_some() == meanwhile.every_try {
                return Err(format!(
                    "{named} names neither or both of `try` and `every_try`"
                ));
            }
        }
    }
    for expected in &case.expect.write {
        if !["landed", "nothing", "refused", "kept-moving"].contains(&expected.outcome.as_str()) {
            return Err(format!(
                "{at}: the outcome `{}` is none of the four",
                expected.outcome
            ));
        }
    }
    Ok(case)
}

/// Reads every case under `folder`, by name.
fn read_cases(folder: &Path) -> Result<BTreeMap<String, Case>, String> {
    let mut cases = BTreeMap::new();
    for entry in fs::read_dir(folder).map_err(|error| format!("{}: {error}", folder.display()))? {
        let path = entry.map_err(|error| error.to_string())?.path();
        if !path.is_dir() {
            continue;
        }
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let text = fs::read_to_string(path.join("case.toml"))
            .map_err(|error| format!("pack/branch/{name}: no case.toml: {error}"))?;
        cases.insert(name.clone(), read_case(&name, &text)?);
    }
    Ok(cases)
}

/// A write's outcome as a case names it: the outcome, its tries, its reason
/// and the holder of a stale lock it broke.
struct Seen {
    outcome: &'static str,
    tries: Option<u32>,
    reason: String,
    broke: Option<String>,
}

fn seen(result: &Result<Written, WriteError>) -> Seen {
    let broke = |broke: Option<&weir_branch::Broken>| broke.map(|broke| broke.holder.clone());
    match result {
        Ok(Written::Landed(landed)) => Seen {
            outcome: "landed",
            tries: Some(landed.tries),
            reason: String::new(),
            broke: broke(landed.broke.as_ref()),
        },
        Ok(Written::Nothing(nothing)) => Seen {
            outcome: "nothing",
            tries: Some(nothing.tries),
            reason: String::new(),
            broke: broke(nothing.broke.as_ref()),
        },
        Err(error) => {
            let (outcome, reason) = match error {
                WriteError::Refused { reason, .. } => ("refused", reason.clone()),
                WriteError::Recfix { path, said, .. } => ("refused", format!("{path}: {said}")),
                WriteError::Path { path, reason, .. } => ("refused", format!("{path} {reason}")),
                WriteError::KeptMoving { .. } => ("kept-moving", error.to_string()),
                WriteError::Asked { .. } | WriteError::Failed { .. } => {
                    ("failed", error.to_string())
                }
            };
            Seen {
                outcome,
                tries: error.tries(),
                reason,
                broke: broke(error.broke()),
            }
        }
    }
}

/// Runs `case` against the crate in a temporary folder: `Err` names the
/// case and every way its outcome differs from what it expects.
fn run_case(name: &str, case: &Case) -> Result<(), String> {
    let folder = tempfile::tempdir().map_err(|error| error.to_string())?;
    let repo = bare(
        folder.path(),
        if case.remote {
            "remote.git"
        } else {
            "repo.git"
        },
    );
    let start = case
        .start
        .as_ref()
        .map(|files| land(&repo, "inbox", files, "start", "the pack"));
    let branch = if case.remote {
        let url = repo.to_str().unwrap();
        // The remote is the bare repository in this case's folder, reached
        // by its path: nothing is fetched from or pushed to another place.
        assert!(Path::new(url).starts_with(folder.path()));
        let remote = Remote::new(folder.path().join("cache"), url);
        remote
            .fetch(&["inbox"], &[])
            .map_err(|failure| format!("pack/branch/{name}: {failure}"))?;
        for after in case.after_fetch.iter().flatten() {
            let rule = rule(&after.add, &after.append, "").unwrap();
            land_formed(&repo, &rule, &after.what, &after.who);
        }
        remote.branch("inbox")
    } else {
        Branch::local("inbox", &repo)
    };
    let lock_path = branch.git_dir().join(LOCK);
    if let Some(lock) = &case.lock {
        fs::create_dir_all(branch.git_dir()).unwrap();
        let taken_at = (now() - Duration::from_secs(lock.age_seconds))
            .format(&Rfc3339)
            .unwrap();
        fs::write(
            &lock_path,
            format!("holder: {}\ntaken_at: {taken_at}\n", lock.holder),
        )
        .unwrap();
    }

    let mut differs = Vec::new();
    thread::scope(|scope| {
        if let Some(after) = case.lock.as_ref().and_then(|lock| lock.let_go_after_ms) {
            let lock_path = lock_path.clone();
            scope.spawn(move || {
                thread::sleep(Duration::from_millis(after));
                fs::remove_file(lock_path).unwrap();
            });
        }
        for (n, (asked, expected)) in case.write.iter().zip(&case.expect.write).enumerate() {
            let tried = Cell::new(0);
            let ask = Ask {
                what: &asked.what,
                who: &asked.who,
                bound: case.bound,
                stale_after: Duration::from_secs(case.stale_after_seconds),
                clock: &now,
            };
            let writer = rule(&asked.add, &asked.append, "").unwrap();
            let result = write(&branch, &ask, |at: Option<&Tip>| {
                tried.set(tried.get() + 1);
                for meanwhile in &asked.meanwhile {
                    if meanwhile.every_try || meanwhile.on_try == Some(tried.get()) {
                        land_meanwhile(&repo, meanwhile);
                    }
                }
                writer.form(|path| match at {
                    Some(at) => at.file(path).map_err(|error| error.to_string()),
                    None => Ok(None),
                })
            });
            let seen = seen(&result);
            let write = format!("write {}", n + 1);
            if seen.outcome != expected.outcome {
                differs.push(format!(
                    "{write}: outcome expected {}, made {} ({result:?})",
                    expected.outcome, seen.outcome
                ));
            }
            if seen.tries != Some(expected.tries) {
                differs.push(format!(
                    "{write}: tries expected {}, made {}",
                    expected.tries,
                    seen.tries
                        .map_or("none".to_string(), |tries| tries.to_string())
                ));
            }
            if let Some(holds) = &expected.reason_holds {
                if !seen.reason.contains(holds.as_str()) {
                    differs.push(format!(
                        "{write}: reason expected to hold `{holds}`, made `{}`",
                        seen.reason
                    ));
                }
            }
            if seen.broke != expected.broke {
                differs.push(format!(
                    "{write}: broke expected {:?}, made {:?}",
                    expected.broke, seen.broke
                ));
            }
        }
    });

    let last = tip(&repo, "inbox");
    let commits = match &last {
        Some(last) => commits_since(&repo, start.as_deref(), last),
        None => Vec::new(),
    };
    let made: Vec<(String, String)> = commits
        .iter()
        .map(|commit| {
            let text = message(&repo, commit);
            let (what, rest) = text.split_once("\n\n").unwrap_or((&text, ""));
            let asked_by = rest
                .trim_end()
                .strip_prefix("Asked-by: ")
                .unwrap_or(rest)
                .to_string();
            (what.to_string(), asked_by)
        })
        .collect();
    let expected: Vec<(String, String)> = case
        .expect
        .commit
        .iter()
        .map(|commit| (commit.what.clone(), commit.asked_by.clone()))
        .collect();
    if made != expected {
        differs.push(format!("commits expected {expected:?}, made {made:?}"));
    }
    let mut before = start.clone();
    for commit in &commits {
        let one = parents(&repo, commit);
        if one != before.iter().cloned().collect::<Vec<_>>() {
            differs.push(format!("commit {commit}'s parents {one:?}, not {before:?}"));
        }
        before = Some(commit.clone());
    }
    let files = last.as_ref().map(|last| super::common::files(&repo, last));
    if files != case.expect.tip {
        differs.push(format!(
            "last tip expected {:?}, made {files:?}",
            case.expect.tip
        ));
    }

    if differs.is_empty() {
        Ok(())
    } else {
        Err(format!("pack/branch/{name}: {}", differs.join("; ")))
    }
}

/// Lands another machine's meanwhile write on the branch `inbox` of `repo`.
fn land_meanwhile(repo: &Path, meanwhile: &Meanwhile) {
    let rule = rule(&meanwhile.add, &meanwhile.append, "").unwrap();
    land_formed(repo, &rule, &meanwhile.what, &meanwhile.who);
}

/// Lands another machine's write on the branch `inbox` of `repo`, formed by
/// `rule` from the files at the branch's tip now; nothing lands when the
/// rule writes nothing or refuses.
fn land_formed(repo: &Path, rule: &Rule<'_>, what: &str, who: &str) {
    let at = tip(repo, "inbox").map(|at| super::common::files(repo, &at));
    let formed = rule.form(|path| Ok(at.as_ref().and_then(|files| files.get(path).cloned())));
    if let Ok(files) = formed {
        if !files.is_empty() {
            land(repo, "inbox", &files, what, who);
        }
    }
}

// Running the cases

#[test]
fn the_copy_holds_the_start() {
    let text = fs::read_to_string(pack().join("lands-on-the-tip-read/case.toml")).unwrap();
    let case = read_case("lands-on-the-tip-read", &text).unwrap();
    assert!(case.remote);
    assert!(case.after_fetch.is_none());
    // Formed on the start, which the copy holds, and landed on its first
    // try, its one parent the start: run_case holds it to each.
    assert_eq!(case.expect.write[0].tries, 1);
    run_case("lands-on-the-tip-read", &case).unwrap();
}

#[test]
fn a_write_on_a_copy_behind_its_remote() {
    let text = fs::read_to_string(pack().join("a-copy-behind-the-remote/case.toml")).unwrap();
    let case = read_case("a-copy-behind-the-remote", &text).unwrap();
    assert!(case.remote);
    assert_eq!(case.after_fetch.as_ref().map(Vec::len), Some(1));
    assert_eq!(case.expect.write[0].tries, 2);
    run_case("a-copy-behind-the-remote", &case).unwrap();
}

#[test]
fn a_case_the_crate_fails() {
    let text = fs::read_to_string(pack().join("a-held-key-at-the-new-tip/case.toml")).unwrap();
    let mut case = read_case("a-held-key-at-the-new-tip", &text).unwrap();
    assert_eq!(case.expect.write[0].tries, 2);
    case.expect.write[0].tries = 3;
    let failed = run_case("a-held-key-at-the-new-tip", &case).unwrap_err();
    assert!(
        failed.contains("pack/branch/a-held-key-at-the-new-tip"),
        "{failed}"
    );
    assert!(failed.contains("tries expected 3, made 2"), "{failed}");
}

#[test]
fn every_case_passes() {
    let cases = read_cases(&pack()).unwrap();
    let failed: Vec<String> = cases
        .iter()
        .filter_map(|(name, case)| run_case(name, case).err())
        .collect();
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn every_record_a_case_holds_passes_recfix() {
    for (name, case) in read_cases(&pack()).unwrap() {
        let held = case.start.iter().chain(case.expect.tip.iter()).flatten();
        for (path, text) in held.filter(|(path, _)| path.ends_with(".rec")) {
            if let Some(said) = recfix_says(text) {
                panic!("pack/branch/{name}: {path}: recfix refused: {said}");
            }
        }
    }
}
