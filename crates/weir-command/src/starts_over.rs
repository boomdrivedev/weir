//! A store that starts over: said by `weir schema compare --starts-over`,
//! said and written by `weir schema publish --starts-over`, and passed over
//! by `weir schema compare --starts-over-file`, for a repository that holds
//! its schemas to a pinned set
//! (until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format).

use std::io::Write;
use std::path::Path;

use weir_schema::{Set, StartOver, StartOverError, StartOverRefusal};

use crate::{fetch_failed, print, repository_address, versions, Copy, Exit};

/// Names on standard error, in one line, what could not be read.
fn not_read(command: &str, why: &str, err: &mut dyn Write) -> Exit {
    let _ = writeln!(err, "weir {command}: {}", why.replace('\n', " "));
    Exit::NotRead
}

/// Each refusal on standard error, one a line, and what to hand in place of
/// a folder that holds more than the store.
fn refused(command: &str, refusals: &[StartOverRefusal], err: &mut dyn Write) -> Exit {
    for refusal in refusals {
        let _ = writeln!(err, "weir {command}: {refusal}");
    }
    let store = refusals.iter().find_map(|refusal| match refusal {
        StartOverRefusal::Other { store, .. } => Some(store),
        _ => None,
    });
    if let Some(store) = store {
        let _ = writeln!(
            err,
            "weir {command}: a folder that holds {store} alone leaves every other file as it is"
        );
    }
    Exit::Failed
}

/// `weir schema compare --stable <set> --starts-over <store> <folder>`: what
/// [`publish`] says of the same set, store and folder, on standard output,
/// exit 0, and nothing written. `<set>` is a folder where one stands there,
/// and else `<repository>@<branch>`, whichever the branch is. Its refusals and its exits are [`publish`]'s.
pub(crate) fn say(
    set: &str,
    store: &str,
    folder: &str,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Exit {
    let command = "schema compare";
    let brought = match weir_schema::read_set(Path::new(folder)) {
        Ok(brought) => brought,
        Err(error) => return not_read(command, &error.to_string(), err),
    };
    let today = time::OffsetDateTime::now_utc().date();
    let said = match set.rsplit_once('@') {
        Some((repository, branch)) if !Path::new(set).is_dir() => {
            let reached = repository_address(repository)
                .and_then(|address| Ok((Copy::of(&address)?, address)));
            let (copy, address) = match reached {
                Ok(reached) => reached,
                Err(why) => return not_read(command, &why, err),
            };
            match weir_schema::start_over_on(&copy.remote, branch, set, store, &brought, today) {
                Ok((_, said)) => said,
                Err(error) => return not_started(command, branch, &address, &error, err),
            }
        }
        _ => {
            let published = match weir_schema::read_set(Path::new(set)) {
                Ok(published) => published,
                Err(error) => return not_read(command, &error.to_string(), err),
            };
            match weir_schema::start_over(&published, set, None, store, &brought, today) {
                Ok(said) => said,
                Err(refusals) => return refused(command, &refusals, err),
            }
        }
    };
    print(command, said.lines().into_iter(), out, err)
}

/// Why a store did not start over on `branch` of the repository at
/// `address`, on standard error: exit 2 where the branch could not be
/// fetched or read, exit 1 for any other.
fn not_started(
    command: &str,
    branch: &str,
    address: &str,
    error: &StartOverError,
    err: &mut dyn Write,
) -> Exit {
    match error {
        StartOverError::Refused(refusals) => refused(command, refusals, err),
        StartOverError::Fetch(failure) => {
            let branches: &[&str] = match branch {
                "stable" => &["stable", "beta"],
                _ => &[branch],
            };
            not_read(command, &fetch_failed(branches, address, failure), err)
        }
        StartOverError::Read(error) => not_read(command, &error.to_string(), err),
        error => crate::failed(command, &error.to_string(), err),
    }
}

/// `weir schema publish --repository <repository> --branch <branch>
/// --starts-over <store> --asked-by <who> <folder>`: says on standard output
/// what goes, what changes, what comes and that every other file stays,
/// then commits it onto the branch, whichever it is, and names the commit,
/// exit 0; where the branch
/// already holds the store so, it says that and writes nothing, exit 0.
/// Each file outside the store that would change, and why the ask or the
/// write was refused, on standard error, exit 1; a folder it cannot read, a
/// repository it refuses, or a fetch or a read of the copy that fails, named
/// in one line, exit 2.
pub(crate) fn publish(
    repository: &str,
    branch: &str,
    store: &str,
    who: &str,
    folder: &str,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Exit {
    let command = "schema publish";
    let address = match repository_address(repository) {
        Ok(address) => address,
        Err(why) => return not_read(command, &why, err),
    };
    let brought = match weir_schema::read_set(Path::new(folder)) {
        Ok(brought) => brought,
        Err(error) => return not_read(command, &error.to_string(), err),
    };
    let copy = match Copy::of(&address) {
        Ok(copy) => copy,
        Err(why) => return not_read(command, &why, err),
    };
    let ask = weir_schema::StartOverAsk {
        store,
        branch,
        set: &format!("{repository}@{branch}"),
        who,
        stale_after: std::time::Duration::from_secs(60),
        clock: &time::OffsetDateTime::now_utc,
    };
    let mut say = |said: &StartOver| {
        said.lines()
            .iter()
            .try_for_each(|line| writeln!(out, "{line}"))
            .and_then(|()| out.flush())
            .map_err(|error| format!("standard output: {error}, so nothing was written"))
    };
    match weir_schema::publish_start_over(&copy.remote, &brought, &ask, &mut say) {
        Ok(weir_schema::Published::Landed(commit)) => {
            let line = format!("published onto {branch} as {commit}");
            print(command, std::iter::once(line), out, err)
        }
        Ok(weir_schema::Published::Held { .. }) => Exit::Done,
        Err(error) => not_started(command, branch, &address, &error, err),
    }
}

/// The stores that a compare passes over, each by its path in the set, and
/// a line for each entry of the file that named them.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct PassedOver {
    pub(crate) stores: Vec<String>,
    pub(crate) lines: Vec<String>,
}

/// The stores that `file` says start over from the pin `pin`, the revision
/// that `stable` was read at. An entry of another pin passes over nothing,
/// so the check is strict again once the pin has moved; nor does one whose
/// store `candidate` holds no version of, since that store went and did not
/// start over. `Err` says why the file or the pin was refused.
pub(crate) fn passed_over(
    file: &str,
    pin: &str,
    stable: &Set,
    candidate: &Set,
) -> Result<PassedOver, String> {
    revision(pin).map_err(|why| format!("--pin: {why}"))?;
    let text = std::fs::read_to_string(file).map_err(|error| format!("{file}: {error}"))?;
    let entries = entries(&text).map_err(|why| format!("{file}: {why}"))?;
    let mut passed_over = PassedOver::default();
    for Entry { store, pin: from } in entries {
        if from != pin {
            passed_over.lines.push(format!(
                "{store} is held as any other: {file} says it starts over from the pin {from}, \
                 and the pin is {pin}, so that entry can go"
            ));
        } else if !candidate.versions(&store).is_empty() {
            passed_over.lines.push(format!(
                "{store} starts over from the pin {pin}, so the stable set's {} of it went \
                 uncompared",
                versions(stable.versions(&store).len())
            ));
            passed_over.stores.push(store);
        }
    }
    Ok(passed_over)
}

/// A store that a repository's file says starts over, by its path in the
/// set, and the pin it starts over from.
#[derive(Debug, PartialEq)]
struct Entry {
    store: String,
    pin: String,
}

/// A commit's whole id, in the digits git writes.
fn revision(pin: &str) -> Result<(), String> {
    let whole = matches!(pin.len(), 40 | 64)
        && pin
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c));
    if whole {
        Ok(())
    } else {
        Err(format!("`{pin}` is no commit's whole id"))
    }
}

/// The entries of a file of `[[starts-over]]` tables, each of exactly
/// `store`, a store's name, and `pin`, a commit's whole id.
fn entries(text: &str) -> Result<Vec<Entry>, String> {
    let table: toml::Table = text
        .parse()
        .map_err(|error: toml::de::Error| error.to_string())?;
    if let Some(key) = table.keys().find(|key| *key != "starts-over") {
        return Err(format!(
            "`{key}` is not taken: the file holds [[starts-over]] tables alone"
        ));
    }
    let Some(listed) = table.get("starts-over") else {
        return Ok(Vec::new());
    };
    let not_an_entry =
        || "each [[starts-over]] is a table of exactly `store` and `pin`, both strings".to_string();
    let mut entries = Vec::new();
    for entry in listed.as_array().ok_or_else(not_an_entry)? {
        let fields = entry.as_table().ok_or_else(not_an_entry)?;
        let field = |name: &str| fields.get(name).and_then(toml::Value::as_str);
        let (Some(store), Some(pin), 2) = (field("store"), field("pin"), fields.len()) else {
            return Err(not_an_entry());
        };
        revision(pin)?;
        entries.push(Entry {
            store: weir_schema::store_path(store)?,
            pin: pin.to_string(),
        });
    }
    Ok(entries)
}
