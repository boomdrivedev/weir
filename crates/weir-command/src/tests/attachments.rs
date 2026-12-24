//! `weir attachments copy`, over scratch folders and stores in memory: no
//! test reaches a credential store or the folder of this host
//! (a-hosts-attachment-lies-in-flumes-configuration-folder).

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Mutex;

use weir_attach::{
    write_attachment, Attachment, HostFolder, HostKey, IdKeyName, IdKeyStore, KeyError, KeyName,
    KeyStore, Origin,
};
use weir_bounded::Halt;
use weir_drive_id::DriveIdKey;

use super::common::weir;
use crate::attachments::{copy_through, folder_given};
use crate::Exit;

/// A store of host keys in memory, each by its name's account.
#[derive(Default)]
struct Keys(Mutex<BTreeMap<String, HostKey>>);

impl KeyStore for Keys {
    fn keep(&self, name: &KeyName, key: &HostKey) -> Result<(), KeyError> {
        let account = name.account().to_string();
        self.0.lock().unwrap().insert(account, key.clone());
        Ok(())
    }

    fn read<'a>(
        &'a self,
        name: &'a KeyName,
        _: &'a Halt,
    ) -> Pin<Box<dyn Future<Output = Result<Option<HostKey>, KeyError>> + Send + 'a>> {
        let key = self.0.lock().unwrap().get(name.account()).cloned();
        Box::pin(std::future::ready(Ok(key)))
    }
}

/// A store that holds no drive's id key, since the tests' folders list no
/// drive of the host's own.
struct NoIdKeys;

impl IdKeyStore for NoIdKeys {
    fn keep_id_key(&self, _: &IdKeyName, _: &DriveIdKey) -> Result<(), KeyError> {
        unreachable!("no drive of the host's own is listed")
    }

    fn read_id_key(&self, _: &IdKeyName) -> Result<Option<DriveIdKey>, KeyError> {
        Ok(None)
    }

    fn delete_id_key(&self, _: &IdKeyName) -> Result<bool, KeyError> {
        Ok(false)
    }
}

/// The copy of a scratch folder that holds the files of `acct-1` and
/// `acct-2`, with the key of each account of `kept`: the exit, standard
/// output, standard error, and the two folders.
struct Ran {
    exit: Exit,
    out: String,
    err: String,
    from: HostFolder,
    to: HostFolder,
    _scratch: tempfile::TempDir,
}

fn ran(kept: &[&str]) -> Ran {
    let scratch = tempfile::tempdir().unwrap();
    let at = |name| HostFolder::at(&scratch.path().join(name)).unwrap();
    let (from, to, keys) = (at("other"), at("weir"), Keys::default());
    for account in ["acct-1", "acct-2"] {
        let path = from.account(account).unwrap();
        let key = HostKey::make().unwrap();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let attachment = Attachment {
            host_id: key.id(),
            account_id: account.into(),
            cloud_origin: Origin::read("https://cloud.example").unwrap(),
            drives: Vec::new(),
            tools: Default::default(),
        };
        write_attachment(&path, &attachment).unwrap();
        if kept.contains(&account) {
            keys.keep(&KeyName::of(&path).unwrap(), &key).unwrap();
        }
    }
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let exit = weir_resident::tasks::runtime(1)
        .unwrap()
        .block_on(copy_through(
            &from, &to, &keys, &NoIdKeys, &mut out, &mut err,
        ));
    Ran {
        exit,
        out: String::from_utf8(out).unwrap(),
        err: String::from_utf8(err).unwrap(),
        from,
        to,
        _scratch: scratch,
    }
}

/// The path of the file of `account` in `folder`, as the command prints it.
fn file(folder: &HostFolder, account: &str) -> String {
    folder.account(account).unwrap().display().to_string()
}

#[test]
fn a_hosts_attachments_copied_by_the_command() {
    let ran = ran(&["acct-1", "acct-2"]);
    let lines: Vec<&str> = ran.out.lines().collect();
    assert_eq!(lines.len(), 2, "{lines:?}");
    for (line, account) in lines.into_iter().zip(["acct-1", "acct-2"]) {
        let copied = format!("{}: copied", file(&ran.to, account));
        assert!(line.starts_with(&copied), "{line}");
        assert!(ran.to.account(account).unwrap().exists());
    }
    assert_eq!((ran.exit, ran.err.as_str()), (Exit::Done, ""));
}

#[test]
fn one_file_not_copied() {
    let ran = ran(&["acct-2"]);
    let lines: Vec<&str> = ran.out.lines().collect();
    let [one, two] = lines[..] else {
        panic!("{lines:?}");
    };
    let not_copied = format!("{}: not copied: ", file(&ran.from, "acct-1"));
    assert!(one.starts_with(&not_copied), "{one}");
    assert!(one.contains("keeps no host's key"), "{one}");
    assert!(two.starts_with(&format!("{}: copied", file(&ran.to, "acct-2"))));
    assert!(!ran.to.account("acct-1").unwrap().exists());
    assert!(ran.to.account("acct-2").unwrap().exists());
    assert_eq!(ran.exit, Exit::Failed);
}

/// Each is refused before the command reads its environment, so the test
/// reaches nothing of this host.
#[test]
fn a_usage_error() {
    let usages: [&[&str]; 5] = [
        &[],
        &["--from"],
        &["--from", "accounts"],
        &["--from", "/x", "--from", "/x"],
        &["--from", "/x", "more"],
    ];
    for usage in usages {
        assert_eq!(folder_given(usage), None, "{usage:?}");
    }
    for usage in &usages[..3] {
        let output = weir(&[&["attachments", "copy"], *usage].concat());
        assert_eq!(output.status.code(), Some(2), "{usage:?}");
        assert!(output.stdout.is_empty());
        let words = String::from_utf8(output.stderr).unwrap();
        assert!(
            words.contains("weir attachments copy --from <folder>"),
            "{words}"
        );
    }
}
