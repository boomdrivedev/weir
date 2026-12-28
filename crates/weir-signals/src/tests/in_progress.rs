//! An attach onto what is in progress by the caller's word, whether or not
//! an item of the inbox has its name
//! (an-items-signals-and-weight-are-read-from-standing-moves,
//! a-write-lands-only-on-the-tip-it-was-checked-on).

use crate::{InboxAt, NewMove, NotTaken, Word};

use super::common::{a_move, after, capture, empty, moved, paths, signal, with_read, with_signals};

const AT: &str = "2026-10-25T09:00:00Z";
const LATER: &str = "2026-10-26T09:00:00Z";
const MOVES: &str = "inbox/moves/moves.rec";

/// An inbox holding two captures of two sources: `release/x`, read into
/// three signals, and `meeting/y`, read into one.
fn four() -> InboxAt {
    let mut meeting = capture("meeting/y");
    meeting.event_at = "2026-10-12T08:00:00Z".into();
    with_read(&with_signals(&empty(), "release/x", 3), meeting, 1)
}

fn attach(signal: &str, target: &str) -> NewMove {
    a_move(signal, "attach", target, "curation", AT)
}

fn refused(inbox: &InboxAt, new: &NewMove) -> NotTaken {
    let refused = inbox.make_move(new).expect_err("the move is refused");
    assert_eq!(refused.0.len(), 1, "{refused}");
    refused.0[0].clone()
}

/// The inbox a later reader finds, with no caller's word.
fn read_again(inbox: &InboxAt) -> InboxAt {
    InboxAt::read(inbox.files()).unwrap_or_else(|error| panic!("{error}"))
}

#[test]
fn an_attach_to_a_target_in_progress() {
    let inbox = four().with_in_progress(["one-page"]);
    let write = inbox.make_move(&attach("release/x#1", "one-page")).unwrap();
    // The move alone: the inbox makes no item of the target.
    assert_eq!(paths(&write), [MOVES]);
    let inbox = after(&inbox, &write);
    assert_eq!(inbox.item("one-page"), None);
    let (_, standing) = inbox.standing(&signal("release/x#1")).unwrap();
    assert_eq!(standing.word, Word::Attach);
    assert_eq!(standing.target, "one-page");
}

#[test]
fn a_target_nobody_says_is_in_progress() {
    // One that is done is not in the caller's word, as one nobody knows.
    for inbox in [four(), four().with_in_progress(["another"])] {
        let not = refused(&inbox, &attach("release/x#1", "one-page"));
        assert_eq!(not.what, "release/x#1");
        assert_eq!(not.field.as_deref(), Some("target"));
        assert_eq!(
            not.why,
            "names `one-page`, which no item of the inbox is, and the caller does not say that \
             it is in progress: an attach adds to a sent item or to a thing in progress"
        );
    }
}

#[test]
fn a_target_done_since() {
    let inbox = four().with_in_progress(["one-page"]);
    let inbox = moved(&inbox, &attach("release/x#1", "one-page"));
    // Once it is done, what was attached still reads, and any other write
    // lands, while a new attach is refused.
    let done = read_again(&inbox);
    assert_eq!(
        done.item_signals("one-page"),
        [&signal("release/x#1")],
        "the attach stands"
    );
    let done = moved(
        &done,
        &a_move("release/x#2", "drop", "noise", "curation", AT),
    );
    let not = refused(&done, &attach("release/x#3", "one-page"));
    assert!(not.why.contains("does not say that"), "{}", not.why);
}

#[test]
fn two_attaches_onto_one_target() {
    let mut inbox = four().with_in_progress(["one-page"]);
    assert_eq!(inbox.weight("one-page"), None);
    // The word holds through each write's check.
    for id in ["release/x#1", "meeting/y#1"] {
        inbox = moved(&inbox, &attach(id, "one-page"));
    }
    let read = read_again(&inbox);
    assert_eq!(
        read.item_signals("one-page"),
        [&signal("meeting/y#1"), &signal("release/x#1")]
    );
    let weight = read.weight("one-page").unwrap();
    assert_eq!(weight.signals, 2);
    assert_eq!(weight.sources, ["meeting", "release"]);
    assert_eq!(weight.earliest.as_deref(), Some("2026-10-10T14:02:11Z"));
    assert_eq!(weight.latest.as_deref(), Some("2026-10-12T08:00:00Z"));
}

#[test]
fn a_move_back_out() {
    let inbox = four().with_in_progress(["one-page"]);
    let inbox = read_again(&moved(&inbox, &attach("release/x#1", "one-page")));
    let drop = a_move("release/x#1", "drop", "noise", "operator", LATER);
    let not = refused(&inbox, &drop);
    assert!(not.why.contains("a standing move"), "{}", not.why);
    // Replacing the attach by its number needs no word about its target.
    let inbox = moved(
        &inbox,
        &NewMove {
            replaces: Some(1),
            ..drop
        },
    );
    assert!(inbox.item_signals("one-page").is_empty());
    assert_eq!(inbox.weight("one-page"), None);
    assert_eq!(inbox.moves().len(), 2);
}

#[test]
fn an_item_in_progress_before_any_send() {
    let join = |id: &str| a_move(id, "join", "one-page", "curation", AT);
    let inbox = moved(&four(), &join("release/x#1"));
    let not = refused(&inbox, &attach("release/x#2", "one-page"));
    assert!(not.why.contains("which is not sent"), "{}", not.why);
    let inbox = inbox.with_in_progress(["one-page"]);
    let inbox = moved(&inbox, &attach("release/x#2", "one-page"));
    assert_eq!(read_again(&inbox).weight("one-page").unwrap().signals, 2);
    // A join grows what is proposed alone.
    let not = refused(&inbox, &join("release/x#3"));
    assert_eq!(not.field.as_deref(), Some("target"));
    assert!(not.why.contains("which is in progress"), "{}", not.why);
    // Nor does it make an item under the name of a thing in progress.
    let not = refused(&four().with_in_progress(["one-page"]), &join("release/x#1"));
    assert!(not.why.contains("which is in progress"), "{}", not.why);
}

#[test]
fn a_batch_that_holds_an_attach() {
    let tip = four();
    let moves = [
        attach("release/x#1", "one-page"),
        a_move("release/x#2", "join", "pin-mise", "curation", AT),
        attach("meeting/y#1", "one-page"),
    ];
    // Without the word it is refused whole, naming each attach.
    let not = tip.propose_batch("b", "curation", AT, &moves).unwrap_err();
    let named: Vec<&str> = not.0.iter().map(|n| n.what.as_str()).collect();
    assert_eq!(named, ["release/x#1", "meeting/y#1"]);

    let known = tip.clone().with_in_progress(["one-page"]);
    let proposal = known.propose_batch("b", "curation", AT, &moves).unwrap();
    let proposed = after(&known, &proposal);
    assert!(proposed.item_signals("one-page").is_empty());
    let mut whole = proposed.decide_batch("b", true, "gate", AT).unwrap();
    // The word is read again when the batch stands.
    let done = read_again(&proposed);
    let not = done.decide_batch("b", true, "gate", AT).unwrap_err();
    assert_eq!(not.0.len(), 2, "{not}");

    // The decision's files hold the proposal's, so they are one write on
    // the first tip: checked there by the same word, and laid.
    for (path, text) in proposal.files {
        whole.files.entry(path).or_insert(text);
    }
    let not = tip.check(&whole).unwrap_err();
    let named: Vec<&str> = not.0.iter().map(|n| n.what.as_str()).collect();
    assert_eq!(named, ["release/x#1", "meeting/y#1"]);
    let laid = read_again(&after(&known, &whole));
    assert_eq!(laid.batch("b").unwrap().stands(), Some(true));
    assert_eq!(laid.weight("one-page").unwrap().signals, 2);
    assert_eq!(laid.item("one-page"), None);
    assert!(laid.item("pin-mise").is_some());
}
