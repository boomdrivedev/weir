//! The crate's tests of its logic, as units: the fold of team events over
//! entries built in the test, and the copy opened in the scratch folders of
//! a `tempfile` folder, with no `host.toml` or with one whose source of
//! sync tokens refuses each ask, reaching no network
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use weir_resident::store::{Build, Folders};
use weir_schema::{check_schema, read_schema, Form, Schema};

mod events;
mod names;
mod opening;
mod read;
mod teams;

/// The variable that names the folder of the published schemas at the
/// commit weir pins.
const PUBLISHED: &str = "WEIR_PUBLISHED_SCHEMAS";

/// The folder of the ledger's schema, `stores/ledger` of the published
/// schemas that `published` names, or why there is none, naming the
/// variable.
fn ledger_in(published: Option<OsString>) -> Result<PathBuf, String> {
    const SETS: &str =
        "weir's shell sets it to the folder of the published schemas at the commit weir pins";
    let Some(published) = published.filter(|published| !published.is_empty()) else {
        return Err(format!("{PUBLISHED} is not set: {SETS}"));
    };
    let folder = PathBuf::from(&published).join("stores/ledger");
    if folder.is_dir() {
        Ok(folder)
    } else {
        Err(format!(
            "{PUBLISHED} names {}, which holds no stores/ledger: {SETS}",
            PathBuf::from(published).display()
        ))
    }
}

/// The folder of the ledger's schema in the pinned published copy. Outside
/// weir's shell, it panics naming `WEIR_PUBLISHED_SCHEMAS`.
pub(crate) fn ledger_folder() -> PathBuf {
    ledger_in(std::env::var_os(PUBLISHED)).unwrap_or_else(|why| panic!("{why}"))
}

/// The ledger's schema in the pinned published copy, read and checked by
/// weir's generator.
pub(crate) fn ledger_schema() -> Schema {
    let tree = read_schema(&ledger_folder()).unwrap();
    match check_schema(&tree, Form::Store) {
        Ok(schema) => schema,
        Err(refusals) => panic!("the ledger's schema is refused: {refusals:#?}"),
    }
}

/// The tests' account.
pub(crate) const ACCOUNT: &str = "acct-1";

/// The tests' build, the revision `a1` built by `b1`.
pub(crate) fn build() -> Build {
    Build::new("a1", "b1")
}

/// The member who signs each team event of the tests.
pub(crate) const SIGNER: &str = "mbr-3f2b8c1e-5d4a-4e6b-9c7d-8a1f2e3d4c5b";

/// An armored `sshsig` that each team event's check takes: the one of the
/// schema's example of `v3.TeamMade`.
pub(crate) const SIGNATURE: &str = "-----BEGIN SSH SIGNATURE-----\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgemlooD\nkS8DlzhCrFmjEMMeFq2dgiSuoqZz9wQcy/XnYAAAAEc3NoOgAAAAx0aW1iZXItZ3JhbnQA\nAAAAAAAABnNoYTUxMgAAAGcAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAABAlz\n+7igNRIJU8QMFMQLpNF9L4YALw/aHmthuuXVtnXw0XUC6kru7Tyi+FheV1wATHPtzpwZef\nGBKDWwZsCA20BgEAAAAB\n-----END SSH SIGNATURE-----\n";

/// The team `n` of the tests, `team-` and a UUID in lower case.
pub(crate) fn team(n: u32) -> String {
    format!("team-00000000-0000-4000-8000-{n:012x}")
}

/// The member `n` of the tests, whom a test names `m<n>`: `mbr-` and a
/// UUID in lower case.
pub(crate) fn member(n: u32) -> String {
    format!("mbr-00000000-0000-4000-9000-{n:012x}")
}

/// A digest of a team's previous event, of the form its check takes.
pub(crate) const PREVIOUS: &str =
    "sha256:0000000000000000000000000000000000000000000000000000000000000000";

/// The time `hh:mm` on the tests' day, in RFC 3339.
pub(crate) fn at(hhmm: &str) -> String {
    format!("2026-12-14T{hhmm}:00Z")
}

/// The arguments of a `v3.TeamMade` of the team `team` named `name` at
/// `at`.
pub(crate) fn made(team: &str, name: &str, at: &str) -> Value {
    json!({
        "team": team,
        "name": name,
        "description": "",
        "by": SIGNER,
        "signature": SIGNATURE,
        "at": at,
    })
}

/// The data folder `<root>/data` and the state folder `<root>/state` of
/// the scratch folder `root`, neither of them made.
pub(crate) fn folders(root: &Path) -> Folders {
    Folders {
        data: root.join("data"),
        state: root.join("state"),
    }
}

/// A runtime of the test's own, with the time and the network of tokio.
pub(crate) fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("a runtime")
}

/// The arguments of a `v3.TeamRenamed` of the team `team` to `name` at
/// `at`.
pub(crate) fn renamed(team: &str, name: &str, at: &str) -> Value {
    json!({
        "team": team,
        "name": name,
        "description": "",
        "previous": PREVIOUS,
        "by": SIGNER,
        "signature": SIGNATURE,
        "at": at,
    })
}

/// The arguments of a `v3.TeamMemberAdded` or a `v3.TeamMemberRemoved` of
/// `member` on the team `team` at `at`.
pub(crate) fn of_member(team: &str, member: &str, at: &str) -> Value {
    json!({
        "team": team,
        "member": member,
        "previous": PREVIOUS,
        "by": SIGNER,
        "signature": SIGNATURE,
        "at": at,
    })
}

/// The arguments of a `v3.TeamRemoved` of the team `team` at `at`.
pub(crate) fn removed(team: &str, at: &str) -> Value {
    json!({
        "team": team,
        "previous": PREVIOUS,
        "by": SIGNER,
        "signature": SIGNATURE,
        "at": at,
    })
}
