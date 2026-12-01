//! The host's key, its id, the name it is kept under, and the key an
//! attach and a call take (host-key).

use crate::HostKey;

/// The private half of RFC 8032's first test key, its published test
/// vector, which attaches no host.
pub(crate) const RFC_8032_SECRET: [u8; 32] = [
    0x9d, 0x61, 0xb1, 0x9d, 0xef, 0xfd, 0x5a, 0x60, 0xba, 0x84, 0x4a, 0xf4, 0x92, 0xec, 0x2c, 0xc4,
    0x44, 0x49, 0xc5, 0x69, 0x7b, 0x32, 0x69, 0x19, 0x70, 0x3b, 0xac, 0x03, 0x1c, 0xae, 0x7f, 0x60,
];

/// RFC 8032's first test key.
pub(crate) fn rfc_8032_key() -> HostKey {
    HostKey::from_bytes(&RFC_8032_SECRET)
}

#[test]
fn the_id_of_a_known_key() {
    let key = rfc_8032_key();
    assert_eq!(
        key.public()[..4],
        [0xd7, 0x5a, 0x98, 0x01],
        "the public half of RFC 8032's first test key"
    );
    assert_eq!(key.id(), "hst-21fe31dfa154a261626bf854046fd227");
}

#[test]
fn two_keys_made() {
    let (one, two) = (HostKey::make().unwrap(), HostKey::make().unwrap());
    assert_ne!(one.public(), two.public());
    assert_ne!(one.id(), two.id());
}

#[test]
fn a_keys_debug_form() {
    use base64::Engine;
    let key = rfc_8032_key();
    let debug = format!("{key:?}");
    assert!(
        debug.contains("hst-21fe31dfa154a261626bf854046fd227"),
        "{debug}"
    );
    let hex: String = RFC_8032_SECRET.iter().map(|b| format!("{b:02x}")).collect();
    let encodings = [
        hex.clone(),
        hex.to_uppercase(),
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(RFC_8032_SECRET),
        base64::engine::general_purpose::STANDARD.encode(RFC_8032_SECRET),
        format!("{:?}", RFC_8032_SECRET),
        RFC_8032_SECRET[..8]
            .iter()
            .map(u8::to_string)
            .collect::<Vec<_>>()
            .join(", "),
    ];
    for encoding in encodings {
        assert!(!debug.contains(&encoding), "{debug} holds {encoding}");
    }
    assert!(!debug.contains(&hex[..16]), "{debug}");
}
