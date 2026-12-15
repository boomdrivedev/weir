//! Reading and writing `host.toml` at the path the caller gives.

use std::path::Path;

use crate::{
    can_write_attachment, read_attachment, write_attachment, Attachment, AttachmentError, Drive,
    Origin, Refusal, LEDGER,
};

/// The `host.toml` of an attached host, as the attach writes it.
pub(crate) const ATTACHED: &str = "\
# Written by the host's attach: attach again to change it.
format = \"weir-attachment/1\"
host_id = \"hst-21fe31dfa154a261626bf854046fd227\"
account_id = \"acct-1\"
cloud_origin = \"https://cloud.example\"

[[drives]]
id = \"7c9e6679-7425-40de-944b-e07fc1f90ae7\"
name = \"atlas\"
";

/// Writes `text` to `host.toml` in `dir`, and gives its path.
pub(crate) fn host_toml(dir: &Path, text: &str) -> std::path::PathBuf {
    let path = dir.join("host.toml");
    std::fs::write(&path, text).unwrap();
    path
}

/// The problems reported for the file `text`, which must be refused. Each
/// problem must name the file.
fn refusals(text: &str) -> Vec<Refusal> {
    let scratch = tempfile::tempdir().unwrap();
    let path = host_toml(scratch.path(), text);
    match read_attachment(&path) {
        Err(error @ AttachmentError::Refused { .. }) => {
            for line in error.to_string().lines() {
                assert!(line.starts_with(&path.display().to_string()), "{line}");
            }
            let AttachmentError::Refused { refusals, .. } = error else {
                unreachable!()
            };
            refusals
        }
        other => panic!("not refused: {other:?}"),
    }
}

/// The attachment parsed from the file `text`, which must parse.
fn read(text: &str) -> Attachment {
    let scratch = tempfile::tempdir().unwrap();
    let path = host_toml(scratch.path(), text);
    read_attachment(&path).unwrap().unwrap()
}

#[test]
fn no_file() {
    let scratch = tempfile::tempdir().unwrap();
    let read = read_attachment(&scratch.path().join("host.toml")).unwrap();
    assert_eq!(read, None);
}

#[test]
fn an_attached_hosts_file_read() {
    let attachment = read(ATTACHED);
    assert_eq!(attachment.host_id, "hst-21fe31dfa154a261626bf854046fd227");
    assert_eq!(attachment.account_id, "acct-1");
    assert_eq!(attachment.cloud_origin.as_str(), "https://cloud.example");
    assert_eq!(attachment.drives.len(), 1);
    assert_eq!(attachment.drives[0].name.as_deref(), Some("atlas"));
    assert!(attachment.tools.is_empty());
}

#[test]
fn a_key_in_a_drive_that_weir_does_not_name() {
    let text = format!("{ATTACHED}repositories = []\n");
    let refusals = refusals(&text);
    assert_eq!(refusals.len(), 1, "{refusals:?}");
    assert!(refusals[0].key.ends_with("repositories"), "{refusals:?}");
}

#[test]
fn a_later_format() {
    let text = ATTACHED.replace("weir-attachment/1", "weir-attachment/2");
    let refusals = refusals(&text);
    assert_eq!(refusals.len(), 1, "{refusals:?}");
    assert_eq!(refusals[0].key, "format");
}

#[test]
fn two_refusals_at_once() {
    let text = ATTACHED
        .replace("account_id = \"acct-1\"\n", "")
        .replace("hst-21fe31dfa154a261626bf854046fd227", "host-1");
    let refusals = refusals(&text);
    let keys: Vec<&str> = refusals.iter().map(|r| r.key.as_str()).collect();
    assert_eq!(keys, ["host_id", "account_id"], "{refusals:?}");
}

#[test]
fn a_file_that_is_not_toml() {
    let refusals = refusals("format = \n");
    assert_eq!(refusals.len(), 1, "{refusals:?}");
}

#[test]
fn a_value_of_another_type() {
    let text = ATTACHED.replace("account_id = \"acct-1\"", "account_id = 1");
    let refusals = refusals(&text);
    assert_eq!(refusals.len(), 1, "{refusals:?}");
    assert_eq!(refusals[0].key, "account_id");
}

#[test]
fn a_tools_ask_read() {
    let text = format!("{ATTACHED}\n[workspaces]\nvscode = true\n");
    let attachment = read(&text);
    assert_eq!(attachment.drives.len(), 1);
    let workspaces = attachment.tools["workspaces"].as_table().unwrap();
    assert_eq!(workspaces["vscode"].as_bool(), Some(true));
    assert_eq!(attachment.tools.len(), 1);
}

/// The attachment of the host `hst-21fe…`, its account `acct-1`, the cloud
/// `https://cloud.example` and the drives `atlas` and `boreas`.
pub(crate) fn attached() -> Attachment {
    Attachment {
        host_id: "hst-21fe31dfa154a261626bf854046fd227".into(),
        account_id: "acct-1".into(),
        cloud_origin: Origin::of_address("https://cloud.example").unwrap(),
        drives: vec![
            Drive {
                id: "7c9e6679-7425-40de-944b-e07fc1f90ae7".into(),
                name: Some("atlas".into()),
                stores: Vec::new(),
            },
            Drive {
                id: "16fd2706-8baf-433b-82eb-8c7fada847da".into(),
                name: Some("boreas".into()),
                stores: Vec::new(),
            },
        ],
        tools: toml::Table::new(),
    }
}

/// The lines of a file that are not blank.
fn lines(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .collect()
}

#[test]
fn the_file_of_an_attached_host() {
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("host.toml");
    write_attachment(&path, &attached()).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(
        lines(&text),
        [
            "# Written by the host's attach: attach again to change it.",
            "format = \"weir-attachment/1\"",
            "host_id = \"hst-21fe31dfa154a261626bf854046fd227\"",
            "account_id = \"acct-1\"",
            "cloud_origin = \"https://cloud.example\"",
            "[[drives]]",
            "id = \"7c9e6679-7425-40de-944b-e07fc1f90ae7\"",
            "name = \"atlas\"",
            "stores = []",
            "[[drives]]",
            "id = \"16fd2706-8baf-433b-82eb-8c7fada847da\"",
            "name = \"boreas\"",
            "stores = []",
        ],
        "{text}"
    );
}

#[test]
fn a_drive_written_with_no_name() {
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("host.toml");
    let mut attachment = attached();
    attachment.drives.truncate(1);
    attachment.drives[0].name = None;
    write_attachment(&path, &attachment).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    let drive: Vec<&str> = lines(&text)
        .into_iter()
        .skip_while(|line| *line != "[[drives]]")
        .collect();
    assert_eq!(
        drive,
        [
            "[[drives]]",
            "id = \"7c9e6679-7425-40de-944b-e07fc1f90ae7\"",
            "stores = []",
        ],
        "{text}"
    );
}

#[test]
fn a_file_weir_wrote() {
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("host.toml");
    write_attachment(&path, &attached()).unwrap();
    assert_eq!(read_attachment(&path).unwrap(), Some(attached()));
    let mut none = attached();
    none.drives.clear();
    write_attachment(&path, &none).unwrap();
    assert_eq!(read_attachment(&path).unwrap(), Some(none));
}

#[test]
fn a_file_a_person_wrote() {
    let scratch = tempfile::tempdir().unwrap();
    let theirs = ATTACHED.replacen("# Written by the host's attach", "# Mine", 1);
    let path = host_toml(scratch.path(), &theirs);
    match write_attachment(&path, &attached()) {
        Err(error @ AttachmentError::NotTheAttachs { .. }) => {
            assert!(error.to_string().contains(&path.display().to_string()));
        }
        other => panic!("written over a person's file: {other:?}"),
    }
    assert_eq!(std::fs::read_to_string(&path).unwrap(), theirs);
}

#[test]
fn a_file_the_attach_wrote() {
    let scratch = tempfile::tempdir().unwrap();
    let path = host_toml(scratch.path(), ATTACHED);
    write_attachment(&path, &attached()).unwrap();
    assert_eq!(read_attachment(&path).unwrap(), Some(attached()));
}

#[test]
fn the_check_before_an_attach() {
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("host.toml");
    assert!(can_write_attachment(&path).is_ok());
    assert!(!path.exists(), "the check wrote a file");
    let theirs = "format = \"weir-attachment/1\"\n";
    host_toml(scratch.path(), theirs);
    match can_write_attachment(&path) {
        Err(error @ AttachmentError::NotTheAttachs { .. }) => {
            assert!(error.to_string().contains(&path.display().to_string()));
        }
        other => panic!("a person's file is the attach's: {other:?}"),
    }
    assert_eq!(std::fs::read_to_string(&path).unwrap(), theirs);
    host_toml(scratch.path(), ATTACHED);
    assert!(can_write_attachment(&path).is_ok());
}

#[test]
fn the_folder_after_a_write() {
    let scratch = tempfile::tempdir().unwrap();
    write_attachment(&scratch.path().join("host.toml"), &attached()).unwrap();
    let names: Vec<String> = std::fs::read_dir(scratch.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["host.toml"]);
    let theirs = scratch.path().join("theirs");
    std::fs::create_dir(&theirs).unwrap();
    std::fs::write(theirs.join("host.toml"), "# Mine\n").unwrap();
    assert!(write_attachment(&theirs.join("host.toml"), &attached()).is_err());
    let names: Vec<String> = std::fs::read_dir(&theirs)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["host.toml"], "a refused write left a file");
}

#[test]
fn a_tools_ask_written_again() {
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("host.toml");
    let mut attachment = attached();
    let mut workspaces = toml::Table::new();
    workspaces.insert("vscode".into(), toml::Value::Boolean(true));
    attachment
        .tools
        .insert("workspaces".into(), toml::Value::Table(workspaces));
    write_attachment(&path, &attachment).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    let lines = lines(&text);
    let at = lines
        .iter()
        .position(|line| *line == "[workspaces]")
        .unwrap();
    assert_eq!(lines[at + 1], "vscode = true", "{text}");
    let last_drive = lines
        .iter()
        .rposition(|line| *line == "[[drives]]")
        .unwrap();
    assert!(
        at > last_drive,
        "the tool's ask is not after weir's keys: {text}"
    );
    assert_eq!(read_attachment(&path).unwrap(), Some(attachment));
}

#[test]
fn stores_written_with_a_drive() {
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("host.toml");
    let mut attachment = attached();
    attachment.drives.truncate(1);
    attachment.drives[0].stores = vec!["notes".into(), "files".into()];
    write_attachment(&path, &attachment).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    let drive: Vec<&str> = lines(&text)
        .into_iter()
        .skip_while(|line| *line != "[[drives]]")
        .collect();
    assert_eq!(
        drive,
        [
            "[[drives]]",
            "id = \"7c9e6679-7425-40de-944b-e07fc1f90ae7\"",
            "name = \"atlas\"",
            "stores = [\"notes\", \"files\"]",
        ],
        "{text}"
    );
    assert_eq!(read_attachment(&path).unwrap(), Some(attachment));
}

#[test]
fn stores_that_are_not_an_array_of_text() {
    for stores in ["\"notes\"", "[\"notes\", 1]"] {
        let text = format!("{ATTACHED}stores = {stores}\n");
        let refusals = refusals(&text);
        let keys: Vec<&str> = refusals.iter().map(|r| r.key.as_str()).collect();
        assert_eq!(keys, ["drives[0].stores"], "{refusals:?}");
    }
}

/// Each drive of "A drive holds the stores that its table lists", read
/// from a `host.toml`: the stores its drive gives, the stores it reads as,
/// and the stores it holds of `notes` and `files`.
#[test]
fn stores_a_drive_holds() {
    let cases: [(&str, &[&str], &[&str]); 3] = [
        ("stores = [\"notes\"]\n", &["notes"], &["notes"]),
        ("", &[], &[]),
        ("stores = []\n", &[], &[]),
    ];
    for (stores, read_as, held) in cases {
        let attachment = read(&format!("{ATTACHED}{stores}"));
        let drive = &attachment.drives[0];
        assert_eq!(drive.stores, read_as, "{stores}");
        let holds: Vec<&str> = ["notes", "files"]
            .into_iter()
            .filter(|store| drive.holds(store))
            .collect();
        assert_eq!(holds, held, "{stores}");
    }
}

/// A file of `acct-1` whose drive `d1` lists `ledger` and `notes` syncs
/// `notes` of `d1` and the ledger's copy of `acct-1` alone
/// (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
#[test]
fn syncs_the_ledgers_copy_of_its_account() {
    let text = ATTACHED.replace(
        "id = \"7c9e6679-7425-40de-944b-e07fc1f90ae7\"\nname = \"atlas\"\n",
        "id = \"d1\"\nstores = [\"ledger\", \"notes\"]\n",
    );
    let attachment = read(&text);
    assert_eq!(LEDGER, "ledger");
    assert!(attachment.syncs("notes", "d1"));
    assert!(attachment.syncs(LEDGER, "acct-1"));
    assert!(!attachment.syncs(LEDGER, "d1"));
    assert!(!attachment.syncs(LEDGER, "acct-2"));
}
