//! A cloud's served keys, one line or several, and the order in which they
//! count for the heads of a ledger.

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;

use super::{head, signer, OTHER, STAGE};
use crate::{HeadKey, HeadKeys, SignedHead, TreeHash};

/// The origin of the tests' heads.
const NOTES: &str = "example.dev/NotesStore/notes_d1";

/// The origin of a head of another store.
const LISTS: &str = "example.dev/ListsStore/lists_d1";

/// The seed of a key that no list of the tests holds.
const UNLISTED: [u8; 32] = [5; 32];

/// The key of `seed`.
fn key(seed: [u8; 32]) -> HeadKey {
    signer(seed, NOTES).0
}

/// The served line of the key of `seed`, written apart from the crate's.
fn line(seed: [u8; 32]) -> String {
    let public = ed25519_dalek::SigningKey::from_bytes(&seed).verifying_key();
    STANDARD.encode([&[1u8][..], public.as_bytes()].concat())
}

/// The list of a cloud whose current key is [`OTHER`]'s and whose earlier
/// one is [`STAGE`]'s.
fn two() -> HeadKeys {
    HeadKeys::served(&format!("{}\n{}\n", line(OTHER), line(STAGE))).unwrap()
}

/// The root of each head of the tests.
const ROOT: TreeHash = TreeHash([3; 32]);

/// A head of `origin` at `size` that `seed` signs.
fn at(origin: &str, size: u64, seed: [u8; 32]) -> String {
    head(origin, size, ROOT, seed)
}

/// The head at `size` that `seed` signed, as it counts.
fn counted(size: u64, seed: [u8; 32]) -> Result<SignedHead, String> {
    Ok(SignedHead {
        size,
        root: ROOT,
        key: key(seed),
    })
}

#[test]
fn heads_by_two_keys_in_order_count() {
    let keys = two();
    assert_eq!(keys.keys(), [key(OTHER), key(STAGE)]);
    assert_eq!(keys.current(), key(OTHER));
    let mut order = keys.order();
    for (size, seed) in [(1, STAGE), (2, STAGE), (3, OTHER), (4, OTHER)] {
        assert_eq!(
            order.next(&at(NOTES, size, seed), NOTES),
            counted(size, seed)
        );
    }
}

#[test]
fn head_by_the_earlier_key_after_the_later_counts_for_nothing() {
    let keys = two();
    let mut order = keys.order();
    assert_eq!(order.next(&at(NOTES, 1, STAGE), NOTES), counted(1, STAGE));
    // The later key's head is of another store of the same ledger.
    assert!(order.next(&at(LISTS, 1, OTHER), LISTS).is_ok());
    let why = order.next(&at(NOTES, 2, STAGE), NOTES).unwrap_err();
    for part in [
        format!("by the earlier key {}", line(STAGE)),
        format!("by the later key {}", line(OTHER)),
    ] {
        assert!(why.contains(&part), "{why}");
    }
    assert_eq!(order.next(&at(NOTES, 3, OTHER), NOTES), counted(3, OTHER));
}

#[test]
fn one_line_is_one_key() {
    for text in [line(STAGE), format!("{}\n", line(STAGE))] {
        let keys = HeadKeys::served(&text).unwrap();
        assert_eq!(keys.keys(), [key(STAGE)]);
        assert_eq!(
            keys.order().next(&at(NOTES, 1, STAGE), NOTES),
            counted(1, STAGE)
        );
    }
}

#[test]
fn head_by_an_unlisted_key_counts_for_nothing() {
    let keys = two();
    let mut order = keys.order();
    let text = at(NOTES, 1, UNLISTED);
    let why = order.next(&text, NOTES).unwrap_err();
    let verifier = key(UNLISTED).verifier_key(NOTES);
    let named = verifier.rsplit_once('+').unwrap().0;
    assert!(why.contains(&format!("by the key {named}, ")), "{why}");
    assert_eq!(keys.read(&text, NOTES), Err(why));
    // It ends no key.
    assert_eq!(order.next(&at(NOTES, 2, STAGE), NOTES), counted(2, STAGE));
}

#[test]
fn a_line_that_does_not_read_refuses_the_list() {
    let (first, second) = (line(OTHER), line(STAGE));
    for (text, at) in [
        (String::new(), 1),
        (format!("no key\n{second}\n"), 1),
        (format!("{first}\nno key\n"), 2),
        (format!("{first}\n\n{second}\n"), 2),
        (format!("{first}\n{second}\n\n"), 3),
        (format!("{first}\r\n{second}\r\n"), 1),
    ] {
        let why = HeadKeys::served(&text).unwrap_err();
        assert!(why.starts_with(&format!("its line {at}: ")), "{why}");
    }
}

#[test]
fn a_key_served_twice_keeps_its_first_place() {
    let text = format!("{0}\n{1}\n{0}\n", line(OTHER), line(STAGE));
    assert_eq!(HeadKeys::served(&text), Ok(two()));
}
