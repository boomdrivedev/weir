//! Moves, held to the scenarios of inbox-signals and inbox-layout: one
//! standing move per signal, replaced only by number, one of six words
//! with its consequence, keeping the note given with it
//! (a-signal-has-at-most-one-standing-move).

use weir_signals::{InboxAt, NewMove, Word};

use super::common::{a_move, after, empty, moved, recfix, recsel_value, signal, with_signals};

const CURATION_AT: &str = "2026-10-25T09:00:00Z";
const OPERATOR_AT: &str = "2026-10-25T09:00:00.4+02:00";

/// An inbox holding `release/x` read into three signals.
fn three() -> InboxAt {
    with_signals(&empty(), "release/x", 3)
}

/// `new` given the note `note`.
fn noted(new: NewMove, note: &str) -> NewMove {
    NewMove {
        note: Some(note.into()),
        ..new
    }
}

#[test]
fn a_drop_replaced_by_a_join() {
    let inbox = moved(
        &three(),
        &a_move("release/x#1", "drop", "noise", "curation", CURATION_AT),
    );
    let before = inbox.files()["inbox/moves/moves.rec"].clone();
    let join = weir_signals::NewMove {
        replaces: Some(1),
        ..a_move(
            "release/x#1",
            "join",
            "shim-timeout",
            "operator",
            OPERATOR_AT,
        )
    };
    let write = inbox.make_move(&join).unwrap();
    let text = &write.files["inbox/moves/moves.rec"];
    assert!(text.starts_with(&before), "{text}");
    let added = &text[before.len()..];
    assert_eq!(recsel_value(added, "replaces"), "1");
    assert_eq!(recsel_value(added, "by"), "operator");
    let inbox = after(&inbox, &write);
    assert_eq!(inbox.moves().len(), 2);
    assert_eq!(inbox.moves()[0].word, Word::Drop);
    let (number, standing) = inbox.standing(&signal("release/x#1")).unwrap();
    assert_eq!(number, 2);
    assert_eq!(standing.word, Word::Join);
    assert_eq!(standing.replaces, Some(1));
}

#[test]
fn a_challenge_with_a_note() {
    let inbox = three();
    let challenge = noted(
        a_move(
            "release/x#1",
            "challenge",
            "claim: the pin is current",
            "curation",
            CURATION_AT,
        ),
        "the pin was chosen for the shim",
    );
    let write = inbox.make_move(&challenge).unwrap();
    let text = &write.files["inbox/moves/moves.rec"];
    recfix(text);
    assert_eq!(
        text,
        "format: weir-move/1\n\
         signal: release/x#1\n\
         move: challenge\n\
         target: claim: the pin is current\n\
         note: the pin was chosen for the shim\n\
         by: curation\n\
         at: 2026-10-25T09:00:00Z\n"
    );
    assert_eq!(
        recsel_value(text, "note"),
        "the pin was chosen for the shim"
    );
    let inbox = after(&inbox, &write);
    let again = InboxAt::read(inbox.files().iter()).unwrap();
    let (_, standing) = again.standing(&signal("release/x#1")).unwrap();
    assert_eq!(
        standing.note.as_deref(),
        Some("the pin was chosen for the shim")
    );
    assert_eq!(standing.target, "claim: the pin is current");
}

#[test]
fn a_drops_reason_is_its_note() {
    let inbox = three();
    let drop = a_move(
        "release/x#2",
        "drop",
        "fixed by the tile cache",
        "curation",
        CURATION_AT,
    );
    let write = inbox.make_move(&drop).unwrap();
    let text = &write.files["inbox/moves/moves.rec"];
    assert_eq!(recsel_value(text, "target"), "fixed by the tile cache");
    assert_eq!(recsel_value(text, "note"), "fixed by the tile cache");
    let inbox = after(&inbox, &write);
    let (_, standing) = inbox.standing(&signal("release/x#2")).unwrap();
    assert_eq!(standing.target, "fixed by the tile cache");
    assert_eq!(standing.note.as_deref(), Some("fixed by the tile cache"));
    // A drop given a note of its own keeps that note, its reason its
    // target alone.
    let own = noted(
        a_move("release/x#3", "drop", "noise", "curation", CURATION_AT),
        "a duplicate of #2",
    );
    let inbox = moved(&inbox, &own);
    let (_, standing) = inbox.standing(&signal("release/x#3")).unwrap();
    assert_eq!(standing.target, "noise");
    assert_eq!(standing.note.as_deref(), Some("a duplicate of #2"));
    // A move of another word given no note has none.
    let route = a_move(
        "release/x#1",
        "route",
        "an ask upstream",
        "curation",
        CURATION_AT,
    );
    let write = inbox.make_move(&route).unwrap();
    let text = &write.files["inbox/moves/moves.rec"];
    assert_eq!(text.matches("note:").count(), 2, "{text}");
    let inbox = after(&inbox, &write);
    assert_eq!(inbox.standing(&signal("release/x#1")).unwrap().1.note, None);
}
