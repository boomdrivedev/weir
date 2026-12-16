//! weir gives the opening of an account's ledger copy: the store `ledger`
//! with the account's id in place of a drive's, the ledger's schema with
//! each of its events and no table, and the ledger as the cloud speaks it
//! (ledger-teams, "weir gives the opening of an account's ledger copy").

use std::path::Path;

use weir_resident::check::Unfit;
use weir_resident::store::{open, CommitError, OpenStore};
use weir_resident::sync::Backend;
use weir_resident::tasks::Tasks;
use weir_schema::Mark;

use super::{at, folders, ledger_schema, made, runtime, team, ACCOUNT};
use crate::events::{self, Event};
use crate::{opening, schema, spoken, SPOKEN};

/// Opens the copy of [`ACCOUNT`] through weir's opening in the folders of
/// `root`, with no `host.toml`, on `tasks`.
async fn copy_of(root: &Path, tasks: &Tasks) -> OpenStore {
    open(
        opening(&folders(root), ACCOUNT),
        tasks.tracker(),
        tasks.token().clone(),
    )
    .await
    .expect("the copy opens")
}

/// Each version of the ledger's schema in the pinned copy, with its mark.
fn marks() -> Vec<(u32, Option<Mark>)> {
    ledger_schema()
        .versions
        .iter()
        .map(|version| (version.number, version.mark))
        .collect()
}

#[test]
fn the_copy_of_an_account() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = Tasks::new();
        let copy = copy_of(state.path(), &tasks).await;
        assert_eq!(copy.id(), "ledger_acct-1");
        assert_eq!(copy.backend(), &Backend::None);
        let schema = schema();
        let named: Vec<&str> = schema.events().iter().map(|e| e.name.as_str()).collect();
        assert_eq!(named, events::NAMES);
        assert!(schema.tables().is_empty(), "{:?}", schema.tables());
        copy.shut().await.unwrap();
    });
}

#[test]
fn the_versions_the_cloud_speaks() {
    let stable: Vec<u32> = marks()
        .into_iter()
        .filter(|(_, mark)| *mark == Some(Mark::Stable))
        .map(|(number, _)| number)
        .collect();
    assert_eq!(SPOKEN, stable.as_slice());
    assert_eq!(spoken().versions, SPOKEN);
    assert!(spoken().makers.is_empty());
}

#[test]
fn a_host_writes_no_team_event() {
    assert!(
        marks().contains(&(3, Some(Mark::Beta))),
        "the pinned copy marks version 3 beta: {:?}",
        marks()
    );
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = Tasks::new();
        let copy = copy_of(state.path(), &tasks).await;
        let made = Event::read("v3.TeamMade", made(&team(1), "release", &at("09:00")))
            .expect("the event passes its check")
            .input()
            .expect("its input");
        let refusal = copy
            .commit(vec![made])
            .await
            .expect_err("the commit is refused");
        assert!(
            matches!(
                &refusal,
                CommitError::Unfit {
                    why: Unfit::Unspoken { version: Some(3) },
                    ..
                }
            ),
            "{refusal:?}"
        );
        assert_eq!(copy.events(events::NAMES).unwrap(), vec![]);
        copy.shut().await.unwrap();
    });
}
