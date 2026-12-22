//! The marks of a published schema, the file `marks.json` beside its
//! version folders: each version marked beta or stable, read in the form
//! the cloud publishes and never widened
//! (weir-schema-reads-a-published-schemas-marks-and-writes-nothing-from-them).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};

use crate::check::{json, Refusal};

/// The file of a published schema's marks, at the root of its folder.
pub(crate) const MARKS: &str = "marks.json";

/// The mark of one version of a published schema, its entry's `mark` in
/// `marks.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Mark {
    /// `beta`: a version that may still change.
    Beta,
    /// `stable`: a version that only grows from then on
    /// (a-released-schema-version-only-grows).
    Stable,
}

impl Mark {
    fn read(word: &str) -> Option<Self> {
        match word {
            "beta" => Some(Mark::Beta),
            "stable" => Some(Mark::Stable),
            _ => None,
        }
    }
}

/// Why an entry that is not an object of exactly `version` and `mark` is
/// refused.
const NOT_AN_ENTRY: &str =
    "is no object of exactly the fields `version` and `mark`: an entry marks one version";

/// Reads `marks.json` from its bytes against `folders`, the numbers of the
/// schema's version folders, and gives each version that an entry marks
/// its mark. Each break of the form is pushed to `refusals`, naming the
/// file and its place.
pub(crate) fn marks(
    bytes: &[u8],
    folders: &[u32],
    refusals: &mut Vec<Refusal>,
) -> BTreeMap<u32, Mark> {
    let mut marked = BTreeMap::new();
    let Some(value) = json(MARKS, bytes, refusals) else {
        return marked;
    };
    let Value::Array(entries) = value else {
        refusals.push(Refusal::new(
            MARKS,
            "",
            "is no array: the marks are a JSON array of one entry for each version, in ascending order of version",
        ));
        return marked;
    };
    let mut entered = BTreeSet::new();
    let mut each_entry_names_a_version = true;
    for (index, entry) in entries.iter().enumerate() {
        let at = format!("/{index}");
        let Value::Object(fields) = entry else {
            refusals.push(Refusal::new(MARKS, &at, NOT_AN_ENTRY));
            each_entry_names_a_version = false;
            continue;
        };
        if fields.len() != 2 || !fields.contains_key("version") || !fields.contains_key("mark") {
            refusals.push(Refusal::new(MARKS, &at, NOT_AN_ENTRY));
        }
        let mark = mark(fields, &at, refusals);
        let Some(version) = version(fields, &at, refusals) else {
            each_entry_names_a_version = false;
            continue;
        };
        if entered.last().is_some_and(|highest| version <= *highest) {
            refusals.push(Refusal::new(
                MARKS,
                &format!("{at}/version"),
                format!(
                    "marks version {version} at or below an entry before it: each version comes once, in ascending order"
                ),
            ));
        }
        let folder = u32::try_from(version)
            .ok()
            .filter(|number| folders.contains(number));
        match (folder, mark) {
            (None, _) => refusals.push(Refusal::new(
                MARKS,
                &format!("{at}/version"),
                format!(
                    "marks version {version}, and the schema's folder holds no folder v{version}"
                ),
            )),
            (Some(number), Some(mark)) if !entered.contains(&version) => {
                marked.insert(number, mark);
            }
            (Some(_), _) => {}
        }
        entered.insert(version);
    }
    // An entry whose version cannot be read may mean any folder, so the
    // folders are held to the entries only where each entry names one.
    if each_entry_names_a_version {
        for number in folders {
            if !entered.contains(&u64::from(*number)) {
                refusals.push(Refusal::new(
                    MARKS,
                    "",
                    format!(
                        "holds no entry of version {number}, and the schema's folder holds v{number}: each version folder has one entry"
                    ),
                ));
            }
        }
    }
    marked
}

/// An entry's mark, where it names `beta` or `stable`.
fn mark(fields: &Map<String, Value>, at: &str, refusals: &mut Vec<Refusal>) -> Option<Mark> {
    let value = fields.get("mark")?;
    let mark = value.as_str().and_then(Mark::read);
    if mark.is_none() {
        refusals.push(Refusal::new(
            MARKS,
            &format!("{at}/mark"),
            "is neither `beta` nor `stable`: a version is marked `beta` or `stable`",
        ));
    }
    mark
}

/// An entry's version, where it is a whole number from 1.
fn version(fields: &Map<String, Value>, at: &str, refusals: &mut Vec<Refusal>) -> Option<u64> {
    let value = fields.get("version")?;
    let version = value.as_u64().filter(|number| *number >= 1);
    if version.is_none() {
        refusals.push(Refusal::new(
            MARKS,
            &format!("{at}/version"),
            "is no whole number from 1: a version is a whole number from 1",
        ));
    }
    version
}
