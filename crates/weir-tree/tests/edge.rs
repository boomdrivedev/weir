//! A store's tree grown from outside the crate, through its public names
//! alone, from what a tool kept between two writes
//! (a-capability-is-built-once-in-the-context-responsible-for-it).

use serde_json::json;
use weir_tree::{chain_of, leaf, Document, Event, RightEdge, TreeHash};

#[test]
fn a_tree_of_no_event() {
    let edge = RightEdge::of(0, &[]).unwrap();
    assert_eq!(
        edge.root().to_string(),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(edge.size(), 0);
    assert!(edge.subtrees().is_empty());
    assert_eq!(edge, RightEdge::default());
}

#[test]
fn one_event_at_a_time() {
    let events: Vec<Event> = (1..=8)
        .map(|number| Event {
            number,
            parent: number - 1,
            name: "v1.Example".into(),
            args: json!({ "n": number }),
            client: "c1".into(),
            session: "s1".into(),
        })
        .collect();
    let chained = chain_of(&Document {
        store: "notes_d1".into(),
        class: "NotesStore".into(),
        events: events.clone(),
        heads: Vec::new(),
        before: Vec::new(),
        consistency: Vec::new(),
        included: Vec::new(),
    });
    assert!(chained.chain.answer.holds());

    let mut size: u64 = 0;
    let mut kept: Vec<TreeHash> = Vec::new();
    for event in &events {
        let mut edge = RightEdge::of(size, &kept).unwrap();
        edge.push(leaf(event));
        assert_eq!(edge.size(), event.number);
        assert_eq!(
            edge.root(),
            chained.roots[&event.number],
            "{}",
            event.number
        );
        size = edge.size();
        kept = edge.subtrees().to_vec();
    }
    assert_eq!(size, 8);
}
