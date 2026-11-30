//! A try's last wait for its leader after the kill: one look, with no
//! wait, so no wait of a try runs with no limit
//! (a-try-waits-a-bounded-time-for-its-group-after-the-kill).

use std::io;
use std::os::unix::process::ExitStatusExt as _;
use std::process::ExitStatus;

use crate::run::reaped;

#[test]
fn a_leader_that_outlives_its_kill_is_left_unreaped() {
    let mut looks = 0;
    let error = reaped(None, || {
        looks += 1;
        Ok(None)
    })
    .expect_err("a leader still there after its kill was waited for");
    assert_eq!(looks, 1, "the leader was looked at {looks} times");
    assert_eq!(error.kind(), io::ErrorKind::Other);
    assert_eq!(
        error.to_string(),
        "its leader was still there 5s after it was killed, and is left unreaped"
    );
}

#[test]
fn a_leader_reaped_at_the_last_look_gives_its_exit() {
    let exit = ExitStatus::from_raw(9);
    let status = reaped(None, || Ok(Some(exit))).expect("the leader's exit");
    assert_eq!(status, exit);
}

#[test]
fn a_leader_the_end_reaped_is_not_looked_at_again() {
    let exit = ExitStatus::from_raw(0);
    let status =
        reaped(Some(exit), || panic!("the leader was looked at again")).expect("the leader's exit");
    assert_eq!(status, exit);
}
