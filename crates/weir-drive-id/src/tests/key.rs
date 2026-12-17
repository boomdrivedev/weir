//! A drive's id key, its line and the id derived from it
//! (a-drive-keeps-the-id-it-was-made-with-for-life), and its debug form,
//! which holds no byte of its private half
//! (no-record-of-weirs-holds-a-secret).

use proptest::prelude::*;

use super::{first_key, hex, FIRST_ID, RFC_8032_FIRST};
use crate::{drive_id_of, is_host_drive_id, DriveIdKey};

#[test]
fn key_the_line_of_a_known_key() {
    assert_eq!(
        first_key().line(),
        "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAINdamAGCsQq31Uv+08lkBzoO4XLz2qYjJa8CGmj3B1Ea"
    );
}

#[test]
fn key_the_id_of_a_known_key() {
    let key = first_key();
    assert_eq!(
        key.public()[..4],
        [0xd7, 0x5a, 0x98, 0x01],
        "the public half of RFC 8032's first test key"
    );
    assert_eq!(key.id(), FIRST_ID);
    assert_eq!(drive_id_of(&key.public()), FIRST_ID);
}

proptest! {
    #[test]
    fn key_every_keys_id(seed in any::<[u8; 32]>()) {
        let key = DriveIdKey::from_seed(&seed);
        let id = key.id();
        prop_assert_eq!(&id, &DriveIdKey::from_seed(&seed).id());
        prop_assert_eq!(id.len(), 36);
        let parsed = uuid::Uuid::parse_str(&id).unwrap();
        prop_assert_eq!(parsed.get_version_num(), 5);
        prop_assert_eq!(parsed.get_variant(), uuid::Variant::RFC4122);
        prop_assert_eq!(&parsed.hyphenated().to_string(), &id);
        prop_assert!(
            id.chars().all(|c| c.is_ascii_digit() || c.is_ascii_lowercase() || c == '-'),
            "{} is no drive's id that host.toml takes", id
        );
        prop_assert!(is_host_drive_id(&id), "{} is no host's drive's id", id);
        let written = key.secret_hex();
        prop_assert_eq!(written.as_str(), hex(&seed));
        prop_assert_eq!(DriveIdKey::from_secret_hex(&written), Some(key.clone()));
        prop_assert_eq!(
            DriveIdKey::from_secret_hex(&format!("{}\n", written.as_str())),
            Some(key)
        );
    }
}

#[test]
fn key_ids_that_are_no_host_drives() {
    let cases = [
        (
            "a lower-case UUID of version 8",
            "0193c2a0-7b4c-8d1e-9f2a-3b4c5d6e7f80",
        ),
        (
            "the upper-case form of a host's drive's id",
            &FIRST_ID.to_uppercase(),
        ),
        ("a short id", "0193-c2"),
        ("a word", "host"),
        ("the empty text", ""),
    ];
    for (case, id) in cases {
        assert!(!is_host_drive_id(id), "{case}: {id}");
    }
    assert!(is_host_drive_id(FIRST_ID));
}

#[test]
fn key_an_id_keys_debug_form() {
    use base64::Engine;
    let debug = format!("{:?}", first_key());
    assert_eq!(debug, format!("DriveIdKey({FIRST_ID:?})"));
    let hex = hex(&RFC_8032_FIRST);
    let encodings = [
        hex.clone(),
        hex.to_uppercase(),
        hex[..16].to_string(),
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(RFC_8032_FIRST),
        base64::engine::general_purpose::STANDARD.encode(RFC_8032_FIRST),
        format!("{RFC_8032_FIRST:?}"),
    ];
    for encoding in encodings {
        assert!(!debug.contains(&encoding), "{debug} holds {encoding}");
    }
}
