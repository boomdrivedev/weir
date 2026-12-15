//! Which drive a tool takes, against a list of the host's drives built in
//! the test or read from a scratch folder
//! (a-tool-takes-the-named-drive-else-its-repositorys-else-the-default,
//! weir-attach-lists-the-hosts-drives-and-takes-each-tools-drive).

use std::path::{Path, PathBuf};

use proptest::prelude::*;

use super::drives::{account, account_text, drive, written};
use crate::{
    read_host_drives, DriveAsk, DriveError, DriveFrom, HostDrives, KeptDrive, Repository,
    TakenDrive,
};

/// A listed drive of the host's own file, with its name and the
/// repositories it keeps.
fn kept(id: &str, name: Option<&str>, repositories: &[&str]) -> KeptDrive {
    KeptDrive {
        id: id.into(),
        name: name.map(Into::into),
        repositories: repositories
            .iter()
            .map(|address| Repository {
                address: address.to_string(),
                was: Vec::new(),
            })
            .collect(),
        account: None,
    }
}

/// The host's drives `drives`, with the default `default`, as a host's own
/// file that reads gives them, and no file that does not read.
fn listed(drives: Vec<KeptDrive>, default: Option<&str>) -> HostDrives {
    HostDrives {
        own: PathBuf::from("/host/host.toml"),
        own_read: true,
        default_drive: default.map(Into::into),
        drives,
        unread: Vec::new(),
    }
}

/// The drive taken for `ask`, which must be taken: its id and which of the
/// four gave it.
fn take(drives: &HostDrives, ask: DriveAsk<'_>) -> (String, DriveFrom) {
    let TakenDrive { id, from, kept } = drives.take_drive(&ask).unwrap();
    if let Some(kept) = kept {
        assert_eq!(kept.id, id);
    }
    (id, from)
}

#[test]
fn taken_each_of_the_four() {
    let drives = listed(
        vec![
            kept("d1", None, &[]),
            kept("d2", None, &[]),
            kept("d3", None, &["example/notes"]),
            kept("d4", None, &[]),
        ],
        Some("d4"),
    );
    let asks = [
        (Some("d1"), Some("d2"), Some("example/notes")),
        (None, Some("d2"), Some("example/notes")),
        (None, None, Some("example/notes")),
        (None, None, None),
    ];
    let expected = [
        ("d1", DriveFrom::Named),
        ("d2", DriveFrom::Variable),
        ("d3", DriveFrom::Repository),
        ("d4", DriveFrom::Default),
    ];
    for ((named, variable, repository), (id, from)) in asks.into_iter().zip(expected) {
        let ask = DriveAsk {
            named,
            variable,
            repository,
        };
        let taken = drives.take_drive(&ask).unwrap();
        assert_eq!(taken.id, id, "{ask:?}");
        assert_eq!(taken.from, from, "{ask:?}");
        let index = drives.drives.iter().position(|d| d.id == id).unwrap();
        assert_eq!(taken.kept.as_ref(), Some(&drives.drives[index]), "{ask:?}");
    }
}

#[test]
fn taken_past_an_empty_name() {
    let drives = listed(vec![kept("d2", None, &[])], None);
    let ask = DriveAsk {
        named: Some(""),
        variable: Some("d2"),
        repository: None,
    };
    assert_eq!(take(&drives, ask), ("d2".into(), DriveFrom::Variable));
}

/// One of a name or a variable that a tool can give: missing, empty, a
/// listed drive's id, or a listed drive's name.
fn a_drive() -> impl Strategy<Value = Option<String>> {
    prop_oneof![
        Just(None),
        Just(Some(String::new())),
        (1..=4usize).prop_map(|n| Some(format!("d{n}"))),
        (1..=4usize).prop_map(|n| Some(format!("drive-{n}"))),
    ]
}

/// A repository that a tool can give: missing, empty, or one that a listed
/// drive keeps.
fn a_repository() -> impl Strategy<Value = Option<String>> {
    prop_oneof![
        Just(None),
        Just(Some(String::new())),
        (1..=4usize).prop_map(|n| Some(format!("example/repo-{n}"))),
    ]
}

/// The id of the listed drive that `given` names, by its id or its name.
fn id_of(given: &str) -> String {
    given.replace("drive-", "d")
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    /// The drive of the first one given and not empty, in the order name,
    /// variable, repository, else the default
    /// (a-rule-over-every-input-is-one-property-test).
    #[test]
    fn taken_first_one_given_for_every_ask(
        named in a_drive(),
        variable in a_drive(),
        repository in a_repository(),
        default in 1..=4usize,
    ) {
        let drives = listed(
            (1..=4)
                .map(|n| {
                    let name = format!("drive-{n}");
                    let address = format!("example/repo-{n}");
                    kept(&format!("d{n}"), Some(&name), &[&address])
                })
                .collect(),
            Some(&format!("d{default}")),
        );
        let ask = DriveAsk {
            named: named.as_deref(),
            variable: variable.as_deref(),
            repository: repository.as_deref(),
        };
        let filled = |value: &Option<String>| value.clone().filter(|v| !v.is_empty());
        let expected = if let Some(named) = filled(&named) {
            (id_of(&named), DriveFrom::Named)
        } else if let Some(variable) = filled(&variable) {
            (id_of(&variable), DriveFrom::Variable)
        } else if let Some(repository) = filled(&repository) {
            (repository.replace("example/repo-", "d"), DriveFrom::Repository)
        } else {
            (format!("d{default}"), DriveFrom::Default)
        };
        prop_assert_eq!(take(&drives, ask), expected, "{:?}", ask);
    }
}

/// The ask of a tool that names `named` alone.
fn naming(named: &str) -> DriveAsk<'_> {
    DriveAsk {
        named: Some(named),
        ..DriveAsk::default()
    }
}

#[test]
fn named_a_drive_named_by_its_name() {
    let drives = listed(vec![kept("0193-c2", Some("work"), &[])], None);
    let taken = drives.take_drive(&naming("work")).unwrap();
    assert_eq!(taken.id, "0193-c2");
    assert_eq!(taken.from, DriveFrom::Named);
    assert_eq!(taken.kept.as_ref(), Some(&drives.drives[0]));
}

#[test]
fn named_an_id_before_a_name() {
    let drives = listed(
        vec![kept("work", None, &[]), kept("0193-c2", Some("work"), &[])],
        None,
    );
    let taken = drives.take_drive(&naming("work")).unwrap();
    assert_eq!(taken.id, "work");
    assert_eq!(taken.kept.as_ref(), Some(&drives.drives[0]));
}

#[test]
fn named_one_name_for_two_drives() {
    let drives = listed(
        vec![kept("d1", Some("work"), &[]), kept("d2", Some("work"), &[])],
        None,
    );
    let error = drives.take_drive(&naming("work")).unwrap_err();
    assert_eq!(
        error,
        DriveError::OneNameTwoDrives {
            from: DriveFrom::Named,
            name: "work".into(),
            ids: vec!["d1".into(), "d2".into()],
        }
    );
    assert_eq!(
        error.to_string(),
        "the drive `work` was named, and the host lists 2 drives of that name, `d1` and `d2`: name the drive by its id"
    );
    let variable = DriveAsk {
        variable: Some("work"),
        ..DriveAsk::default()
    };
    assert_eq!(
        drives.take_drive(&variable).unwrap_err().to_string(),
        "the variable named the drive `work`, and the host lists 2 drives of that name, `d1` and `d2`: name the drive by its id"
    );
}

#[test]
fn named_an_id_that_the_host_does_not_list() {
    let drives = listed(Vec::new(), None);
    let id = "7c9e6679-7425-40de-944b-e07fc1f90ae7";
    let taken = drives.take_drive(&naming(id)).unwrap();
    assert_eq!(
        taken,
        TakenDrive {
            id: id.into(),
            from: DriveFrom::Named,
            kept: None,
        }
    );
}

#[test]
fn named_a_name_that_is_no_drives_id() {
    let drives = listed(vec![kept("d1", Some("work"), &[])], None);
    let error = drives.take_drive(&naming("my work")).unwrap_err();
    assert_eq!(
        error,
        DriveError::NotADrive {
            from: DriveFrom::Named,
            text: "my work".into(),
        }
    );
    assert_eq!(
        error.to_string(),
        "the drive `my work` was named, and the host lists no drive of that id or that name, and `my work` is not a drive's id, which is letters, digits, `-` and `_`"
    );
}

/// The ask of a tool that runs in `repository` and names no drive.
fn running_in(repository: &str) -> DriveAsk<'_> {
    DriveAsk {
        repository: Some(repository),
        ..DriveAsk::default()
    }
}

#[test]
fn repository_by_an_earlier_name() {
    let mut d1 = kept("d1", None, &["example/notes"]);
    d1.repositories[0].was = vec!["other/notes".into()];
    let drives = listed(vec![d1], None);
    assert_eq!(
        take(&drives, running_in("Other/Notes")),
        ("d1".into(), DriveFrom::Repository)
    );
}

#[test]
fn repository_that_two_drives_keep() {
    let drives = listed(
        vec![
            kept("d1", None, &["example/notes"]),
            kept("d2", None, &["example/notes"]),
        ],
        Some("d1"),
    );
    let error = drives.take_drive(&running_in("example/notes")).unwrap_err();
    assert_eq!(
        error,
        DriveError::TwoDrivesKeep {
            repository: "example/notes".into(),
            ids: vec!["d1".into(), "d2".into()],
        }
    );
    assert_eq!(
        error.to_string(),
        "no drive was named, and the host lists 2 drives that keep `example/notes`, `d1` and `d2`: name the drive"
    );
}

#[test]
fn repository_that_no_drive_keeps() {
    let drives = listed(
        vec![kept("d1", None, &["example/notes"]), kept("d2", None, &[])],
        Some("d2"),
    );
    assert_eq!(
        take(&drives, running_in("example/site")),
        ("d2".into(), DriveFrom::Default)
    );
}

/// The host's own `host.toml` in `folder`, naming `default` where given,
/// with `rest` after its keys, and its path.
fn own_file(folder: &Path, default: Option<&str>, rest: &str) -> PathBuf {
    let default = default
        .map(|id| format!("default_drive = \"{id}\"\n"))
        .unwrap_or_default();
    written(
        folder,
        "host.toml",
        &format!("format = \"weir-host-drives/1\"\n{default}{rest}"),
    )
}

/// The ask of a tool that gives nothing.
const NOTHING: DriveAsk<'static> = DriveAsk {
    named: None,
    variable: None,
    repository: None,
};

#[test]
fn default_that_has_joined_an_account() {
    let scratch = tempfile::tempdir().unwrap();
    own_file(scratch.path(), Some("d1"), "");
    let first = account(scratch.path(), "acct-1", &drive("d1", ""));
    let drives = read_host_drives(scratch.path()).unwrap();
    let taken = drives.take_drive(&NOTHING).unwrap();
    assert_eq!(taken.id, "d1");
    assert_eq!(taken.from, DriveFrom::Default);
    assert_eq!(taken.kept.unwrap().account.unwrap().host_toml, first);
}

#[test]
fn default_a_host_with_no_default() {
    let scratch = tempfile::tempdir().unwrap();
    let own = own_file(scratch.path(), None, &drive("d1", ""));
    let drives = read_host_drives(scratch.path()).unwrap();
    let error = drives.take_drive(&NOTHING).unwrap_err();
    assert_eq!(
        error,
        DriveError::NoDefault {
            own: own.clone(),
            there: true,
            repository: None,
        }
    );
    assert_eq!(
        error.to_string(),
        format!(
            "no drive was named, and no repository was given, and {} names no default drive: give it a `default_drive`",
            own.display()
        )
    );
}

#[test]
fn default_that_no_file_lists() {
    let scratch = tempfile::tempdir().unwrap();
    let own = own_file(scratch.path(), Some("d9"), &drive("d1", ""));
    account(scratch.path(), "acct-1", &drive("d2", ""));
    let drives = read_host_drives(scratch.path()).unwrap();
    let error = drives
        .take_drive(&DriveAsk {
            repository: Some("example/site"),
            ..NOTHING
        })
        .unwrap_err();
    assert_eq!(
        error,
        DriveError::DefaultNotKept {
            own: own.clone(),
            id: "d9".into(),
            repository: Some("example/site".into()),
        }
    );
    assert_eq!(
        error.to_string(),
        format!(
            "no drive was named, and no drive keeps `example/site`, and the default drive `d9` that {} names is listed by no host.toml of the host",
            own.display()
        )
    );
}

#[test]
fn default_with_no_own_file() {
    let scratch = tempfile::tempdir().unwrap();
    account(scratch.path(), "acct-1", &drive("d1", ""));
    let drives = read_host_drives(scratch.path()).unwrap();
    let own = scratch.path().join("host.toml");
    let error = drives.take_drive(&NOTHING).unwrap_err();
    assert_eq!(
        error,
        DriveError::NoDefault {
            own: own.clone(),
            there: false,
            repository: None,
        }
    );
    assert_eq!(
        error.to_string(),
        format!(
            "no drive was named, and no repository was given, and the host keeps no default drive: write {} with `format = \"weir-host-drives/1\"` and a `default_drive`",
            own.display()
        )
    );
}

/// The `host.toml` of `acct-1` in `folder`, naming the format
/// `weir-attachment/2`, which weir does not read, and its path.
fn later_format(folder: &Path) -> PathBuf {
    written(
        folder,
        "accounts/acct-1/host.toml",
        &account_text("acct-1", &drive("d1", "")).replace("weir-attachment/1", "weir-attachment/2"),
    )
}

/// The words of the refusal of the file at `path`, of the format
/// `weir-attachment/2`.
fn later_format_words(path: &Path) -> String {
    format!(
        "{}: format: is `weir-attachment/2`, and weir reads `weir-attachment/1`",
        path.display()
    )
}

#[test]
fn unread_a_named_drive_beside_a_file_that_does_not_read() {
    let scratch = tempfile::tempdir().unwrap();
    let first = later_format(scratch.path());
    let drives = read_host_drives(scratch.path()).unwrap();
    let error = drives.take_drive(&naming("d1")).unwrap_err();
    assert_eq!(
        error,
        DriveError::Unread {
            from: DriveFrom::Named,
            asked: Some("d1".into()),
            unread: vec![later_format_words(&first)],
        }
    );
    assert_eq!(
        error.to_string(),
        format!(
            "the drive `d1` was named, and no host.toml of the host that reads lists it, beside a host.toml that does not read:\n{}",
            later_format_words(&first)
        )
    );
}

#[test]
fn unread_a_listed_drive_beside_a_file_that_does_not_read() {
    let scratch = tempfile::tempdir().unwrap();
    later_format(scratch.path());
    let second = account(scratch.path(), "acct-2", &drive("d2", ""));
    let drives = read_host_drives(scratch.path()).unwrap();
    let taken = drives.take_drive(&naming("d2")).unwrap();
    assert_eq!(taken.id, "d2");
    assert_eq!(taken.from, DriveFrom::Named);
    assert_eq!(taken.kept.unwrap().account.unwrap().host_toml, second);
}

#[test]
fn unread_a_repository_beside_a_file_that_does_not_read() {
    let scratch = tempfile::tempdir().unwrap();
    let first = later_format(scratch.path());
    own_file(scratch.path(), Some("d2"), &drive("d2", ""));
    let drives = read_host_drives(scratch.path()).unwrap();
    let error = drives.take_drive(&running_in("example/notes")).unwrap_err();
    assert_eq!(
        error,
        DriveError::Unread {
            from: DriveFrom::Repository,
            asked: Some("example/notes".into()),
            unread: vec![later_format_words(&first)],
        }
    );
    assert!(
        error.to_string().ends_with(&later_format_words(&first)),
        "{error}"
    );
}

/// The default too is refused where weir finds it in no file that reads.
#[test]
fn unread_the_default_beside_a_file_that_does_not_read() {
    let scratch = tempfile::tempdir().unwrap();
    let first = later_format(scratch.path());
    own_file(scratch.path(), Some("d1"), "");
    let drives = read_host_drives(scratch.path()).unwrap();
    let error = drives.take_drive(&NOTHING).unwrap_err();
    assert_eq!(
        error,
        DriveError::Unread {
            from: DriveFrom::Default,
            asked: Some("d1".into()),
            unread: vec![later_format_words(&first)],
        }
    );
}
