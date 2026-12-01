//! `host.toml`, read and written at the path its caller gives
//! (host-attachment).

use std::path::Path;

use crate::{read_attachment, Attachment, AttachmentError, Refusal};

/// The file of an attached host, as the attach writes it.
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

/// The refusals of the file `text`, which must be refused, each naming
/// the file.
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

/// The attachment of the file `text`, which must be read.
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
