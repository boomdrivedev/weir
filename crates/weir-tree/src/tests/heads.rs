//! Each signed head read as a checkpoint of its store under a given key,
//! and each head key's verifier key and served line.

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use sha2::{Digest as _, Sha256};
use signed_note::Note;

use super::{head, signed, signer, stage, OTHER, STAGE, TIMBER};
use crate::{read_head, signed_by, HeadKey, HeadRead, TreeHash};

#[test]
fn head_of_a_given_key_is_signed() {
    let root = TreeHash([3; 32]);
    let text = head(TIMBER, 3, root, STAGE);
    assert!(
        text.contains("\n\n— example.dev/TimberStore/timber_d1 "),
        "{text}"
    );
    let read = read_head(&text, TIMBER, &[signer(OTHER, TIMBER).0, stage()]);
    assert_eq!(
        read,
        HeadRead {
            size: Some(3),
            root: Some(root),
            signed: Ok(())
        }
    );
    // A key given twice is one verifier.
    assert_eq!(read_head(&text, TIMBER, &[stage(), stage()]).signed, Ok(()));
}

#[test]
fn head_of_another_key_fails() {
    let text = head(TIMBER, 3, TreeHash([3; 32]), OTHER);
    let read = read_head(&text, TIMBER, &[stage()]);
    assert_eq!(read.size, Some(3));
    assert_eq!(
        read.signed,
        Err("no head key that the trusted root gives signed it".into())
    );
    assert_eq!(read_head(&text, TIMBER, &[]).signed, read.signed);
    // A signature under the given key's name and id that does not
    // verify fails too.
    let good = head(TIMBER, 3, TreeHash([3; 32]), STAGE);
    let line = good.lines().last().unwrap();
    let mut bytes = STANDARD.decode(line.rsplit(' ').next().unwrap()).unwrap();
    bytes[10] ^= 1;
    let bad = format!(
        "{}— {TIMBER} {}\n",
        &good[..good.len() - line.len() - 1],
        STANDARD.encode(bytes)
    );
    assert_ne!(bad, good);
    let read = read_head(&bad, TIMBER, &[stage()]);
    assert!(
        read.signed
            .as_ref()
            .unwrap_err()
            .starts_with("its signature does not verify"),
        "{read:?}"
    );
}

#[test]
fn head_of_another_store_fails() {
    let notes = "example.dev/NotesStore/notes_d1";
    let text = head(notes, 2, TreeHash([4; 32]), STAGE);
    let read = read_head(&text, TIMBER, &[stage(), signer(STAGE, notes).0]);
    assert_eq!(read.size, Some(2));
    assert_eq!(
        read.signed,
        Err(format!("its origin is {notes}, not its store's {TIMBER}"))
    );
}

#[test]
fn head_with_no_checkpoint_fails() {
    let no_size = signed(&format!("{TIMBER}\n"), STAGE, TIMBER);
    let read = read_head(&no_size, TIMBER, &[stage()]);
    assert_eq!(read.size, None);
    assert!(
        read.signed
            .as_ref()
            .unwrap_err()
            .starts_with("it is no checkpoint"),
        "{read:?}"
    );
    let unsigned = format!("{TIMBER}\n3\n{}\n", STANDARD.encode([3; 32]));
    let read = read_head(&unsigned, TIMBER, &[stage()]);
    assert!(
        read.signed
            .as_ref()
            .unwrap_err()
            .starts_with("it is no signed note"),
        "{read:?}"
    );
}

#[test]
fn head_verifier_key_is_the_clouds_vector() {
    // The local stage's vector, `vectors[0]`, in the cloud's test
    // workers/control-plane/test/store/tree-head.test.ts: the seed that
    // the secret `local` derives, and its key's served line, which
    // OpenSSL computed apart from the cloud's code. The vector's origin
    // is the cloud's own, so the key is held under the tests' origin, to
    // the key id that C2SP signed note's formula gives there.
    let origin = "example.dev/NotesStore/notes_7c9e6679-7425-40de-944b-e07fc1f90ae7";
    let seed = "d59b59727c4b742d77b543fa637ef262b20dc2233aab4b64d13b6540214f3cc6";
    let line = "AX8jjWR1nVV/kJTZiZ+he/POZnBVf/C63yeHFy4zT9Pi";
    // The public key in the trusted root's form: the served line's key,
    // after its algorithm's byte.
    let public = STANDARD.decode(line).unwrap();
    assert_eq!(public[0], 1);
    let given = STANDARD.encode(&public[1..]);
    assert_eq!(given, "fyONZHWdVX+QlNmJn6F7885mcFV/8LrfJ4cXLjNP0+I=");
    let key = HeadKey::parse(&given).unwrap();
    assert_eq!(HeadKey::served(line), Ok(key));
    // The key id: the first four bytes of the SHA-256 of the key name, a
    // newline, the algorithm's byte and the key.
    let id = Sha256::digest([origin.as_bytes(), b"\n", &public].concat());
    let id = format!("{:02x}{:02x}{:02x}{:02x}", id[0], id[1], id[2], id[3]);
    assert_eq!(key.verifier_key(origin), format!("{origin}+{id}+{line}"));
    let seed: [u8; 32] = TreeHash::parse(seed).unwrap().0;
    assert_eq!(signer(seed, origin).0, key);
    // A head that the vector's key signs under its origin is signed.
    let text = head(origin, 8, TreeHash([5; 32]), seed);
    assert_eq!(read_head(&text, origin, &[key]).signed, Ok(()));
    assert!(
        HeadKey::parse("fyONZHWdVX+QlNmJn6F7885mcFV/8LrfJ4cXLjNP0w==")
            .unwrap_err()
            .contains("is 31 bytes")
    );
    assert!(HeadKey::parse("no key").unwrap_err().contains("no base64"));
}

#[test]
fn head_key_served_reads_only_its_form() {
    // The vector's key, after the byte 1.
    let key = STANDARD
        .decode("AX8jjWR1nVV/kJTZiZ+he/POZnBVf/C63yeHFy4zT9Pi")
        .unwrap();
    assert!(HeadKey::served(&STANDARD.encode(&key)).is_ok());
    assert!(HeadKey::served("no key")
        .unwrap_err()
        .contains("is no base64"));
    let short = HeadKey::served(&STANDARD.encode(&key[..32])).unwrap_err();
    assert!(short.contains("holds a key of 31 bytes"), "{short}");
    let other = [&[2u8][..], &key[1..]].concat();
    let other = HeadKey::served(&STANDARD.encode(other)).unwrap_err();
    assert!(other.contains("starts with the byte 2"), "{other}");
    let none = HeadKey::served("").unwrap_err();
    assert!(none.contains("holds no byte"), "{none}");
    // The trusted root's 32 bytes alone are not the served line.
    let bare = HeadKey::served(&STANDARD.encode(&key[1..])).unwrap_err();
    assert!(bare.contains("starts with the byte 127"), "{bare}");
}

#[test]
fn head_signed_note_reference_verifies() {
    // golang.org/x/mod/sumdb/note's documentation, its "Example", in
    // note.go at golang/mod dd05bf97a6a54cf56aa036c08db133ac4aff65cc
    // (BSD-3-Clause), as the cloud's test
    // workers/control-plane/test/store/tree-head.test.ts copies it: the
    // signed note and the verifier key, whose key id, c74f20a3, holds the
    // key id's formula.
    let msg = "If you think cryptography is the answer to your problem,\n\
               then you don't know what your problem is.\n\
               \n\
               — PeterNeumann x08go/ZJkuBS9UG/SffcvIAQxVBtiFupLLr8pAcElZInNIuGUgYN1FFYC2pZSNXgKvqfqdngotpRZb6KE6RyyBwJnAM=\n";
    let vkey = "PeterNeumann+c74f20a3+ARpc2QcUPDhMQegwxbzhKqiBfsVkmqq/LDE4izWy10TW";
    let (name, rest) = vkey.split_once('+').unwrap();
    let key = HeadKey::parse(
        &STANDARD.encode(&STANDARD.decode(rest.split_once('+').unwrap().1).unwrap()[1..]),
    )
    .unwrap();
    assert_eq!(key.verifier_key(name), vkey);
    let note = Note::from_bytes(msg.as_bytes()).unwrap();
    assert_eq!(signed_by(&note, name, &[key]), Ok(()));
    assert_eq!(
        signed_by(&note, name, &[stage()]),
        Err("no head key that the trusted root gives signed it".into())
    );
}
