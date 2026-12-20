//! A host's take of its account ledger's signed head
//! (a-host-takes-a-ledger-head-only-when-it-extends-the-last-it-took,
//! a-hosts-snapshot-ask-cuts-its-account-ledger,
//! weir-reads-the-hosts-copy-of-the-ledger-for-every-tool).
//!
//! The judge of a head is one pure function over the copy's synced events,
//! the last head's size and root, or none, and the new head's: it takes the
//! new head where the copy's events give its root at its size, give the
//! last head's root at the last head's size, and the new head is the
//! larger; it keeps the last head where both roots are the copy's and the
//! new head is no larger; and it refuses the new head otherwise, naming
//! each root that the copy's events do not give. It computes the roots
//! with the tree's crate, `weir_tree`, and never with a tree of its own
//! (a-capability-is-built-once-in-the-context-responsible-for-it).

use std::collections::BTreeMap;

use weir_tree::{chain_of, Document, Event, TreeHash};

/// A head's size and root: the number of the ledger's events that it
/// covers, and the root of the tree over them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HeadAt {
    /// The head's size.
    pub size: u64,
    /// The root of the tree over the head's events.
    pub root: TreeHash,
}

/// How the judge of a head came out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Judged {
    /// The copy's events give both roots, and the new head is larger than
    /// the last, or there is no last head: the new head is taken.
    Taken,
    /// The copy's events give both roots, and the new head is no larger
    /// than the last: the last head is kept.
    Kept,
    /// The copy's events do not give each head of `unproduced`, the new
    /// head's, the last head's or both: the new head is refused.
    Refused {
        /// Each head whose root the copy's events do not give at its size.
        unproduced: Vec<HeadAt>,
    },
}

/// The judge of the new head `new` against the copy's synced events
/// `events`, in the ledger's order, and the last head taken, `last`, or
/// none.
pub(crate) fn judged(events: &[Event], last: Option<HeadAt>, new: HeadAt) -> Judged {
    let roots = roots_of(events);
    let gives = |head: &HeadAt| roots.get(&head.size) == Some(&head.root);
    let mut unproduced = Vec::new();
    if !gives(&new) {
        unproduced.push(new);
    }
    if let Some(last) = last.filter(|last| !gives(last)) {
        unproduced.push(last);
    }
    if !unproduced.is_empty() {
        return Judged::Refused { unproduced };
    }
    match last {
        Some(last) if new.size <= last.size => Judged::Kept,
        _ => Judged::Taken,
    }
}

/// The root of the tree over the first n of `events` at each size n that
/// their chain gives, through the tree's crate.
fn roots_of(events: &[Event]) -> BTreeMap<u64, TreeHash> {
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
