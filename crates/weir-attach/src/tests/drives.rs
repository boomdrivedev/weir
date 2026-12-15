//! The host's own `host.toml` and the list of every drive that the host
//! keeps, each read from a scratch folder
//! (host-toml-lists-every-drive-the-host-keeps,
//! weir-attach-lists-the-hosts-drives-and-takes-each-tools-drive).

use std::path::{Path, PathBuf};

use proptest::prelude::*;

use crate::{
    is_drive_id, read_host_drives, read_own_drives, AttachmentError, DriveAccount, HostDrives,
    KeptDrive, OwnDrive, OwnDrives, Refusal, Repository,
};

/// Writes `text` to `name` under `folder`, making its folders, and gives
/// its path.
pub(crate) fn written(folder: &Path, name: &str, text: &str) -> PathBuf {
    let path = folder.join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, text).unwrap();
    path
}

/// The host's own `host.toml` read from the text `text`, which must read.
fn own(text: &str) -> OwnDrives {
    let scratch = tempfile::tempdir().unwrap();
    let path = written(scratch.path(), "host.toml", text);
    read_own_drives(&path).unwrap().unwrap()
}

/// The keys of the refusals of the host's own `host.toml` of the text
/// `text`, which must be refused, each line of its words naming the file.
fn own_refused(text: &str) -> Vec<String> {
    let scratch = tempfile::tempdir().unwrap();
    let path = written(scratch.path(), "host.toml", text);
    match read_own_drives(&path) {
        Err(error @ AttachmentError::Refused { .. }) => {
            for line in error.to_string().lines() {
                assert!(line.starts_with(&path.display().to_string()), "{line}");
            }
            let AttachmentError::Refused { refusals, .. } = error else {
                unreachable!()
            };
            refusals
                .into_iter()
                .map(|Refusal { key, .. }| key)
                .collect()
        }
        other => panic!("not refused: {other:?}"),
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1024))]

    /// A drive's id is not empty, and each of its characters is an ASCII
    /// letter, a digit, `-` or `_`
    /// (a-rule-over-every-input-is-one-property-test).
    #[test]
    fn drive_ids_are_letters_digits_dashes_and_underscores(
        text in prop_oneof![any::<String>(), "[A-Za-z0-9_-]{0,12}", "[A-Za-z0-9_ ./é-]{0,12}"]
    ) {
        let expected = !text.is_empty()
            && text
                .chars()
                .all(|c| matches!(c, 'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_'));
        prop_assert_eq!(is_drive_id(&text), expected, "{:?}", text);
    }
}

#[test]
fn own_no_file() {
    let scratch = tempfile::tempdir().unwrap();
    let read = read_own_drives(&scratch.path().join("host.toml")).unwrap();
    assert_eq!(read, None);
}

#[test]
fn own_two_drives_and_a_default() {
    let own = own(r#"
format = "weir-host-drives/1"
default_drive = "0193-c2"

[[drives]]
id = "0193-c2"
name = "work"
repositories = ["example/notes", "example/site"]

[[drives]]
id = "0193-f9"
"#);
    assert_eq!(
        own,
        OwnDrives {
            default_drive: Some("0193-c2".into()),
            drives: vec![
                OwnDrive {
                    id: "0193-c2".into(),
                    name: Some("work".into()),
                    repositories: vec!["example/notes".into(), "example/site".into()],
                },
                OwnDrive {
                    id: "0193-f9".into(),
                    name: None,
                    repositories: vec![],
                },
            ],
            tools: toml::Table::new(),
        }
    );
}

#[test]
fn own_a_file_of_its_format_alone() {
    let own = own("format = \"weir-host-drives/1\"\n");
    assert_eq!(own.default_drive, None);
    assert_eq!(own.drives, []);
    assert!(own.tools.is_empty());
}

#[test]
fn own_a_tools_own_key() {
    let own = own(r#"
format = "weir-host-drives/1"

[[drives]]
id = "0193-c2"

[workspaces]
vscode = true
"#);
    assert_eq!(own.drives.len(), 1);
    assert_eq!(own.tools.len(), 1);
    let workspaces = own.tools["workspaces"].as_table().unwrap();
    assert_eq!(workspaces["vscode"].as_bool(), Some(true));
}

#[test]
fn own_a_file_with_no_format() {
    assert_eq!(own_refused("default_drive = \"0193-c2\"\n"), ["format"]);
}

#[test]
fn own_a_key_of_an_accounts_file_in_a_drive() {
    let text = r#"
format = "weir-host-drives/1"

[[drives]]
id = "0193-c2"
stores = ["notes"]
"#;
    assert_eq!(own_refused(text), ["drives[0].stores"]);
}

#[test]
fn own_one_id_for_two_drives() {
    let text = r#"
format = "weir-host-drives/1"

[[drives]]
id = "0193-c2"

[[drives]]
id = "0193-c2"
"#;
    assert_eq!(own_refused(text), ["drives[1].id"]);
}

#[test]
fn own_three_refusals_at_once() {
    let text = r#"
format = "weir-host-drives/1"
default_drive = "a/b"

[[drives]]
repositories = ["notes"]
"#;
    assert_eq!(
        own_refused(text),
        ["default_drive", "drives[0].id", "drives[0].repositories"]
    );
}

/// The faults of the host's own file that each scenario leaves out: text
/// that is not TOML, a later format, a value of another type, and a drive
/// whose id is not of a drive id's form, each refused by its key.
#[test]
fn own_the_other_refusals() {
    let cases: [(&str, &[&str]); 5] = [
        ("format = \n", &[""]),
        ("format = \"weir-host-drives/2\"\n", &["format"]),
        ("format = 1\n", &["format"]),
        (
            "format = \"weir-host-drives/1\"\ndrives = \"d1\"\n",
            &["drives"],
        ),
        (
            "format = \"weir-host-drives/1\"\n[[drives]]\nid = \"my work\"\nname = 1\n",
            &["drives[0].id", "drives[0].name"],
        ),
    ];
    for (text, keys) in cases {
        assert_eq!(own_refused(text), keys, "{text}");
    }
}

/// The text of an account's `host.toml` for the account `account`, with
/// `rest` after weir's top-level keys: its drives and any tool's key.
pub(crate) fn account_text(account: &str, rest: &str) -> String {
    format!(
        "format = \"weir-attachment/1\"\n\
         host_id = \"hst-21fe31dfa154a261626bf854046fd227\"\n\
         account_id = \"{account}\"\n\
         cloud_origin = \"https://cloud.example\"\n\
         {rest}"
    )
}

/// Writes the `host.toml` of the account `account` in `folder`, with
/// `rest` after weir's top-level keys, and gives its path.
pub(crate) fn account(folder: &Path, account: &str, rest: &str) -> PathBuf {
    written(
        folder,
        &format!("accounts/{account}/host.toml"),
        &account_text(account, rest),
    )
}

/// The `[[drives]]` table of the drive `id`, with `rest` in it.
pub(crate) fn drive(id: &str, rest: &str) -> String {
    format!("\n[[drives]]\nid = \"{id}\"\n{rest}")
}

/// The ids of the drives that `drives` lists, in its order.
pub(crate) fn ids(drives: &HostDrives) -> Vec<&str> {
    drives
        .drives
        .iter()
        .map(|drive| drive.id.as_str())
        .collect()
}

/// The keys of each refusal of the file of `error`, which must name `path`.
fn unread_keys(error: &AttachmentError, path: &Path) -> Vec<String> {
    match error {
        AttachmentError::Refused { path: at, refusals } => {
            assert_eq!(at, path);
            refusals.iter().map(|refusal| refusal.key.clone()).collect()
        }
        other => panic!("not refused: {other:?}"),
    }
}

#[test]
fn listed_an_empty_folder() {
    let scratch = tempfile::tempdir().unwrap();
    let drives = read_host_drives(scratch.path()).unwrap();
    assert_eq!(ids(&drives), Vec::<&str>::new());
    assert_eq!(drives.default_drive, None);
    assert!(drives.unread.is_empty(), "{:?}", drives.unread);
    assert_eq!(drives.own, scratch.path().join("host.toml"));
}

#[test]
fn listed_an_accounts_folder_with_no_host_toml() {
    let scratch = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(scratch.path().join("accounts/acct-1")).unwrap();
    let drives = read_host_drives(scratch.path()).unwrap();
    assert_eq!(ids(&drives), Vec::<&str>::new());
    assert!(drives.unread.is_empty(), "{:?}", drives.unread);
}

#[test]
fn listed_two_accounts_and_the_hosts_own_drives() {
    let scratch = tempfile::tempdir().unwrap();
    let second = account(scratch.path(), "acct-2", &drive("d2", ""));
    let first = account(
        scratch.path(),
        "acct-1",
        &drive("d1", "stores = [\"notes\"]\n"),
    );
    written(
        scratch.path(),
        "host.toml",
        &format!(
            "format = \"weir-host-drives/1\"\ndefault_drive = \"d3\"\n{}",
            drive("d3", "")
        ),
    );
    let drives = read_host_drives(scratch.path()).unwrap();
    assert!(drives.unread.is_empty(), "{:?}", drives.unread);
    assert_eq!(ids(&drives), ["d1", "d2", "d3"]);
    assert_eq!(drives.default_drive.as_deref(), Some("d3"));
    let [d1, d2, d3] = &drives.drives[..] else {
        unreachable!()
    };
    assert_eq!(
        d1.account,
        Some(DriveAccount {
            host_toml: first,
            account_id: "acct-1".into(),
            stores: vec!["notes".into()],
        })
    );
    assert_eq!(
        d2.account,
        Some(DriveAccount {
            host_toml: second,
            account_id: "acct-2".into(),
            stores: Vec::new(),
        })
    );
    assert_eq!(d3.account, None);
}

#[test]
fn listed_a_drive_that_has_joined_an_account() {
    let scratch = tempfile::tempdir().unwrap();
    let first = account(scratch.path(), "acct-1", &drive("d1", ""));
    written(
        scratch.path(),
        "host.toml",
        &format!("format = \"weir-host-drives/1\"\n{}", drive("d1", "")),
    );
    let drives = read_host_drives(scratch.path()).unwrap();
    assert_eq!(ids(&drives), ["d1"]);
    let account = drives.drives[0].account.as_ref().unwrap();
    assert_eq!(account.host_toml, first);
    assert_eq!(account.account_id, "acct-1");
}

#[test]
fn listed_two_accounts_that_name_one_drive() {
    let scratch = tempfile::tempdir().unwrap();
    let first = account(scratch.path(), "acct-1", &drive("d1", ""));
    account(scratch.path(), "acct-2", &drive("d1", ""));
    let drives = read_host_drives(scratch.path()).unwrap();
    assert_eq!(ids(&drives), ["d1"]);
    assert_eq!(drives.drives[0].account.as_ref().unwrap().host_toml, first);
}

#[test]
fn listed_an_accounts_file_of_a_later_format() {
    let scratch = tempfile::tempdir().unwrap();
    let text =
        account_text("acct-1", &drive("d1", "")).replace("weir-attachment/1", "weir-attachment/2");
    let first = written(scratch.path(), "accounts/acct-1/host.toml", &text);
    account(scratch.path(), "acct-2", &drive("d2", ""));
    let drives = read_host_drives(scratch.path()).unwrap();
    assert_eq!(ids(&drives), ["d2"]);
    let [unread] = &drives.unread[..] else {
        panic!("{:?}", drives.unread)
    };
    assert_eq!(unread_keys(unread, &first), ["format"]);
}

#[test]
fn listed_the_hosts_own_file_that_does_not_read() {
    let scratch = tempfile::tempdir().unwrap();
    let own = written(
        scratch.path(),
        "host.toml",
        &format!(
            "format = \"weir-host-drives/2\"\ndefault_drive = \"d1\"\n{}",
            drive("d1", "")
        ),
    );
    let drives = read_host_drives(scratch.path()).unwrap();
    assert_eq!(ids(&drives), Vec::<&str>::new());
    assert_eq!(drives.default_drive, None);
    let [unread] = &drives.unread[..] else {
        panic!("{:?}", drives.unread)
    };
    assert_eq!(unread_keys(unread, &own), ["format"]);
}

#[test]
fn listed_an_accounts_folder_that_is_a_file() {
    let scratch = tempfile::tempdir().unwrap();
    let accounts = written(scratch.path(), "accounts", "");
    match read_host_drives(scratch.path()) {
        Err(error @ AttachmentError::Io { .. }) => {
            let AttachmentError::Io { path, .. } = &error else {
                unreachable!()
            };
            assert_eq!(path, &accounts);
            assert!(error.to_string().contains("accounts"), "{error}");
        }
        other => panic!("not refused: {other:?}"),
    }
}

/// The repositories of the one drive `d1` that an account's `host.toml`
/// with `rest` after its drive lists.
fn repositories_of_d1(rest: &str) -> Vec<Repository> {
    let scratch = tempfile::tempdir().unwrap();
    account(
        scratch.path(),
        "acct-1",
        &format!("{}{rest}", drive("d1", "")),
    );
    let drives = read_host_drives(scratch.path()).unwrap();
    assert!(drives.unread.is_empty(), "{:?}", drives.unread);
    assert_eq!(ids(&drives), ["d1"]);
    drives.drives[0].repositories.clone()
}

/// A repository with its address and its earlier names.
fn repository(address: &str, was: &[&str]) -> Repository {
    Repository {
        address: address.into(),
        was: was.iter().map(|name| name.to_string()).collect(),
    }
}

#[test]
fn repositories_as_an_array() {
    let repositories =
        repositories_of_d1("\n[registered_repositories]\nd1 = [\"example/notes\"]\n");
    assert_eq!(repositories, [repository("example/notes", &[])]);
}

#[test]
fn repositories_with_their_earlier_names() {
    let repositories = repositories_of_d1(
        "\n[registered_repositories.d1]\n\"example/notes\" = { id = 1, was = [\"other/notes\"] }\n",
    );
    assert_eq!(
        repositories,
        [repository("example/notes", &["other/notes"])]
    );
}

#[test]
fn repositories_never_sent() {
    assert_eq!(repositories_of_d1(""), []);
}

/// A value of `registered_repositories` of another form gives the drive no
/// repository.
#[test]
fn repositories_of_another_form() {
    for rest in [
        "\n[registered_repositories]\nd1 = \"example/notes\"\n",
        "\n[registered_repositories]\nd1 = [\"example/notes\", 1]\n",
    ] {
        assert_eq!(repositories_of_d1(rest), [], "{rest}");
    }
    let scratch = tempfile::tempdir().unwrap();
    account(
        scratch.path(),
        "acct-1",
        &format!(
            "registered_repositories = [\"example/notes\"]\n{}",
            drive("d1", "")
        ),
    );
    let drives = read_host_drives(scratch.path()).unwrap();
    assert_eq!(drives.drives[0].repositories, []);
}

#[test]
fn repositories_of_the_hosts_own_drive() {
    let scratch = tempfile::tempdir().unwrap();
    written(
        scratch.path(),
        "host.toml",
        &format!(
            "format = \"weir-host-drives/1\"\n{}",
            drive("d1", "repositories = [\"example/notes\"]\n")
        ),
    );
    let drives = read_host_drives(scratch.path()).unwrap();
    assert_eq!(
        drives.drives[0].repositories,
        [repository("example/notes", &[])]
    );
}

#[test]
fn repositories_kept_in_any_case() {
    let kept = KeptDrive {
        id: "d1".into(),
        name: None,
        repositories: vec![repository("example/notes", &["other/notes"])],
        account: None,
    };
    assert!(kept.keeps("Example/Notes"));
    assert!(kept.keeps("OTHER/notes"));
    assert!(!kept.keeps("example/site"));
}

/// Whether the drive `id` that `folder` lists syncs each of `stores`, in
/// their order.
fn syncs(folder: &Path, id: &str, stores: [&str; 2]) -> [bool; 2] {
    let drives = read_host_drives(folder).unwrap();
    assert!(drives.unread.is_empty(), "{:?}", drives.unread);
    let drive = drives.drives.iter().find(|drive| drive.id == id).unwrap();
    stores.map(|store| drive.syncs(store))
}

#[test]
fn syncs_a_drive_that_lists_its_stores() {
    let scratch = tempfile::tempdir().unwrap();
    account(
        scratch.path(),
        "acct-1",
        &drive("d1", "stores = [\"notes\"]\n"),
    );
    assert_eq!(
        syncs(scratch.path(), "d1", ["notes", "files"]),
        [true, false]
    );
}

#[test]
fn syncs_a_drive_that_lists_no_stores() {
    let scratch = tempfile::tempdir().unwrap();
    account(scratch.path(), "acct-1", &drive("d1", ""));
    assert_eq!(
        syncs(scratch.path(), "d1", ["notes", "files"]),
        [false, false]
    );
}

#[test]
fn syncs_a_drive_of_the_hosts_own_file() {
    let scratch = tempfile::tempdir().unwrap();
    written(
        scratch.path(),
        "host.toml",
        &format!("format = \"weir-host-drives/1\"\n{}", drive("d3", "")),
    );
    assert_eq!(
        syncs(scratch.path(), "d3", ["notes", "files"]),
        [false, false]
    );
}

#[test]
fn syncs_a_drive_that_lists_the_ledger() {
    let scratch = tempfile::tempdir().unwrap();
    account(
        scratch.path(),
        "acct-1",
        &drive("d1", "stores = [\"ledger\", \"notes\"]\n"),
    );
    assert_eq!(
        syncs(scratch.path(), "d1", ["notes", "ledger"]),
        [true, false]
    );
}
