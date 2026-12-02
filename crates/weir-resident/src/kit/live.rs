//! The kits that are live in the test's process, each with its state
//! folder and its stop commands, from the kit's start until its end has
//! run. cargo's harness runs tests on several threads of one process, so a
//! watch that ends the process closes the list, so that a kit that starts
//! then waits for the process's end, and ends each kit on the list first,
//! as the kit's `Drop` ends one.

use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::LIMIT;
use crate::children::{self, Call, Direct};

/// The live kits of the process.
static LIST: Mutex<List> = Mutex::new(List {
    closed: false,
    kits: BTreeMap::new(),
});

/// The number of the next kit listed.
static NEXT: AtomicU64 = AtomicU64::new(0);

/// The live kits, by the number each was listed under, and whether the
/// list is closed, as it is once the process ends.
struct List {
    closed: bool,
    kits: BTreeMap<u64, Arc<Live>>,
}

/// The list, though a thread panicked holding it.
fn list() -> MutexGuard<'static, List> {
    LIST.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the end of a kit with no runtime needs: its state folder and each
/// of its stop commands that has not run.
pub(crate) struct Live {
    folder: PathBuf,
    stops: Mutex<VecDeque<Call>>,
}

impl Live {
    /// The kit's state folder.
    pub(crate) fn folder(&self) -> &Path {
        &self.folder
    }

    /// Keeps `stop`, a server's stop command, after each kept before it.
    pub(crate) fn keep(&self, stop: Call) {
        self.stops().push_back(stop);
    }

    /// The first stop command that has not run, taken from the kit, so
    /// that no other end runs it again.
    pub(crate) fn next(&self) -> Option<Call> {
        self.stops().pop_front()
    }

    /// The stop commands kept, though a thread panicked holding them.
    fn stops(&self) -> MutexGuard<'_, VecDeque<Call>> {
        self.stops.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Runs each stop command that has not run through [`Direct`], each to
    /// its limit, else [`LIMIT`].
    pub(crate) fn stop_each(&self) {
        let Ok(direct) = Direct::new(&self.folder) else {
            return;
        };
        while let Some(stop) = self.next() {
            let limit = stop.limit().unwrap_or(LIMIT);
            let _ = direct.output(stop.with_limit(limit));
        }
    }

    /// Kills each group that the kit's records name.
    pub(crate) fn kill_each(&self) {
        let records = self.folder.join(children::record::FOLDER);
        for (pid, _) in children::records(&records) {
            children::kill_recorded(pid);
        }
    }
}

/// A kit's place on the list, which it leaves at its drop.
pub(crate) struct Listed {
    number: u64,
    live: Arc<Live>,
}

impl Listed {
    /// Lists the kit whose state folder is `folder`. Where the list is
    /// closed, as the process ends, the kit removes its folder and waits
    /// for the process's end, so that it starts nothing.
    pub(crate) fn list(folder: PathBuf) -> Listed {
        let number = NEXT.fetch_add(1, Ordering::Relaxed);
        let live = Arc::new(Live {
            folder,
            stops: Mutex::default(),
        });
        let mut list = list();
        if list.closed {
            drop(list);
            let _ = std::fs::remove_dir_all(&live.folder);
            loop {
                std::thread::park();
            }
        }
        list.kits.insert(number, live.clone());
        Listed { number, live }
    }

    /// The kit, as the list holds it.
    pub(crate) fn live(&self) -> Arc<Live> {
        self.live.clone()
    }
}

impl Drop for Listed {
    fn drop(&mut self) {
        list().kits.remove(&self.number);
    }
}

/// Closes the list, so that a kit that starts now waits for the process's
/// end, and ends each kit on it as the kit's `Drop` ends one, with no
/// runtime: each stop command that has not run runs, kit after kit; then,
/// once every stop command has run, each recorded group is killed and the
/// kit's folder goes, kit after kit, just before the process ends.
pub(crate) fn end_each() {
    let live: Vec<Arc<Live>> = {
        let mut list = list();
        list.closed = true;
        list.kits.values().cloned().collect()
    };
    for kit in &live {
        kit.stop_each();
    }
    for kit in &live {
        kit.kill_each();
        let _ = std::fs::remove_dir_all(&kit.folder);
    }
}
