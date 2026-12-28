//! The copy of another folder's `host.toml` files with their keys
//! (a-hosts-attachment-lies-in-flumes-configuration-folder,
//! a-hosts-key-is-kept-under-the-path-of-its-host-toml,
//! weir-attach-reads-back-each-secret-it-keeps).

use std::path::PathBuf;

use weir_bounded::Halt;
use weir_drive_id::DriveIdKey;

use super::key::MemoryStore;
use super::MemoryIdKeys;
use crate::{
    copy_attachments, join_proofs, make_drive, write_attachment, Attachment, CopyEnd, CopyRefused,
    FileCopy, HostFolder, HostKey, IdKeyName, IdKeyStore, KeyError, KeyName, KeyStore, NotCopied,
    Origin,
};

/// Another folder and the host's own, in a scratch folder, with their
/// stores in memory.
struct Two {
    _scratch: tempfile::TempDir,
    from: HostFolder,
    to: HostFolder,
    keys: MemoryStore,
    id_keys: MemoryIdKeys,
}

impl Two {
    /// Two folders, neither there yet.
    fn new() -> Two {
        let scratch = tempfile::tempdir().unwrap();
        let at = |name| HostFolder::at(&scratch.path().join(name)).unwrap();
        Two {
            from: at("other"),
            to: at("weir"),
            keys: MemoryStore::default(),
            id_keys: MemoryIdKeys::default(),
            _scratch: scratch,
        }
    }

    /// Writes the file of `account` in the other folder, its key kept where
    /// `kept` says so, and gives the key.
    fn attached(&self, account: &str, kept: bool) -> HostKey {
        let path = self.from.account(account).unwrap();
        let key = HostKey::make().unwrap();
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let attachment = Attachment {
            host_id: key.id(),
            account_id: account.into(),
            cloud_origin: Origin::read("https://cloud.example").unwrap(),
            drives: Vec::new(),
            tools: toml::Table::new(),
        };
        write_attachment(&path, &attachment).unwrap();
        // A line of the person's own, which only a copy of the bytes keeps.
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::write(&path, format!("{text}# By hand.\n")).unwrap();
        if kept {
            self.keys.keep(&KeyName::of(&path).unwrap(), &key).unwrap();
        }
        key
    }

    /// Copies the other folder into the host's own.
    async fn copy(&self) -> Result<Vec<FileCopy>, CopyRefused> {
        let halt = Halt::default();
        copy_attachments(&self.from, &self.to, &self.keys, &self.id_keys, &halt).await
    }

    /// The key kept for the file of `account` in `folder`.
    async fn key(&self, folder: &HostFolder, account: &str) -> Option<HostKey> {
        let name = KeyName::of(&folder.account(account).unwrap()).unwrap();
        self.keys.read(&name, &Halt::default()).await.unwrap()
    }
}

/// The bytes of the file of `account` in `folder`, or none.
fn bytes(folder: &HostFolder, account: &str) -> Option<Vec<u8>> {
    std::fs::read(folder.account(account).unwrap()).ok()
}

/// The path that each file was copied to.
fn copied(copies: &[FileCopy]) -> Vec<PathBuf> {
    copies
        .iter()
        .map(|copy| match &copy.end {
            CopyEnd::Copied(to) => to.clone(),
            end => panic!("{end:?}"),
        })
        .collect()
}

#[tokio::test]
async fn an_attached_host_copied() {
    let two = Two::new();
    let accounts = ["acct-1", "acct-2"];
    let keys = accounts.map(|account| two.attached(account, true));
    let before = accounts.map(|account| bytes(&two.from, account));
    let copies = two.copy().await.unwrap();
    assert_eq!(
        copied(&copies),
        accounts.map(|account| two.to.account(account).unwrap())
    );
    for ((account, key), before) in accounts.into_iter().zip(keys).zip(before) {
        assert!(before.is_some());
        for folder in [&two.from, &two.to] {
            assert_eq!(bytes(folder, account), before);
            assert_eq!(two.key(folder, account).await.as_ref(), Some(&key));
        }
    }
    assert!(!two.to.own().exists());
}

#[tokio::test]
async fn a_hosts_own_drives_copied() {
    let two = Two::new();
    std::fs::create_dir_all(two.from.path()).unwrap();
    let drive = make_drive(two.from.path(), "work", &[], &two.id_keys).unwrap();
    let proofs = |folder: &HostFolder| join_proofs(folder.path(), "acct-1", &two.id_keys).unwrap();
    let signed = proofs(&two.from);
    let copies = two.copy().await.unwrap();
    assert_eq!(copied(&copies), [two.to.own()]);
    assert_eq!(
        std::fs::read(two.to.own()).unwrap(),
        std::fs::read(two.from.own()).unwrap()
    );
    assert_eq!(signed[0].drive, drive.id);
    assert!(signed[0].join.is_ok());
    assert_eq!(proofs(&two.to), signed);
    assert_eq!(proofs(&two.from), signed);
}

#[tokio::test]
async fn a_copy_run_twice() {
    let two = Two::new();
    let key = two.attached("acct-1", true);
    two.copy().await.unwrap();
    let path = two.to.account("acct-1").unwrap();
    std::fs::write(&path, "changed").unwrap();
    let again = two.copy().await.unwrap();
    assert!(
        matches!(&again[..], [FileCopy { end: CopyEnd::Standing(at), .. }] if *at == path),
        "{again:?}"
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "changed");
    assert_eq!(two.key(&two.to, "acct-1").await, Some(key));
}

#[tokio::test]
async fn an_account_whose_key_is_not_there() {
    let two = Two::new();
    two.attached("acct-1", false);
    let key = two.attached("acct-2", true);
    let copies = two.copy().await.unwrap();
    let [one, second] = &copies[..] else {
        panic!("{copies:?}");
    };
    let from = two.from.account("acct-1").unwrap();
    assert!(
        matches!(&one.end, CopyEnd::NotCopied(NotCopied::Key(KeyError::NoneKept(path))) if *path == from),
        "{one:?}"
    );
    assert!(one.to_string().contains(&from.display().to_string()));
    assert!(!two.to.account("acct-1").unwrap().exists());
    assert!(matches!(second.end, CopyEnd::Copied(_)), "{second:?}");
    assert_eq!(two.key(&two.to, "acct-2").await, Some(key));
}

#[tokio::test]
async fn another_folder_that_is_not_there() {
    let mut two = Two::new();
    let refused = two.copy().await.unwrap_err();
    let named = |refused: &CopyRefused, folder: &HostFolder| {
        let words = refused.to_string();
        assert!(words.contains(&folder.path().display().to_string()));
    };
    assert!(matches!(refused, CopyRefused::NoFolder(_)), "{refused:?}");
    named(&refused, &two.from);
    assert!(!two.to.path().exists());
    two.attached("acct-1", true);
    two.to = two.from.clone();
    let before = bytes(&two.from, "acct-1");
    let refused = two.copy().await.unwrap_err();
    assert!(matches!(refused, CopyRefused::SameFolder(_)), "{refused:?}");
    named(&refused, &two.from);
    assert_eq!(bytes(&two.from, "acct-1"), before);
}

/// A store of id keys that keeps none, and says nothing of it.
struct Forgetting<'a>(&'a MemoryIdKeys);

impl IdKeyStore for Forgetting<'_> {
    fn keep_id_key(&self, _: &IdKeyName, _: &DriveIdKey) -> Result<(), KeyError> {
        Ok(())
    }

    fn read_id_key(&self, name: &IdKeyName) -> Result<Option<DriveIdKey>, KeyError> {
        self.0.read_id_key(name)
    }

    fn delete_id_key(&self, name: &IdKeyName) -> Result<bool, KeyError> {
        self.0.delete_id_key(name)
    }
}

/// The faults of a file that the scenarios leave out: an id key that does
/// not read back, a file that does not read, and a key of another host. No
/// file is written.
#[tokio::test]
async fn the_other_faults_of_a_file() {
    let two = Two::new();
    std::fs::create_dir_all(two.from.path()).unwrap();
    let drive = make_drive(two.from.path(), "work", &[], &two.id_keys).unwrap();
    two.attached("acct-1", true);
    std::fs::write(two.from.account("acct-1").unwrap(), "format = 1\n").unwrap();
    two.attached("acct-2", false);
    let name = KeyName::of(&two.from.account("acct-2").unwrap()).unwrap();
    two.keys.keep(&name, &HostKey::make().unwrap()).unwrap();
    let id_keys = Forgetting(&two.id_keys);
    let copies = copy_attachments(&two.from, &two.to, &two.keys, &id_keys, &Halt::default())
        .await
        .unwrap();
    let ends: Vec<&CopyEnd> = copies.iter().map(|copy| &copy.end).collect();
    assert!(
        matches!(
            &ends[..],
            [
                CopyEnd::NotCopied(NotCopied::IdKeyNotGivenBack(id)),
                CopyEnd::NotCopied(NotCopied::File(_)),
                CopyEnd::NotCopied(NotCopied::Key(KeyError::AnotherHost { .. })),
            ] if *id == drive.id
        ),
        "{ends:?}"
    );
    assert!(!two.to.own().exists());
    assert_eq!(bytes(&two.to, "acct-1"), None);
    assert_eq!(bytes(&two.to, "acct-2"), None);
    for copy in &copies {
        assert_eq!(copy.to_string().lines().count(), 1, "{copy}");
    }
}
