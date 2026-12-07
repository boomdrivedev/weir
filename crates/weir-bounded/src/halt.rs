//! A caller's halt: one flag its clones share, which the caller sets from
//! any thread, the wait that reads a try's limit reads, and a call in its
//! caller's process awaits beside its try
//! (weir-bounded-holds-the-familys-limit-for-a-call-to-a-remote,
//! no-crate-keeps-state-or-outlives-its-call,
//! no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit,
//! an-in-process-call-to-a-remote-reads-its-halt-before-its-try).
//!
//! The flag sits beside tokio's `Notify` in one `Arc`, so [`Halt::wait`]
//! returns once the flag is set, on any tokio runtime, and starts no
//! thread and no runtime (a-halt-can-be-awaited-on-tokios-notify). The
//! crate holds none in a static: a halt is its caller's alone.

use std::pin::pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use tokio::sync::Notify;

/// The flag and the waiters on it, which every clone of a halt shares.
#[derive(Debug, Default)]
struct Shared {
    set: AtomicBool,
    waiters: Notify,
}

/// A handle to one flag, shared by every clone of it: never set when made
/// by [`Halt::default`], set by [`Halt::halt`] for every clone and never
/// cleared, read by [`Halt::halted`] and awaited by [`Halt::wait`]. Two
/// handles are equal when they share one flag.
#[derive(Clone, Debug, Default)]
pub struct Halt(Arc<Shared>);

impl Halt {
    /// Sets the flag, for this handle and every clone of it, and wakes
    /// every [`Halt::wait`] on it. It is never cleared.
    pub fn halt(&self) {
        self.0.set.store(true, Ordering::SeqCst);
        self.0.waiters.notify_waiters();
    }

    /// Whether the flag is set.
    pub fn halted(&self) -> bool {
        self.0.set.load(Ordering::SeqCst)
    }

    /// Returns once the flag is set, by any clone and from any thread, and
    /// at once where it is set already. Its waiter is enabled before the
    /// flag is read, so a set between the two still wakes it.
    pub async fn wait(&self) {
        let mut woken = pin!(self.0.waiters.notified());
        woken.as_mut().enable();
        if self.halted() {
            return;
        }
        woken.await;
    }
}

impl PartialEq for Halt {
    /// Whether the two handles share one flag.
    fn eq(&self, other: &Halt) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for Halt {}
