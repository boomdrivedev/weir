//! A store of a drive is named by its store and its drive, and a name or a
//! drive that is refused makes no folder (tool-stores).

use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use super::{build, folders, runtime, schema, spoken};
use crate::store::{open, store_id, DriveId, OpenError, Opening, StoreName};

/// The id of the store `name` for the drive `drive`.
fn id(name: &str, drive: &str) -> String {
    store_id(
        &StoreName::new(name).unwrap(),
        &DriveId::new(drive).unwrap(),
    )
}

/// The refusal of opening the store `name` for the drive `drive` with the
/// folders of a scratch folder, which it leaves empty.
fn refused(name: &str, drive: &str) -> OpenError {
    let state = tempfile::tempdir().unwrap();
    let tasks = TaskTracker::new();
    let refused = runtime().block_on(async {
        open(
            Opening::new(
                &folders(state.path()),
                name,
                drive,
                schema(),
                spoken(),
                build(),
            ),
            &tasks,
            CancellationToken::new(),
        )
        .await
        .expect_err("the opening is refused")
    });
    assert_eq!(
        std::fs::read_dir(state.path()).unwrap().count(),
        0,
        "the refused opening of {name} for {drive:?} made a folder"
    );
    refused
}

#[test]
fn a_store_of_the_drive_local() {
    assert_eq!(id("notes", "local"), "notes_local");
}

#[test]
fn a_store_of_a_drive_of_the_cloud() {
    let drive = "7c9e6679-7425-40de-944b-e07fc1f90ae7";
    assert_eq!(id("notes", drive), format!("notes_{drive}"));
}

#[test]
fn a_name_the_cloud_does_not_take() {
    let long = "n".repeat(33);
    for name in [
        "Notes",
        "notes-old",
        "notes_old",
        "7notes",
        "",
        long.as_str(),
    ] {
        let refusal = refused(name, "local");
        assert!(
            matches!(&refusal, OpenError::Name(refused) if refused == name),
            "{name}: {refusal:?}"
        );
        assert!(
            refusal.to_string().contains(&format!("`{name}`")),
            "{refusal}"
        );
    }
    assert!(StoreName::new(&"n".repeat(32)).is_ok());
}

#[test]
fn a_drive_that_is_not_an_id() {
    for drive in ["", "a/b", "a b", "a.b"] {
        let refusal = refused("notes", drive);
        assert!(
            matches!(&refusal, OpenError::Drive(refused) if refused == drive),
            "{drive}: {refusal:?}"
        );
        assert!(
            refusal.to_string().contains(&format!("`{drive}`")),
            "{refusal}"
        );
    }
}
