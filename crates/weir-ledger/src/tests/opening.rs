//! weir gives the opening of an account's ledger copy: the store `ledger`
//! with the account's id in place of a drive's, the ledger's schema with
//! each of its events and no table of its own, the ledger as the cloud
//! speaks it, and the tool's build (ledger-teams, "weir gives the opening
//! of an account's ledger copy").

use std::path::Path;

use livestore_schema::Event as Defined;
use weir_resident::check::Unfit;
use weir_resident::store::{open, CommitError, OpenStore};
use weir_resident::sync::Backend;
use weir_resident::tasks::Tasks;
use weir_schema::Mark;

use super::{at, build, folders, ledger_schema, made, runtime, team, ACCOUNT};
use crate::events::{self, v3, Event};
use crate::{opening, schema, spoken, SPOKEN};

/// Opens the copy of [`ACCOUNT`] through weir's opening in the folders of
/// `root`, with no `host.toml`, on `tasks`.
async fn copy_of(root: &Path, tasks: &Tasks) -> OpenStore {
    open(
        opening(&folders(root), ACCOUNT, build()),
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
        let schema = schema().build();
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
        let made = Event::read(
            <v3::TeamMade as Defined>::NAME,
            made(&team(1), "release", &at("09:00")),
        )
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

#[test]
fn the_copy_names_the_tools_build() {
    let state = tempfile::tempdir().unwrap();
    runtime().block_on(async {
        let tasks = Tasks::new();
        let copy = copy_of(state.path(), &tasks).await;
        let live = copy.store().unwrap();
        let rows = live.query_raw(r#"select * from "build""#, &[]).unwrap();
        assert!(rows.is_empty(), "{rows:?}");
        let columns = live
            .query_raw(
                "select dflt_value from pragma_table_info('build') where name = 'name'",
                &[],
            )
            .unwrap();
        assert_eq!(columns.len(), 1, "{columns:?}");
        assert_eq!(columns[0]["dflt_value"], "'revision a1, built by b1'");
        let tables: Vec<String> = live
            .query_raw(
                "select name from sqlite_master where type = 'table' order by name",
                &[],
            )
            .unwrap()
            .iter()
            .map(|row| row["name"].as_str().expect("a name").to_string())
            .filter(|name| !name.starts_with("__livestore"))
            .collect();
        assert_eq!(tables, ["build"]);
        drop(live);
        copy.shut().await.unwrap();
    });
}
