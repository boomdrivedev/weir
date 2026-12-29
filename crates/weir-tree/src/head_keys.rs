//! The keys that a cloud has signed heads with, as it serves them, and the
//! order in which they count (each-stores-log-is-proved-by-a-hash-tree).
//!
//! A cloud serves its keys as text, a line each: the current key first,
//! each earlier one after it. [`HeadKeys::served`] reads them all or none.
//!
//! An earlier key stops counting by the ledger's own order, and never by a
//! time: once a head signed by a later key stands in a ledger, no head
//! after it counts by an earlier key, and what stood before it goes on
//! counting. [`HeadOrder`] holds that rule, for every tool that reads a
//! ledger's heads. Who signed a head is the listed key whose signature
//! verified, never a key that the head's note names
//! (who-signed-is-read-from-the-key).

use signed_note::{Note, Signature};

use crate::{checkpoint_of, signer_ids, HeadKey, TreeHash};

/// The keys that a cloud has signed heads with: the current one first,
/// each earlier one after it. It holds one key or more, each once.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadKeys(Vec<HeadKey>);

/// A head that a listed key signed: its checkpoint's size and root, and
/// the key, the latest of them where several signed it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SignedHead {
    /// Its checkpoint's size.
    pub size: u64,
    /// Its checkpoint's root.
    pub root: TreeHash,
    /// The listed key that signed it.
    pub key: HeadKey,
}

impl HeadKeys {
    /// The keys that the served text `text` writes, a line each as
    /// [`HeadKey::served`] reads it, with or without the last newline. A
    /// line that does not read refuses the whole text, naming the line by
    /// its number from 1 and why. A key written twice keeps its first
    /// place.
    pub fn served(text: &str) -> Result<HeadKeys, String> {
        let mut keys = Vec::new();
        let lines = text.strip_suffix('\n').unwrap_or(text).split('\n');
        for (at, line) in lines.enumerate() {
            let key = HeadKey::served(line).map_err(|why| format!("its line {}: {why}", at + 1))?;
            if !keys.contains(&key) {
                keys.push(key);
            }
        }
        Ok(HeadKeys(keys))
    }

    /// The keys, the current one first.
    pub fn keys(&self) -> &[HeadKey] {
        &self.0
    }

    /// The current key.
    pub fn current(&self) -> HeadKey {
        self.0[0]
    }

    /// `text`, a head of the origin `origin`, read as
    /// [`read_head`](crate::read_head) reads it, with the listed key that
    /// signed it, or the words why it counts for nothing. Where no listed
    /// key signed it, they name each key that its signatures name. This
    /// alone does not say that an earlier key still counts for it, which
    /// [`HeadOrder`] does.
    pub fn read(&self, text: &str, origin: &str) -> Result<SignedHead, String> {
        self.placed(text, origin).map(|(_, head)| head)
    }

    /// The order in which the keys count for the heads of one ledger, from
    /// its first.
    pub fn order(&self) -> HeadOrder<'_> {
        HeadOrder {
            keys: self,
            latest: None,
        }
    }

    /// [`HeadKeys::read`], with the key's place in the list.
    fn placed(&self, text: &str, origin: &str) -> Result<(usize, SignedHead), String> {
        let (note, size, root) = checkpoint_of(text, origin).map_err(|read| read.why)?;
        let ids = signer_ids(&note, origin, &self.0)?;
        let signer = self
            .0
            .iter()
            .enumerate()
            .find(|(_, key)| ids.contains(&key.id(origin)));
        let Some((place, key)) = signer else {
            return Err(format!(
                "its signature is by {}, which the list of head keys does not hold",
                named(&note)
            ));
        };
        let key = *key;
        Ok((place, SignedHead { size, root, key }))
    }
}

/// The keys that the signatures of `note` name, by name and key id.
fn named(note: &Note) -> String {
    let bytes = note.to_bytes();
    let text = String::from_utf8_lossy(&bytes);
    let signatures = text.rsplit_once("\n\n").map_or("", |(_, lines)| lines);
    let keys: Vec<String> = signatures
        .lines()
        .filter_map(|line| Signature::from_bytes(line.as_bytes()).ok())
        .map(|signature| format!("the key {}+{:08x}", signature.name(), signature.id()))
        .collect();
    keys.join(" and ")
}

/// The one rule of where an earlier key stops counting, over the heads of
/// one ledger. Its caller gives it each head in the ledger's order, of any
/// store, and it answers whether the head counts.
#[derive(Clone, Debug)]
pub struct HeadOrder<'a> {
    keys: &'a HeadKeys,
    /// The place of the latest key that signed a head so far.
    latest: Option<usize>,
}

impl HeadOrder<'_> {
    /// The next head of the ledger, `text`, of the origin `origin`: read as
    /// [`HeadKeys::read`] reads it, or the words why it counts for nothing.
    /// It counts for nothing too where a head before it is signed by a
    /// later key than its own. A head that counts for nothing moves no
    /// key's end.
    pub fn next(&mut self, text: &str, origin: &str) -> Result<SignedHead, String> {
        let (place, head) = self.keys.placed(text, origin)?;
        if let Some(latest) = self.latest.filter(|latest| *latest < place) {
            return Err(format!(
                "its signature is by the earlier key {}, and a head signed by the later key {} stands before it in the ledger",
                head.key.line(),
                self.keys.0[latest].line()
            ));
        }
        self.latest = Some(place);
        Ok(head)
    }
}
