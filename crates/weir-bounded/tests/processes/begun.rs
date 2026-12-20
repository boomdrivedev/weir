//! What a test does to a call once the call has begun, never at a fixed
//! time: it halts the call, or begins the count of the call's limit. A test
//! that then reads what the call did waits for the call to do it first,
//! however slow its host, so neither the halt nor the limit comes before
//! it (a-test-halts-a-call-only-once-the-call-has-begun). The one helper
//! for every test that halts a call mid-call or ends it at a limit of its
//! own: weir-bounded's tests take it as a module, and weir-branch's by its
//! path. What it does is done from a thread the test makes, never the
//! crate (no-crate-keeps-state-or-outlives-its-call).

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use weir_bounded::{Count, Halt};

/// How often the test's thread looks whether its call has begun.
const LOOK: Duration = Duration::from_millis(10);

/// `call` made while a thread of the test's does `then` once `begun` says
/// the call has begun. The thread stops looking once the call returns, so
/// a call that ends before it begins is left as it ended.
pub fn once_begun<T>(
    begun: impl Fn() -> bool + Send,
    then: impl FnOnce() + Send,
    call: impl FnOnce() -> T,
) -> T {
    let returned = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let returned = &returned;
        scope.spawn(move || {
            while !returned.load(Ordering::SeqCst) {
                if begun() {
                    then();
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

/// `call` made while a thread of the test's sets `halt` once `begun` says
/// the call has begun; a call that ends before it begins leaves its halt
/// unset.
pub fn halted_once<T>(halt: &Halt, begun: impl Fn() -> bool + Send, call: impl FnOnce() -> T) -> T {
    let halt = halt.clone();
    once_begun(begun, move || halt.halt(), call)
}

/// `call` made with a count held, begun from a thread of the test's once
/// `begun` says the call has begun, so the call's limit counts from then;
/// `call` is given the count to run its tries by. A count never begun
/// counts from the family's limit after a try's start.
pub fn counted_once<T>(begun: impl Fn() -> bool + Send, call: impl FnOnce(&Count) -> T) -> T {
    let count = Count::held();
    let begin = count.clone();
    once_begun(begun, move || begin.begin(), || call(&count))
}

/// Whether `file` holds a whole line: a process of the call wrote it with
/// one `echo`, which writes its line at once, so a line ended is a line
/// written.
pub fn written(file: &Path) -> bool {
    std::fs::read_to_string(file).is_ok_and(|text| text.ends_with('\n'))
}
