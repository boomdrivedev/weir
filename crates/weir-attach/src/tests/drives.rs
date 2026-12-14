//! The host's own `host.toml` and the list of every drive that the host
//! keeps, each read from a scratch folder
//! (host-toml-lists-every-drive-the-host-keeps,
//! weir-attach-lists-the-hosts-drives-and-takes-each-tools-drive).

use std::path::{Path, PathBuf};

use proptest::prelude::*;

use crate::{is_drive_id, read_own_drives, AttachmentError, OwnDrive, OwnDrives, Refusal};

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
