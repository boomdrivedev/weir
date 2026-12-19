//! A halt set once its call has begun, never at a fixed time: a test that
//! halts a call and then reads what the call did waits for the call to do
//! it first, however slow its host, so the halt never comes before it. The
//! one helper for every test that halts a call mid-call: weir-bounded's
//! tests take it as a module, and weir-branch's by its path. The halt is
//! set from a thread the test makes, never the crate
//! (no-crate-keeps-state-or-outlives-its-call).

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use weir_bounded::Halt;

/// How often the test's thread looks whether its call has begun.
const LOOK: Duration = Duration::from_millis(10);

/// `call` made while a thread of the test's sets `halt` once `begun` says
/// the call has begun. The thread stops looking once the call returns, so
/// a call that ends before it begins leaves its halt unset.
pub fn halted_once<T>(halt: &Halt, begun: impl Fn() -> bool + Send, call: impl FnOnce() -> T) -> T {
    let returned = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let setter = halt.clone();
        let returned = &returned;
        scope.spawn(move || {
            while !returned.load(Ordering::SeqCst) {
                if begun() {
                    setter.halt();
                    return;
                }
                std::thread::sleep(LOOK);
            }
        });
        let made = call();
        returned.store(true, Ordering::SeqCst);
        made
    })
}

/// Whether `file` holds a whole line: a process of the call wrote it with
/// one `echo`, which writes its line at once, so a line ended is a line
/// written.
pub fn written(file: &Path) -> bool {
    std::fs::read_to_string(file).is_ok_and(|text| text.ends_with('\n'))
}
