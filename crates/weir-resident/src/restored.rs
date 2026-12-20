//! A store's history judged against the head that the host's copy of the
//! ledger holds for it, before the store syncs or takes a commit
//! (a-restored-history-syncs-only-once-the-ledgers-head-extends-it,
//! each-store-writes-its-signed-head-into-the-ledger).
//!
//! The judge is one pure function over the store's history, as the tree's
//! crate reads its events, the ledger's head, and the ledger heads that
//! the store's loss entries name. It lets the store stand where an entry
//! names the ledger's head, or where the history holds the head's size
//! and its events give the head's root at that size; it refuses the store
//! where the history holds the head's size and its events give another
//! root, naming that root; and otherwise it answers that the store is
//! behind, with the history's own head as the restored head. It computes
//! each root with the tree's crate, `weir_tree`, and never with a tree of
//! its own (a-capability-is-built-once-in-the-context-responsible-for-it,
//! a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments).

use std::collections::BTreeMap;

use weir_tree::{chain_of, Document, Event, TreeHash};

use crate::ledger_head::HeadAt;

/// How the judge of a store's history against the ledger's head came out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Judged {
    /// A loss entry names the ledger's head, or the history's events give
    /// the head's root at its size: the store opens and syncs as it is.
    Stands,
    /// The history holds the head's size, and its events give `root` at
    /// that size, which is not the head's: the store is refused.
    Refused {
        /// The root that the history's events give at the head's size.
        root: TreeHash,
    },
    /// The history holds fewer events than the head's size: the store is
    /// behind, at `restored`, the history's own head.
    Behind {
        /// The history's own head: its size and the root over it.
        restored: HeadAt,
    },
}

/// The judge of the store's `history`, its events in the log's order,
/// against the ledger's head `ledger`, where the store's loss entries name
/// the heads `recorded`.
pub(crate) fn judged(history: &[Event], ledger: HeadAt, recorded: &[HeadAt]) -> Judged {
    if recorded.contains(&ledger) {
        return Judged::Stands;
    }
    let roots = roots_of(history);
    match roots.get(&ledger.size) {
        Some(root) if *root == ledger.root => Judged::Stands,
        Some(root) => Judged::Refused { root: *root },
        None => Judged::Behind {
            restored: head_of(&roots),
        },
    }
}

/// The head of `history`: the number of its events that their chain
/// gives, and the root of the tree over them, through the tree's crate.
pub(crate) fn head(history: &[Event]) -> HeadAt {
    head_of(&roots_of(history))
}

/// The head of the events whose roots are `roots`: the largest size that
/// their chain gives, with its root. A log whose chain gives no root,
/// which no store's log is, has the empty tree's head.
fn head_of(roots: &BTreeMap<u64, TreeHash>) -> HeadAt {
    match roots.last_key_value() {
        Some((size, root)) => HeadAt {
            size: *size,
            root: *root,
        },
        None => HeadAt {
            size: 0,
            root: roots_of(&[])[&0],
        },
    }
}

/// The root of the tree over the first n of `events` at each size n that
/// their chain gives, through the tree's crate.
pub(crate) fn roots_of(events: &[Event]) -> BTreeMap<u64, TreeHash> {
    let document = Document {
        store: String::new(),
        class: String::new(),
        events: events.to_vec(),
        heads: Vec::new(),
        before: Vec::new(),
        consistency: Vec::new(),
        included: Vec::new(),
    };
    chain_of(&document).roots
}
