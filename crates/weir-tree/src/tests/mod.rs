//! The crate's unit tests, moved with the tree from timber-verify, and
//! the claim's example leaf of Boom's judge
//! (a-capability-is-built-once-in-the-context-responsible-for-it). Their
//! keys are fixed seeds and published vectors that sign no real head
//! (no-credential-in-the-repository). No test runs a program, reads a file
//! but the crate's own or reaches a network
//! (logic-is-tested-as-units-and-few-tests-run-the-binary). Each head's
//! origin takes the domain `example.dev`
//! (weirs-test-code-names-no-tool-either).

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde_json::{json, Value};
use signed_note::Note;

use crate::{leaf, Consistency, Document, Event, HeadKey, TreeHash};

mod chain;
mod document;
mod edge;
mod head_keys;
mod heads;
mod leaf;
mod names;
mod proofs;

/// The domain of each test head's origin.
const DOMAIN: &str = "example.dev";

/// Event `number` of the example's name, client and session, with `args`.
fn event(number: u64, args: Value) -> Event {
    Event {
        number,
        parent: number - 1,
        name: "v1.Example".into(),
        args,
        client: "c1".into(),
        session: "s1".into(),
    }
}

/// The events numbered `from` to `to`, each naming the one before it.
fn run(from: u64, to: u64) -> Vec<Event> {
    (from..=to).map(|n| event(n, json!({"n": n}))).collect()
}

fn document(events: Vec<Event>, before: Vec<TreeHash>) -> Document {
    Document {
        store: "notes_d1".into(),
        class: "NotesStore".into(),
        events,
        heads: Vec::new(),
        before,
        consistency: Vec::new(),
        included: Vec::new(),
    }
}

/// The root of the tree over `leaves`, as RFC 9162's MTH defines it,
/// written apart from the edge.
fn mth(leaves: &[TreeHash]) -> TreeHash {
    match leaves {
        [] => tlog_tiles::EMPTY_HASH.into(),
        [one] => *one,
        _ => {
            let k = 1 << (leaves.len() - 1).ilog2();
            tlog_tiles::node_hash(mth(&leaves[..k]).into(), mth(&leaves[k..]).into()).into()
        }
    }
}

/// The head key of a seed, and a signer of notes by it under `origin`.
fn signer(seed: [u8; 32], origin: &str) -> (HeadKey, signed_note::StandardSigner) {
    let signing = ed25519_dalek::SigningKey::from_bytes(&seed);
    let public = [&[1u8][..], signing.verifying_key().as_bytes()].concat();
    let private = [&[1u8][..], &seed[..]].concat();
    let skey = format!(
        "PRIVATE+KEY+{origin}+{:08x}+{}",
        signed_note::key_id(origin, &public),
        STANDARD.encode(private)
    );
    (
        HeadKey(signing.verifying_key()),
        signed_note::StandardSigner::new(&skey).unwrap(),
    )
}

/// `text` signed as a note by `seed` under `origin`.
fn signed(text: &str, seed: [u8; 32], origin: &str) -> String {
    let (_, signer) = signer(seed, origin);
    let mut note = Note::new(text.as_bytes(), &[]).unwrap();
    note.add_sigs(&[&signer]).unwrap();
    String::from_utf8(note.to_bytes()).unwrap()
}

/// A head of `origin` at `size` with `root`, signed by `seed`, as the
/// cloud's object writes one.
fn head(origin: &str, size: u64, root: TreeHash, seed: [u8; 32]) -> String {
    let root = STANDARD.encode(root.0);
    signed(&format!("{origin}\n{size}\n{root}\n"), seed, origin)
}

const TIMBER: &str = "example.dev/TimberStore/timber_d1";
const STAGE: [u8; 32] = [7; 32];
const OTHER: [u8; 32] = [9; 32];

fn stage() -> HeadKey {
    signer(STAGE, TIMBER).0
}

/// The tree over `leaves` as a log keeps it, from which tlog_tiles
/// proves records and trees.
struct Stored(Vec<tlog_tiles::Hash>);

impl tlog_tiles::HashReader for Stored {
    fn read_hashes(&self, indexes: &[u64]) -> Result<Vec<tlog_tiles::Hash>, tlog_tiles::Error> {
        Ok(indexes.iter().map(|i| self.0[*i as usize]).collect())
    }
}

fn stored(leaves: &[TreeHash]) -> Stored {
    let mut stored = Stored(Vec::new());
    for (n, leaf) in leaves.iter().enumerate() {
        let more =
            tlog_tiles::stored_hashes_for_record_hash(n as u64, (*leaf).into(), &stored).unwrap();
        stored.0.extend(more);
    }
    stored
}

fn consistency(stored: &Stored, earlier: u64, later: u64) -> Consistency {
    Consistency {
        earlier,
        later,
        proof: tlog_tiles::prove_tree(later, earlier, stored)
            .unwrap()
            .into_iter()
            .map(TreeHash::from)
            .collect(),
    }
}

/// Events 1 to 8 of timber_d1, their leaves and their tree.
fn eight() -> (Vec<Event>, Vec<TreeHash>, Stored) {
    let events = run(1, 8);
    let leaves: Vec<TreeHash> = events.iter().map(leaf).collect();
    let stored = stored(&leaves);
    (events, leaves, stored)
}

fn timber(events: Vec<Event>, before: Vec<TreeHash>, heads: Vec<String>) -> Document {
    Document {
        store: "timber_d1".into(),
        class: "TimberStore".into(),
        heads,
        ..document(events, before)
    }
}

/// The signed head of the tree over `leaves`.
fn head_over(leaves: &[TreeHash]) -> String {
    head(TIMBER, leaves.len() as u64, mth(leaves), STAGE)
}
