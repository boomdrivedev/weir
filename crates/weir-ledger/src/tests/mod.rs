//! The crate's tests of its logic, as units: the fold of team events over
//! entries built in the test, and the copy opened in the scratch folders of
//! a `tempfile` folder, with no `host.toml`, reaching no network
//! (logic-is-tested-as-units-and-few-tests-run-the-binary).

use std::ffi::OsString;
use std::path::PathBuf;

use weir_schema::{check_schema, read_schema, Form, Schema};

mod events;
mod names;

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
