//! The crate's unit tests. Each test reads and writes in a scratch folder,
//! keeps keys in an in-memory store or through a script that stands in for the
//! store's program, or serves the Worker's calls on 127.0.0.1 within the test,
//! and reaches no other network
//! (logic-is-tested-as-units-and-few-tests-run-the-binary). The tests of
//! `keychain::real` alone ask a real key store, and the task `test-keychain`
//! alone runs them.

use std::collections::BTreeMap;
use std::sync::Mutex;

use weir_drive_id::DriveIdKey;

use crate::{IdKeyName, IdKeyStore, KeyError};

#[cfg(unix)]
mod answer;
mod attach;
mod attach_code;
#[cfg(unix)]
mod attach_machine;
mod attachment;
mod bodies;
mod calls;
mod copy;
mod downloads;
mod drives;
mod folder;
mod follows;
mod head_key;
mod host_facts;
mod id_key;
#[cfg(unix)]
mod joins;
mod key;
mod keychain;
mod limit;
#[cfg(unix)]
mod make;
mod names;
mod origin;
mod policy;
mod refusals;
mod registry_statement;
mod relay_offer;
mod resolve;
mod retry;
mod runs;
mod schema;
mod secret;
#[cfg(unix)]
mod sign_in;
mod sign_in_calls;
mod snapshot;
mod socket;
mod sources;
mod statement;
#[cfg(unix)]
mod systemd;
mod tokens;
mod uploads;
mod worker;

/// An in-memory store of drives' id keys, keyed by each name's service and
/// account, which records each ask as `<ask> <drive id>`, and which can be
/// told to give another key back on every read. Its keys and asks are
/// behind a `Mutex`, as a store is `Send` and `Sync`.
#[derive(Default)]
pub(crate) struct MemoryIdKeys {
    keys: Mutex<BTreeMap<(String, String), DriveIdKey>>,
    asks: Mutex<Vec<String>>,
    another: Option<DriveIdKey>,
}

impl MemoryIdKeys {
    /// A store that keeps each key without error and gives `another` back
    /// on every read.
    pub(crate) fn giving_back(another: DriveIdKey) -> MemoryIdKeys {
        MemoryIdKeys {
            another: Some(another),
            ..MemoryIdKeys::default()
        }
    }

    /// Each ask, in turn.
    pub(crate) fn asks(&self) -> Vec<String> {
        self.asks.lock().unwrap().clone()
    }

    /// The key kept under `name`, asked of no one.
    pub(crate) fn kept(&self, name: &IdKeyName) -> Option<DriveIdKey> {
        self.keys.lock().unwrap().get(&Self::key(name)).cloned()
    }

    /// The number of keys kept.
    pub(crate) fn count(&self) -> usize {
        self.keys.lock().unwrap().len()
    }

    fn key(name: &IdKeyName) -> (String, String) {
        (name.service(), name.account().to_string())
    }

    fn ask(&self, ask: &str, name: &IdKeyName) {
        self.asks
            .lock()
            .unwrap()
            .push(format!("{ask} {}", name.drive()));
    }
}

impl IdKeyStore for MemoryIdKeys {
    fn keep_id_key(&self, name: &IdKeyName, key: &DriveIdKey) -> Result<(), KeyError> {
        self.ask("keep", name);
        self.keys
            .lock()
            .unwrap()
            .insert(Self::key(name), key.clone());
        Ok(())
    }

    fn read_id_key(&self, name: &IdKeyName) -> Result<Option<DriveIdKey>, KeyError> {
        self.ask("read", name);
        if let Some(another) = &self.another {
            return Ok(Some(another.clone()));
        }
        Ok(self.kept(name))
    }

    fn delete_id_key(&self, name: &IdKeyName) -> Result<bool, KeyError> {
        self.ask("delete", name);
        Ok(self.keys.lock().unwrap().remove(&Self::key(name)).is_some())
    }
}
