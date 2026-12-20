//! When a try's limit starts to count: at the try's start, as every call
//! weir makes counts it, or, where a test holds the count, once the test
//! says its call has begun, so that a slow host reaching the call late
//! never spends its limit before it
//! (a-test-halts-a-call-only-once-the-call-has-begun,
//! no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit).
//!
//! A held count is one moment its clones share, set once from any thread
//! and never moved. The crate holds none in a static: a count is its
//! caller's alone (no-crate-keeps-state-or-outlives-its-call).

use std::sync::{Arc, OnceLock};
use std::time::Instant;

use crate::TRY_FOR;

/// When a try's limit starts to count. [`Count::default`] counts it from
/// the try's start. [`Count::held`] counts it from the moment its caller
/// calls [`Count::begin`], never before the try's start, and never later
/// than the family's limit after it, so no try waits for ever on a count
/// that never begins. Two counts are equal when both count from the try's
/// start, or when they share one moment.
#[derive(Clone, Debug, Default)]
pub struct Count(Option<Arc<OnceLock<Instant>>>);

impl Count {
    /// A count held until [`Count::begin`]: a test's, for a call whose
    /// limit counts once the call has begun.
    pub fn held() -> Count {
        Count(Some(Arc::default()))
    }

    /// Begins a held count now, for this handle and every clone of it. A
    /// count begun already keeps its moment, and a count from the try's
    /// start is left as it is.
    pub fn begin(&self) {
        if let Some(begun) = &self.0 {
            let _ = begun.set(Instant::now());
        }
    }

    /// When a try begun at `start` counts its limit from, as it stands at
    /// `now`: `start`; or, for a held count, the moment it began, kept
    /// between `start` and the family's limit after it, and that latest
    /// moment once `now` reaches it unbegun; none while it is held.
    pub(crate) fn from(&self, start: Instant, now: Instant) -> Option<Instant> {
        let Some(begun) = &self.0 else {
            return Some(start);
        };
        let latest = start.checked_add(TRY_FOR).unwrap_or(start);
        match begun.get() {
            Some(&at) => Some(at.clamp(start, latest)),
            None => (now >= latest).then_some(latest),
        }
    }
}

impl PartialEq for Count {
    /// Whether both count from the try's start, or share one moment.
    fn eq(&self, other: &Count) -> bool {
        match (&self.0, &other.0) {
            (None, None) => true,
            (Some(one), Some(other)) => Arc::ptr_eq(one, other),
            _ => false,
        }
    }
}

impl Eq for Count {}
