//! A write's words where its branch kept moving: the bound counts replays
//! (the-replay-bound-counts-replays-so-a-write-is-tried-six-times-by-default).

use crate::write::{WriteError, BOUND};

#[test]
fn a_write_that_kept_moving_is_said_to_have_spent_its_replays() {
    let kept_moving = WriteError::KeptMoving {
        tries: BOUND + 1,
        bound: BOUND,
        broke: None,
    };
    assert_eq!(
        kept_moving.to_string(),
        "the write was refused: the branch kept moving, and it was tried 6 times, \
         the first try and 5 replays, its bound"
    );
}
