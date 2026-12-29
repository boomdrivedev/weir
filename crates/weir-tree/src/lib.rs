//! The one tree of a store's log, which every tool that checks a store's
//! log takes from weir (each-stores-log-is-proved-by-a-hash-tree,
//! a-capability-is-built-once-in-the-context-responsible-for-it): the form
//! of a store's document, each event's leaf in its store's tree, and each
//! store's chain of events with its tree's root at each size, read from
//! the tree's right edge, and each signed head read as a checkpoint of its
//! own store, signed by a head key that its caller gives, its root held to
//! the tree's where the events give its size and otherwise tied by a
//! consistency proof to a head that holds, and each event held alone tied
//! by an inclusion proof to a head that holds.
//!
//! A cloud's served keys are read together, as [`HeadKeys`], and
//! [`HeadOrder`] says which of them counts for each head of a ledger, by
//! the ledger's own order.
//!
//! A tool that keeps a store's log grows the store's tree from the same
//! edge, one event at a time: [`RightEdge`] takes the size and the hashes
//! that the tool kept and the next event's leaf, and gives the hashes to
//! keep and the root.
//!
//! The domain of each head's origin is its caller's: the crate names no
//! tool of the family (weirs-code-names-no-tool-of-the-family-and-no-source).
//! It reads no file, clock, network or random source, so it builds for
//! wasm32-unknown-unknown, where timber's page module and Boom's judge run
//! the tree.

#![deny(missing_docs)]

use std::collections::BTreeMap;
use std::fmt;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{json, Value};
use sha2::{Digest as _, Sha256};
use signed_note::{Note, NoteError, StandardVerifier, Verifier, VerifierList};

use tlog_tiles::Checkpoint;

mod head_keys;

pub use head_keys::{HeadKeys, HeadOrder, SignedHead};

/// A store's document: the store's id, its object's class, its run of
/// events in their order, the text of each signed head, and, where it
/// holds them, the subtrees before its first event, the consistency proofs
/// between heads and the events held alone with their inclusion proofs. A
/// member of no form makes the document unreadable, naming the member, so
/// a misspelt member is never dropped.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
    /// The store's id, as in `timber_<drive>`.
    pub store: String,
    /// The class of the store's object, as in `TimberStore`.
    pub class: String,
    /// The store's run of events, in their order.
    pub events: Vec<Event>,
    /// Each signed head as its object keeps it: a C2SP checkpoint as a
    /// C2SP signed note.
    pub heads: Vec<String>,
    /// The root of each perfect subtree of the events before the first,
    /// the largest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub before: Vec<TreeHash>,
    /// The consistency proofs between its heads.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub consistency: Vec<Consistency>,
    /// The events it holds alone, each with its inclusion proof.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub included: Vec<Included>,
}

impl Document {
    /// The document whose JSON is `bytes`, or the words why it does not
    /// read: no JSON, a member it lacks, or a member of no form.
    pub fn read(bytes: &[u8]) -> Result<Document, String> {
        serde_json::from_slice(bytes).map_err(|e| e.to_string())
    }

    /// The origin of each of its heads, and the key name each is signed
    /// under: `<domain>/<class>/<store id>`, the domain its caller's
    /// (weirs-code-names-no-tool-of-the-family-and-no-source).
    pub fn origin(&self, domain: &str) -> String {
        format!("{domain}/{}/{}", self.class, self.store)
    }
}

/// An event as its store's log records it: its number, the number before
/// it, its name, its arguments or null, and the client and session that
/// wrote it. It takes any other field, such as the time its object
/// stored it, and drops it, since the leaf reads none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    /// Its number in the log, from 1.
    pub number: u64,
    /// The number of the event before it, 0 for the first.
    pub parent: u64,
    /// Its name, as in `v1.<Name>`.
    pub name: String,
    /// Its arguments, or null.
    pub args: Value,
    /// The client id that LiveStore records with it.
    pub client: String,
    /// The session id that LiveStore records with it.
    pub session: String,
}

/// A consistency proof between the heads at two sizes, in the form of
/// the object's typed call.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Consistency {
    /// The earlier head's size.
    pub earlier: u64,
    /// The later head's size.
    pub later: u64,
    /// The proof's hashes, as RFC 9162 orders them.
    pub proof: Vec<TreeHash>,
}

/// An event held alone, outside the document's run, with its inclusion
/// proof at a size, in the form of the object's typed call.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Included {
    /// The event held alone.
    pub event: Event,
    /// The size of the tree its proof ties it to.
    pub size: u64,
    /// The proof's hashes, as RFC 9162 orders them.
    pub path: Vec<TreeHash>,
}

/// A hash of a store's tree, a leaf's or a node's, written as 64
/// lowercase hex digits.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TreeHash(pub [u8; 32]);

impl TreeHash {
    /// The hash `text` writes, or the words why it is none.
    pub fn parse(text: &str) -> Result<TreeHash, String> {
        let hex = text.as_bytes();
        if hex.len() != 64 || !hex.iter().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
            return Err(format!("`{text}` is no hash in 64 lowercase hex digits"));
        }
        let mut bytes = [0; 32];
        for (byte, pair) in bytes.iter_mut().zip(hex.chunks(2)) {
            *byte = (digit(pair[0]) << 4) | digit(pair[1]);
        }
        Ok(TreeHash(bytes))
    }
}

/// The value of one lowercase hex digit.
fn digit(hex: u8) -> u8 {
    match hex {
        b'0'..=b'9' => hex - b'0',
        _ => hex - b'a' + 10,
    }
}

impl fmt::Display for TreeHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|b| write!(f, "{b:02x}"))
    }
}

impl fmt::Debug for TreeHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl Serialize for TreeHash {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for TreeHash {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        TreeHash::parse(&text).map_err(serde::de::Error::custom)
    }
}

impl From<tlog_tiles::Hash> for TreeHash {
    fn from(hash: tlog_tiles::Hash) -> TreeHash {
        TreeHash(hash.0)
    }
}

impl From<TreeHash> for tlog_tiles::Hash {
    fn from(hash: TreeHash) -> tlog_tiles::Hash {
        tlog_tiles::Hash(hash.0)
    }
}

/// The leaf's data of `event`, as
/// `a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments`
/// fixes it: the RFC 8785 JSON of the object of six members, `args` the
/// lowercase hex SHA-256 of the arguments' RFC 8785 JSON, or of `null`,
/// and the event's client, name, number, parent and session. No other
/// field of the event is read.
pub fn leaf_data(event: &Event) -> Vec<u8> {
    let object = json!({
        "args": sha256_hex(&rfc_8785(&event.args)),
        "client": event.client,
        "name": event.name,
        "number": event.number,
        "parent": event.parent,
        "session": event.session,
    });
    rfc_8785(&object)
}

/// The leaf of `event` in its store's tree: the SHA-256 of the byte 0 and
/// its [`leaf_data`]
/// (a-stores-tree-leaf-is-the-hash-of-its-events-number-parent-name-writer-and-arguments).
pub fn leaf(event: &Event) -> TreeHash {
    tlog_tiles::record_hash(&leaf_data(event)).into()
}

/// `value` in RFC 8785's JSON.
fn rfc_8785(value: &Value) -> Vec<u8> {
    serde_json_canonicalizer::to_vec(value).expect("a JSON value has an RFC 8785 form")
}

/// The SHA-256 of `bytes` in 64 lowercase hex digits.
fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// How one check of a store came out: it holds, it is unproved, as a head
/// that no proof ties to a head that holds, or it fails, with why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "answer", content = "why", rename_all = "snake_case")]
pub enum Answer {
    /// The check holds.
    Holds,
    /// No proof ties it to a head that holds, with why.
    Unproved(String),
    /// The check fails, with why.
    Fails(String),
}

impl Answer {
    /// Whether the check holds.
    pub fn holds(&self) -> bool {
        *self == Answer::Holds
    }
}

/// A store's chain of events: the size that the subtrees before its first
/// event cover, the last event held in order, and whether it holds; where
/// it fails at an event, that event.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ChainVerified {
    /// The size that the subtrees before its first event cover.
    pub before: u64,
    /// The last event held in order.
    pub last: u64,
    /// The event it fails at, where it fails at one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<u64>,
    /// Whether it holds, with why where it does not.
    #[serde(flatten)]
    pub answer: Answer,
}

/// A store's run of events read in order: its chain, and the root of its
/// tree at each size from the size that `before` covers to the last
/// event held in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chained {
    /// The chain's answer.
    pub chain: ChainVerified,
    /// The tree's root at each size the chain gives.
    pub roots: BTreeMap<u64, TreeHash>,
}

/// `document`'s chain: it holds where its first event is numbered one
/// more than the size that `before` covers, `before` holds a hash for
/// each perfect subtree RFC 9162 splits that size into, each later event
/// is numbered one more than the one before it, and each event names the
/// number before its own as its parent. Otherwise it fails at the first
/// event that breaks it, with why, and the roots stop at the event before.
pub fn chain_of(document: &Document) -> Chained {
    let mut roots = BTreeMap::new();
    let Some(first) = document.events.first() else {
        let answer = if document.before.is_empty() {
            roots.insert(0, RightEdge::default().root());
            Answer::Holds
        } else {
            Answer::Fails("it holds subtrees before its events, and no event".into())
        };
        let chain = ChainVerified {
            before: 0,
            last: 0,
            at: None,
            answer,
        };
        return Chained { chain, roots };
    };
    let fails = |before, last, at, why| ChainVerified {
        before,
        last,
        at: Some(at),
        answer: Answer::Fails(why),
    };
    let Some(before) = first.number.checked_sub(1) else {
        let chain = fails(0, 0, 0, "event 0 is numbered before event 1".into());
        return Chained { chain, roots };
    };
    let Ok(mut edge) = RightEdge::of(before, &document.before) else {
        let why = format!(
            "it holds {} subtrees before event {}, and the {before} events before it split into {}",
            document.before.len(),
            first.number,
            before.count_ones()
        );
        let chain = fails(before, before, first.number, why);
        return Chained { chain, roots };
    };
    roots.insert(before, edge.root());
    let mut last = before;
    for event in &document.events {
        if last.checked_add(1) != Some(event.number) {
            let why = format!("event {} follows event {last}", event.number);
            let chain = fails(before, last, event.number, why);
            return Chained { chain, roots };
        }
        if event.parent != last {
            let why = format!(
                "event {} names {} as its parent, not {last}",
                event.number, event.parent
            );
            let chain = fails(before, last, event.number, why);
            return Chained { chain, roots };
        }
        edge.push(leaf(event));
        last = event.number;
        roots.insert(last, edge.root());
    }
    let chain = ChainVerified {
        before,
        last,
        at: None,
        answer: Answer::Holds,
    };
    Chained { chain, roots }
}

/// The right edge of a store's tree, the few hashes from which it grows:
/// the root of each perfect subtree of its leaves, the largest first, as
/// RFC 9162 splits its size, with that size. A tool that keeps the size
/// and the hashes between two writes goes on from them with
/// [`RightEdge::of`]. The default is the tree of no event.
///
/// The edge knows no event: its caller pushes each event's [`leaf`] in
/// the log's order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RightEdge {
    size: u64,
    subtrees: Vec<TreeHash>,
}

impl RightEdge {
    /// The edge of a tree of `size` leaves whose perfect subtrees have the
    /// roots `subtrees`, the largest first, or the words why their number
    /// does not fit that size: one hash for each bit set in it.
    ///
    /// It cannot tell a wrong hash, or hashes in a wrong order. They give
    /// a wrong root, which only a signed head of the store shows.
    pub fn of(size: u64, subtrees: &[TreeHash]) -> Result<RightEdge, String> {
        let needed = size.count_ones() as usize;
        if subtrees.len() != needed {
            let hashes = if needed == 1 { "hash" } else { "hashes" };
            return Err(format!(
                "a tree of {size} leaves is kept as {needed} {hashes}, not {}",
                subtrees.len()
            ));
        }
        Ok(RightEdge {
            size,
            subtrees: subtrees.to_vec(),
        })
    }

    /// Adds `leaf`, the next event's, joining it to each subtree of its
    /// size.
    ///
    /// # Panics
    ///
    /// Where the tree holds `u64::MAX` leaves already, the most that a size
    /// can count. The edge is then as it was.
    pub fn push(&mut self, leaf: TreeHash) {
        assert!(
            self.size < u64::MAX,
            "a tree of {} leaves takes no other",
            self.size
        );
        let mut hash = leaf;
        let mut size = self.size;
        while size & 1 == 1 {
            let left = self
                .subtrees
                .pop()
                .expect("a subtree for each bit of the size");
            hash = tlog_tiles::node_hash(left.into(), hash.into()).into();
            size >>= 1;
        }
        self.subtrees.push(hash);
        self.size += 1;
    }

    /// The number of the tree's leaves.
    pub fn size(&self) -> u64 {
        self.size
    }

    /// The hashes to keep with the size: the root of each perfect subtree,
    /// the largest first, as [`RightEdge::of`] takes them.
    pub fn subtrees(&self) -> &[TreeHash] {
        &self.subtrees
    }

    /// The tree's root, the edge folded from the right; for a tree of no
    /// event, RFC 9162's root of no leaf.
    pub fn root(&self) -> TreeHash {
        match self.subtrees.split_last() {
            None => tlog_tiles::EMPTY_HASH.into(),
            Some((last, rest)) => rest.iter().rev().fold(*last, |right, left| {
                tlog_tiles::node_hash((*left).into(), right.into()).into()
            }),
        }
    }
}

/// The Ed25519 public key that signs tree heads, as its caller gives it.
/// One key signs every store's heads, each under its origin's key name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeadKey(ed25519_dalek::VerifyingKey);

impl HeadKey {
    /// The key whose 32 bytes `text` writes in base64, or the words why
    /// it is none.
    pub fn parse(text: &str) -> Result<HeadKey, String> {
        let bytes = STANDARD
            .decode(text)
            .map_err(|e| format!("`{text}` is no base64: {e}"))?;
        let bytes: [u8; 32] = bytes.as_slice().try_into().map_err(|_| {
            format!(
                "`{text}` is {} bytes, and an Ed25519 public key is 32",
                bytes.len()
            )
        })?;
        ed25519_dalek::VerifyingKey::from_bytes(&bytes)
            .map(HeadKey)
            .map_err(|e| format!("`{text}` is no Ed25519 public key: {e}"))
    }

    /// The key that the served line `line` writes: the base64 of the byte
    /// 1, Ed25519's in a C2SP signed note verifier key, and the key's 32
    /// bytes, the third field of a verifier key; or the words why it is
    /// none.
    pub fn served(line: &str) -> Result<HeadKey, String> {
        let bytes = STANDARD
            .decode(line)
            .map_err(|e| format!("`{line}` is no base64: {e}"))?;
        let Some((first, key)) = bytes.split_first() else {
            return Err(format!("`{line}` holds no byte"));
        };
        if *first != 1 {
            return Err(format!(
                "`{line}` starts with the byte {first}, and a served key starts with 1, Ed25519's"
            ));
        }
        let key: [u8; 32] = key.try_into().map_err(|_| {
            format!(
                "`{line}` holds a key of {} bytes, and an Ed25519 public key is 32",
                key.len()
            )
        })?;
        ed25519_dalek::VerifyingKey::from_bytes(&key)
            .map(HeadKey)
            .map_err(|e| format!("`{line}` holds no Ed25519 public key: {e}"))
    }

    /// The C2SP signed note verifier key of this key under `origin`, the
    /// key name a head of that origin is signed under.
    pub fn verifier_key(&self, origin: &str) -> String {
        signed_note::new_ed25519_verifier_key(origin, &self.0)
    }

    /// The line that serves this key, as [`HeadKey::served`] reads it.
    fn line(&self) -> String {
        STANDARD.encode(self.typed())
    }

    /// The key id of this key under `origin`, as a signed note names it.
    fn id(&self, origin: &str) -> u32 {
        signed_note::key_id(origin, &self.typed())
    }

    /// The byte 1, Ed25519's, and the key's 32 bytes.
    fn typed(&self) -> Vec<u8> {
        [&[1][..], self.0.as_bytes()].concat()
    }
}

/// A head read: its checkpoint's size and root, where it reads as a
/// checkpoint of the document's own store, and whether a head key that
/// its caller gives signed it, with why where none did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadRead {
    /// Its checkpoint's size, where it reads as a checkpoint.
    pub size: Option<u64>,
    /// Its checkpoint's root, where it reads as a checkpoint.
    pub root: Option<TreeHash>,
    /// Whether a given key signed it under its store's origin, with why
    /// where none did.
    pub signed: Result<(), String>,
}

/// `text`, a head of the document whose origin is `origin`, read as a
/// C2SP checkpoint as a C2SP signed note: no signed note, no checkpoint,
/// or a checkpoint of another origin is not signed, naming why, and
/// neither is one that no key of `keys` signed under `origin`.
pub fn read_head(text: &str, origin: &str, keys: &[HeadKey]) -> HeadRead {
    match checkpoint_of(text, origin) {
        Ok((note, size, root)) => HeadRead {
            size: Some(size),
            root: Some(root),
            signed: signed_by(&note, origin, keys),
        },
        Err(NoHead { size, root, why }) => HeadRead {
            size,
            root,
            signed: Err(why),
        },
    }
}

/// A text that is no head of its origin: its checkpoint's size and root,
/// where it reads as a checkpoint, and why.
struct NoHead {
    size: Option<u64>,
    root: Option<TreeHash>,
    why: String,
}

/// `text` as a signed note of a checkpoint of `origin`, with the
/// checkpoint's size and root, its signatures not checked.
fn checkpoint_of(text: &str, origin: &str) -> Result<(Note, u64, TreeHash), NoHead> {
    let unread = |why: String| NoHead {
        size: None,
        root: None,
        why,
    };
    let note = Note::from_bytes(text.as_bytes())
        .map_err(|e| unread(format!("it is no signed note: {e}")))?;
    let checkpoint = Checkpoint::from_bytes(note.text())
        .map_err(|e| unread(format!("it is no checkpoint: {e}")))?;
    let size = checkpoint.size();
    let root = TreeHash::from(*checkpoint.hash());
    if checkpoint.origin() != origin {
        return Err(NoHead {
            size: Some(size),
            root: Some(root),
            why: format!(
                "its origin is {}, not its store's {origin}",
                checkpoint.origin()
            ),
        });
    }
    Ok((note, size, root))
}

/// Whether one of `keys` signed `note` under the key name `origin`; the
/// words why where none did, or where a signature under a given key's
/// name and id does not verify.
fn signed_by(note: &Note, origin: &str, keys: &[HeadKey]) -> Result<(), String> {
    if signer_ids(note, origin, keys)?.is_empty() {
        return Err("no head key that the trusted root gives signed it".into());
    }
    Ok(())
}

/// The key id of each of `keys` that signed `note` under the key name
/// `origin`, none where none did; the words why where a signature under a
/// given key's name and id does not verify.
fn signer_ids(note: &Note, origin: &str, keys: &[HeadKey]) -> Result<Vec<u32>, String> {
    let mut verifiers: Vec<Box<dyn Verifier>> = Vec::new();
    let mut seen: Vec<HeadKey> = Vec::new();
    for key in keys {
        if seen.contains(key) {
            continue;
        }
        seen.push(*key);
        let verifier = StandardVerifier::new(&key.verifier_key(origin))
            .map_err(|e| format!("no verifier key under {origin}: {e}"))?;
        verifiers.push(Box::new(verifier));
    }
    match note.verify(&VerifierList::new(verifiers)) {
        Ok((verified, _)) => Ok(verified.iter().map(|signature| signature.id()).collect()),
        Err(NoteError::UnverifiedNote) => Ok(Vec::new()),
        Err(e) => Err(format!("its signature does not verify: {e}")),
    }
}

/// A store's head answered: its size and root where it reads as a
/// checkpoint, and whether it holds, is unproved or fails, with why. The
/// heads are answered in the order the document holds them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct HeadVerified {
    /// Its checkpoint's size, where it reads as a checkpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    /// Its checkpoint's root, where it reads as a checkpoint.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root: Option<TreeHash>,
    /// Whether it holds, is unproved or fails, with why.
    #[serde(flatten)]
    pub answer: Answer,
}

/// An event held alone answered: its number, the size of its proof, and
/// whether its proof ties its leaf to a head that holds at that size.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct IncludedVerified {
    /// The event's number.
    pub event: u64,
    /// The size of its proof.
    pub size: u64,
    /// Whether its proof ties it to a head that holds, with why.
    #[serde(flatten)]
    pub answer: Answer,
}

/// A store's chain, each of its heads and each event it holds alone,
/// answered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proved {
    /// The chain's answer.
    pub chain: ChainVerified,
    /// Each head's answer, in the document's order.
    pub heads: Vec<HeadVerified>,
    /// Each event held alone's answer, in the document's order.
    pub included: Vec<IncludedVerified>,
}

/// `document`'s chain, heads and events held alone, under the head keys
/// `keys`, each head of the origin that `domain` gives the document
/// (each-stores-log-is-proved-by-a-hash-tree). A signed head holds
/// where the run of events gives its size and its root is the tree's
/// there, and fails where its root is another. A head whose size the run
/// does not give holds where a consistency proof ties it, either way
/// round, to a head that holds; it fails where such a proof does not
/// check, and is unproved where none ties it. The chain fails where the
/// subtrees before its first event give a root that no head of their size
/// holds. An event held alone holds where its inclusion proof ties its
/// leaf to a head that holds at the proof's size.
pub fn proved(document: &Document, domain: &str, keys: &[HeadKey]) -> Proved {
    let Chained { mut chain, roots } = chain_of(document);
    let origin = document.origin(domain);
    let reads: Vec<HeadRead> = document
        .heads
        .iter()
        .map(|text| read_head(text, &origin, keys))
        .collect();

    // Each signed head whose size the run gives, held to its root there.
    let mut answers: Vec<Option<Answer>> = reads
        .iter()
        .map(|read| match (&read.signed, read.size, read.root) {
            (Err(why), _, _) => Some(Answer::Fails(why.clone())),
            (Ok(()), Some(size), Some(root)) => roots.get(&size).map(|given| {
                if *given == root {
                    Answer::Holds
                } else {
                    Answer::Fails(format!(
                        "its root is {root}, and the events give {given} at size {size}"
                    ))
                }
            }),
            (Ok(()), _, _) => Some(Answer::Fails("it is no checkpoint".into())),
        })
        .collect();

    // Each other signed head, tied by a consistency proof to a head that
    // holds, until no more is tied.
    loop {
        let held: Vec<(u64, TreeHash)> = held(&reads, &answers);
        let mut tied = false;
        for (read, answer) in reads.iter().zip(answers.iter_mut()) {
            let (None, Some(size), Some(root)) = (&answer, read.size, read.root) else {
                continue;
            };
            let mut checked = None;
            for proof in &document.consistency {
                for (other, other_root) in &held {
                    let result = if proof.earlier == size && proof.later == *other {
                        consistent(proof, *other_root, root)
                    } else if proof.later == size && proof.earlier == *other {
                        consistent(proof, root, *other_root)
                    } else {
                        continue;
                    };
                    checked = match (checked, result) {
                        (Some(Answer::Fails(why)), _) => Some(Answer::Fails(why)),
                        (_, Err(why)) => Some(Answer::Fails(why)),
                        (_, Ok(())) => Some(Answer::Holds),
                    };
                }
            }
            if checked.is_some() {
                *answer = checked;
                tied = true;
            }
        }
        if !tied {
            break;
        }
    }
    let heads: Vec<HeadVerified> = reads
        .iter()
        .zip(answers)
        .map(|(read, answer)| HeadVerified {
            size: read.size,
            root: read.root,
            answer: answer.unwrap_or_else(|| {
                Answer::Unproved("no consistency proof ties it to a head that holds".into())
            }),
        })
        .collect();
    let held: Vec<(u64, TreeHash)> = heads
        .iter()
        .filter(|h| h.answer.holds())
        .filter_map(|h| Some((h.size?, h.root?)))
        .collect();

    // The subtrees before the first event, held to a head of their size.
    if chain.answer.holds() && chain.before > 0 {
        let root = roots[&chain.before];
        if !held.contains(&(chain.before, root)) {
            chain.at = document.events.first().map(|e| e.number);
            chain.answer = Answer::Fails(format!(
                "no head that holds at size {} has the root {root} of the subtrees before it",
                chain.before
            ));
        }
    }

    // Each event held alone, tied to a head that holds at its proof's size.
    let included = document
        .included
        .iter()
        .map(|alone| {
            let number = alone.event.number;
            let at: Vec<TreeHash> = held
                .iter()
                .filter(|(size, _)| *size == alone.size)
                .map(|(_, root)| *root)
                .collect();
            let answer = if at.is_empty() {
                Answer::Fails(format!("no head that holds is at size {}", alone.size))
            } else {
                included(alone, &at)
            };
            IncludedVerified {
                event: number,
                size: alone.size,
                answer,
            }
        })
        .collect();
    Proved {
        chain,
        heads,
        included,
    }
}

/// The size and root of each head that holds so far.
fn held(reads: &[HeadRead], answers: &[Option<Answer>]) -> Vec<(u64, TreeHash)> {
    reads
        .iter()
        .zip(answers)
        .filter(|(_, answer)| answer.as_ref().is_some_and(Answer::holds))
        .filter_map(|(read, _)| Some((read.size?, read.root?)))
        .collect()
}

/// Whether `proof` ties the head at its later size, of root `later`, to
/// the head at its earlier size, of root `earlier`.
fn consistent(proof: &Consistency, later: TreeHash, earlier: TreeHash) -> Result<(), String> {
    let hashes: Vec<tlog_tiles::Hash> = proof.proof.iter().map(|h| (*h).into()).collect();
    tlog_tiles::check_tree(
        &hashes,
        proof.later,
        later.into(),
        proof.earlier,
        earlier.into(),
    )
    .map_err(|e| {
        format!(
            "the consistency proof from size {} to size {} does not check: {e}",
            proof.earlier, proof.later
        )
    })
}

/// Whether `alone`'s inclusion proof ties its event's leaf to one of the
/// roots `at` of the heads that hold at its size.
fn included(alone: &Included, at: &[TreeHash]) -> Answer {
    let Some(index) = alone.event.number.checked_sub(1) else {
        return Answer::Fails("event 0 is numbered before event 1".into());
    };
    let path: Vec<tlog_tiles::Hash> = alone.path.iter().map(|h| (*h).into()).collect();
    let leaf = leaf(&alone.event);
    let mut why = String::new();
    for root in at {
        match tlog_tiles::check_record(&path, alone.size, (*root).into(), index, leaf.into()) {
            Ok(()) => return Answer::Holds,
            Err(e) => why = e.to_string(),
        }
    }
    Answer::Fails(format!(
        "its inclusion proof at size {} does not check: {why}",
        alone.size
    ))
}

#[cfg(test)]
mod tests;
