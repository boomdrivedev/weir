//! The example host's bank: each capture's raw files and the whole text of
//! a cut excerpt, byte for byte, in a folder of the key's own
//! (raw-material-is-banked-whole-before-its-capture,
//! the-excerpt-cut-is-one-function).
//! weir's own tests take this module in, so its tests run with the
//! command's.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::rc::Rc;

use weir_capture::{content_hash, Bank, Key, RawFile, Refusal};

/// What a capture's raw files were, by its key, as the bank was handed
/// them.
pub(crate) type Banked = Rc<RefCell<BTreeMap<String, Vec<RawFile>>>>;

/// The bank: each capture's material under `<root>/<the key's sha256>/`.
/// Keys nest, as `a` and `a/b` do, and their hashes do not: no key's
/// folder lies in another's, so a discard deletes the material of its own
/// key alone (the-example-host-banks-each-key-where-no-other-keys-bank-lies).
pub(crate) struct FolderBank {
    root: PathBuf,
    banked: Banked,
}

impl FolderBank {
    /// The bank under `root`, noting in `banked` what it was handed.
    pub(crate) fn new(root: PathBuf, banked: Banked) -> FolderBank {
        FolderBank { root, banked }
    }

    /// The folder `key`'s material is banked in, named by the key's hash.
    fn folder(&self, key: &Key) -> PathBuf {
        self.root.join(content_hash(key.as_str().as_bytes()))
    }
}

impl Bank for FolderBank {
    fn bank(
        &mut self,
        key: &Key,
        files: &[RawFile],
        whole_excerpt: Option<&str>,
    ) -> Result<String, Refusal> {
        let dir = self.folder(key);
        let fail = |error: io::Error| Refusal(format!("{}: {error}", dir.display()));
        for file in files {
            let path = dir.join("raw").join(&file.path);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(fail)?;
            }
            fs::write(&path, &file.bytes).map_err(fail)?;
        }
        if let Some(text) = whole_excerpt {
            fs::create_dir_all(&dir).map_err(fail)?;
            fs::write(dir.join("excerpt.txt"), text).map_err(fail)?;
        }
        self.banked
            .borrow_mut()
            .insert(key.to_string(), files.to_vec());
        Ok(dir.to_string_lossy().into_owned())
    }

    fn discard(&mut self, key: &Key) {
        let _ = fs::remove_dir_all(self.folder(key));
        self.banked.borrow_mut().remove(key.as_str());
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    fn key(text: &str) -> Key {
        Key::parse(text).expect("a key")
    }

    fn raw(text: &str) -> Vec<RawFile> {
        vec![RawFile {
            path: "notes.txt".to_string(),
            bytes: text.as_bytes().to_vec(),
        }]
    }

    #[test]
    fn a_discard_beside_a_nested_key_keeps_its_bank() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let mut bank = FolderBank::new(root.path().to_path_buf(), Banked::default());
        let nested = bank
            .bank(&key("a/b"), &raw("the nested key's"), None)
            .expect("the nested key is banked");
        let outer = bank
            .bank(
                &key("a"),
                &raw("the outer key's"),
                Some("its whole excerpt"),
            )
            .expect("the outer key is banked");
        assert!(
            !Path::new(&nested).starts_with(&outer) && !Path::new(&outer).starts_with(&nested),
            "{outer} and {nested} lie one in the other"
        );
        // The outer key's write fails, and its bank is let go.
        bank.discard(&key("a"));
        assert!(!Path::new(&outer).exists(), "{outer} is kept");
        assert_eq!(
            fs::read(Path::new(&nested).join("raw/notes.txt")).expect("the nested key's bank"),
            b"the nested key's"
        );
        assert!(bank.banked.borrow().contains_key("a/b"));
    }
}
