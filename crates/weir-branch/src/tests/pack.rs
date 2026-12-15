//! The pack's protocol cases, `pack/branch/<case>/case.toml`, read and
//! checked whole, as units; tests/git/pack.rs runs them against the crate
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

// Each case is read whole here, to hold its shape; its fields are read by
// the run of the cases against git, in tests/git/pack.rs.
#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::Files;
use serde::Deserialize;

/// The clauses of the statement's section on writing a shared branch,
/// which the protocol cases together must cite.
const PROTOCOL: std::ops::RangeInclusive<u32> = 44..=50;

/// The cases the pack holds at least.
const NAMED: [&str; 12] = [
    "lands-on-the-tip-read",
    "first-write-makes-the-branch",
    "two-writes-from-one-tip",
    "a-held-key-at-the-new-tip",
    "a-second-standing-move",
    "kept-moving-past-the-bound",
    "the-bound-left-out",
    "a-branch-with-no-remote",
    "recfix-refuses-a-record",
    "a-held-lock-let-go",
    "a-stale-lock-broken",
    "a-copy-behind-the-remote",
];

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

/// The clauses on writing a shared branch that no case cites: none when
/// some case cites each one.
fn uncited(cases: &BTreeMap<String, Case>) -> Vec<u32> {
    let cited: BTreeSet<u32> = cases
        .values()
        .flat_map(|case| case.satisfies.iter().copied())
        .collect();
    PROTOCOL.filter(|clause| !cited.contains(clause)).collect()
}

// Reading the cases

#[test]
fn every_protocol_clause_is_cited() {
    let cases = read_cases(&pack()).unwrap();
    assert!(!cases.is_empty(), "no case under pack/branch/");
    assert!(cases.values().all(|case| !case.satisfies.is_empty()));
    assert_eq!(uncited(&cases), Vec::<u32>::new(), "clauses no case cites");

    let mut without = cases.clone();
    without.retain(|_, case| !case.satisfies.contains(&48));
    assert_eq!(uncited(&without), vec![48]);
}

#[test]
fn a_case_that_cites_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let text = fs::read_to_string(pack().join("lands-on-the-tip-read/case.toml")).unwrap();
    let case = folder.path().join("cites-nothing");
    fs::create_dir(&case).unwrap();

    let without: String = text
        .lines()
        .filter(|line| !line.starts_with("satisfies"))
        .map(|line| format!("{line}\n"))
        .collect();
    fs::write(case.join("case.toml"), &without).unwrap();
    let refused = read_cases(folder.path()).unwrap_err();
    assert!(refused.contains("pack/branch/cites-nothing"), "{refused}");
    assert!(refused.contains("satisfies"), "{refused}");

    fs::write(case.join("case.toml"), format!("satisfies = []\n{without}")).unwrap();
    let refused = read_cases(folder.path()).unwrap_err();
    assert!(refused.contains("pack/branch/cites-nothing"), "{refused}");
    assert!(refused.contains("cites no clause"), "{refused}");
}

#[test]
fn a_case_read() {
    let text = fs::read_to_string(pack().join("lands-on-the-tip-read/case.toml")).unwrap();
    read_case("lands-on-the-tip-read", &text).unwrap();
    let refused = read_case("x", &format!("colour = \"blue\"\n{text}")).unwrap_err();
    assert!(refused.contains("pack/branch/x"), "{refused}");
    assert!(refused.contains("colour"), "{refused}");
    let refused = read_case(
        "x",
        &text.replacen("[[write]]\n", "[[write]]\nwhen = \"now\"\n", 1),
    )
    .unwrap_err();
    assert!(refused.contains("when"), "{refused}");
}

/// A write landed after the copy's fetch, as a case names it.
const AFTER_FETCH: &str = r#"
[[after_fetch]]
who = "curation@two"
what = "propose item-1"

[after_fetch.add]
path = "inbox/items/item-1/item.rec"
text = "format: weir-item/1\n"
"#;

#[test]
fn writes_after_the_fetch_with_no_remote() {
    let text = fs::read_to_string(pack().join("a-branch-with-no-remote/case.toml")).unwrap();
    assert!(!read_case("a-branch-with-no-remote", &text).unwrap().remote);
    let refused = read_case("x", &format!("{text}{AFTER_FETCH}")).unwrap_err();
    assert!(refused.contains("pack/branch/x"), "{refused}");
    assert!(refused.contains("after_fetch"), "{refused}");

    // The same writes on a branch with a remote are read.
    let text = fs::read_to_string(pack().join("lands-on-the-tip-read/case.toml")).unwrap();
    let case = read_case("lands-on-the-tip-read", &format!("{text}{AFTER_FETCH}")).unwrap();
    assert_eq!(case.after_fetch.map(|after| after.len()), Some(1));
}

#[test]
fn the_cases_named() {
    let cases = read_cases(&pack()).unwrap();
    for name in NAMED {
        assert!(cases.contains_key(name), "no case {name}");
    }
}

#[test]
fn an_add_over_a_held_path() {
    let add = Add {
        path: "inbox/captures/x/capture.rec".to_string(),
        text: "format: weir-capture/2\n".to_string(),
    };
    let rule = Rule::Add(&add);
    assert_eq!(
        rule.form(|_| Ok(Some("held".to_string()))).unwrap(),
        Files::new()
    );
    assert_eq!(rule.form(|_| Ok(None)).unwrap().len(), 1);
}

#[test]
fn an_append_meeting_its_line() {
    let append = Append {
        path: "inbox/moves/moves.rec".to_string(),
        text: "\nformat: weir-move/1\nsignal: x#1\n".to_string(),
        refused_when: Some("signal: x#1".to_string()),
    };
    let rule = Rule::Append(&append);
    let held = "format: weir-move/1\nsignal: x#1\n".to_string();
    assert_eq!(
        rule.form(|_| Ok(Some(held.clone()))).unwrap_err(),
        "signal: x#1"
    );
    let other = "format: weir-move/1\nsignal: y#1\n".to_string();
    let formed = rule.form(|_| Ok(Some(other.clone()))).unwrap();
    assert_eq!(
        formed["inbox/moves/moves.rec"],
        format!("{other}{}", append.text)
    );
}
