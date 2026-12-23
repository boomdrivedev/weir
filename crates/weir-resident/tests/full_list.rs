//! This process's start time reads on a Mac while the system's list of
//! processes has no room to spare, as where many processes start between
//! the count of the list and its read (resident-children).
//!
//! The test starts no process. This binary defines `proc_listallpids`
//! itself, in place of the system's: each list it gives fills the room it
//! was given. It is a binary of its own, so no other test reads such a list.
#![cfg(target_os = "macos")]

use std::ffi::{c_int, c_void};

use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
use weir_resident::children::Direct;

/// The system's call that lists every process, with zero room to spare: a
/// count of one, then a list of this process alone, which fills it.
///
/// # Safety
///
/// `buffer` is null, or holds a pid.
#[no_mangle]
unsafe extern "C" fn proc_listallpids(buffer: *mut c_void, _size: c_int) -> c_int {
    if !buffer.is_null() {
        // SAFETY: the caller gives room for the one pid it was told of.
        unsafe { *buffer.cast::<c_int>() = std::process::id() as c_int };
    }
    1
}

#[test]
fn this_process_reads_while_the_list_of_processes_is_full() {
    let pid = std::process::id();
    let mut listed = System::new();
    listed.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[Pid::from_u32(pid)]),
        true,
        ProcessRefreshKind::nothing(),
    );
    assert!(
        listed.process(Pid::from_u32(pid)).is_none(),
        "the list has room to spare, so this test shows nothing"
    );
    let state = tempfile::tempdir().unwrap();
    let direct = Direct::new(state.path()).expect("this process's start time reads");
    assert_eq!(direct.owner().pid, pid);
    assert!(direct.owner().start > 0);
}
