//! A drive's id key and the drive's id derived from it
//! (a-drive-keeps-the-id-it-was-made-with-for-life,
//! a-drives-join-holds-its-id-in-the-drive-before-any-write). The key is an
//! Ed25519 key from 32 bytes that its caller gives, and its public half is
//! an OpenSSH `ssh-ed25519` line with no comment. The id is the UUID of
//! version 5 over the key's 32 public bytes, in [`ID_NAMESPACE`], written
//! in lower case: one-way, so the id names the key and the key cannot be
//! found from the id.

use std::fmt;

use ssh_key::private::Ed25519Keypair;
use ssh_key::public::KeyData;
use ssh_key::PublicKey;
use uuid::{Uuid, Variant};
use zeroize::Zeroizing;

/// The namespace of every drive's id: a UUID that weir fixes, so the id of
/// a key is the same wherever it is derived
/// (a-drive-keeps-the-id-it-was-made-with-for-life).
pub const ID_NAMESPACE: Uuid = Uuid::from_u128(0x46cf_be64_2e20_4618_bea5_d19f_7f1f_8692);

/// The version of every drive's id: RFC 9562's UUID of a name hashed with
/// SHA-1. The cloud makes its ids of version 8, so the version tells a
/// host's drive's id from the cloud's.
const ID_VERSION: usize = 5;

/// A drive's id key. Its private half is wiped from memory when it is
/// dropped, and its debug form shows its drive's id alone
/// (no-record-of-weirs-holds-a-secret).
#[derive(Clone)]
pub struct DriveIdKey(Ed25519Keypair);

impl DriveIdKey {
    /// The id key whose private half is the 32 bytes `seed`, which its
    /// caller gives: the crate reads no random source.
    pub fn from_seed(seed: &[u8; 32]) -> DriveIdKey {
        DriveIdKey(Ed25519Keypair::from_seed(seed))
    }

    /// The key's 32-byte public half.
    pub fn public(&self) -> [u8; 32] {
        self.0.public.0
    }

    /// The key's public half as an OpenSSH public key, with no comment.
    pub fn public_key(&self) -> PublicKey {
        PublicKey::new(KeyData::Ed25519(self.0.public), "")
    }

    /// The key's public half as one OpenSSH line: `ssh-ed25519`, a space
    /// and the base64 of the key's data, with no comment.
    pub fn line(&self) -> String {
        weir_sign::key_line(&self.public_key())
    }

    /// The id of the key's drive (a-drive-keeps-the-id-it-was-made-with-for-life).
    pub fn id(&self) -> String {
        drive_id_of(&self.public())
    }

    /// The private half as 64 lowercase hex digits, the form the host's
    /// credential store keeps, in memory that is wiped when dropped.
    pub fn secret_hex(&self) -> Zeroizing<String> {
        let mut text = Zeroizing::new(String::with_capacity(64));
        let private: &[u8; 32] = self.0.private.as_ref();
        for byte in private {
            text.push(char::from_digit(u32::from(byte >> 4), 16).unwrap_or('0'));
            text.push(char::from_digit(u32::from(byte & 0xf), 16).unwrap_or('0'));
        }
        text
    }

    /// The key whose private half is the 64 hex digits of `text`, less the
    /// end of its line, or `None` where `text` is not 64 hex digits.
    pub fn from_secret_hex(text: &str) -> Option<DriveIdKey> {
        let text = text.trim_end_matches(['\n', '\r']);
        if text.len() != 64 {
            return None;
        }
        let mut bytes = Zeroizing::new([0u8; 32]);
        for (index, pair) in text.as_bytes().chunks(2).enumerate() {
            let digit = |b: u8| char::from(b).to_digit(16);
            let (high, low) = (digit(pair[0])?, digit(pair[1])?);
            bytes[index] = u8::try_from(high * 16 + low).ok()?;
        }
        Some(DriveIdKey::from_seed(&bytes))
    }

    /// The key as `ssh-key`'s Ed25519 key pair, which signs in the process.
    pub(crate) fn keypair(&self) -> &Ed25519Keypair {
        &self.0
    }
}

impl PartialEq for DriveIdKey {
    /// Whether the two are the same key.
    fn eq(&self, other: &DriveIdKey) -> bool {
        self.public() == other.public()
    }
}

impl Eq for DriveIdKey {}

impl fmt::Debug for DriveIdKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("DriveIdKey").field(&self.id()).finish()
    }
}

/// The id of the drive whose id key's public half is `public`: the UUID of
/// version 5 of RFC 9562 over those 32 bytes in [`ID_NAMESPACE`], in lower
/// case (a-drive-keeps-the-id-it-was-made-with-for-life).
pub fn drive_id_of(public: &[u8; 32]) -> String {
    Uuid::new_v5(&ID_NAMESPACE, public).hyphenated().to_string()
}

/// Whether `text` is a host's drive's id: the 36 lower-case characters of
/// a UUID of version 5 and of RFC 9562's variant, as [`drive_id_of`] writes
/// it. An id that the cloud makes, of version 8, is none.
pub fn is_host_drive_id(text: &str) -> bool {
    Uuid::try_parse(text).is_ok_and(|id| {
        id.get_version_num() == ID_VERSION
            && id.get_variant() == Variant::RFC4122
            && id.hyphenated().to_string() == text
    })
}
