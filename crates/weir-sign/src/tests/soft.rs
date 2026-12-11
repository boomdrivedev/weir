//! The tests' keys: security keys of both types made in software from a
//! seed, signing as an authenticator does with the flags a test chooses,
//! and plain `ssh-ed25519` keys for the refusals. Each signature is
//! written byte by byte in OpenSSH's format (PROTOCOL.sshsig,
//! PROTOCOL.u2f), as `ssh-keygen -Y sign` writes it.

use std::path::{Path, PathBuf};

use base64::Engine as _;
use ed25519_dalek::Signer as _;
use sha2::{Digest as _, Sha256};
use ssh_key::public::{Ed25519PublicKey, KeyData, SkEcdsaSha2NistP256, SkEd25519};
use ssh_key::{HashAlg, PublicKey, SshSig};

/// The flags of a signature made with its person present.
pub const PRESENT: u8 = 0x01;
/// The flags of a signature made with no one present.
pub const ABSENT: u8 = 0x00;

/// The application that a security key made by `ssh-keygen -t
/// ed25519-sk` or `-t ecdsa-sk` names.
const APPLICATION: &str = "ssh:";

/// The signature counter of every signature the tests make.
const COUNTER: u32 = 1;

/// The type of a key made in software.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Made {
    /// A plain key, `ssh-ed25519`.
    Plain,
    /// A security key, `sk-ssh-ed25519@openssh.com`.
    Ed25519Sk,
    /// A security key, `sk-ecdsa-sha2-nistp256@openssh.com`.
    EcdsaSk,
}

/// A key made in software from a seed, signing with the flags it holds.
#[derive(Clone, Copy, Debug)]
pub struct SoftKey {
    made: Made,
    seed: u8,
    flags: u8,
}

impl SoftKey {
    /// A key of type `made` from `seed`, from 1 to 254, signing with its
    /// person present.
    pub fn new(made: Made, seed: u8) -> SoftKey {
        assert!((1..=254).contains(&seed), "a seed from 1 to 254");
        SoftKey {
            made,
            seed,
            flags: PRESENT,
        }
    }

    /// The same key, signing with the flags `flags`.
    pub fn with_flags(self, flags: u8) -> SoftKey {
        SoftKey { flags, ..self }
    }

    fn ed25519(&self) -> ed25519_dalek::SigningKey {
        ed25519_dalek::SigningKey::from_bytes(&[self.seed; 32])
    }

    fn ecdsa(&self) -> p256::ecdsa::SigningKey {
        p256::ecdsa::SigningKey::from_bytes(&[self.seed; 32].into()).unwrap()
    }

    /// The key's public half, with no comment.
    pub fn public_key(&self) -> PublicKey {
        let data = match self.made {
            Made::Plain => {
                KeyData::Ed25519(Ed25519PublicKey(self.ed25519().verifying_key().to_bytes()))
            }
            Made::Ed25519Sk => KeyData::SkEd25519(SkEd25519::new(
                Ed25519PublicKey(self.ed25519().verifying_key().to_bytes()),
                APPLICATION,
            )),
            Made::EcdsaSk => KeyData::SkEcdsaSha2NistP256(SkEcdsaSha2NistP256::new(
                self.ecdsa().verifying_key().to_encoded_point(false),
                APPLICATION,
            )),
        };
        PublicKey::new(data, "")
    }

    /// Writes the key's public half, with `comment`, to `<dir>/<name>.pub`,
    /// and gives the path of its private half, `<dir>/<name>`, which no
    /// test writes.
    pub fn write(&self, dir: &Path, name: &str, comment: &str) -> PathBuf {
        let path = dir.join(name);
        let mut key = self.public_key();
        key.set_comment(comment);
        std::fs::write(
            crate::public_key_path(&path),
            key.to_openssh().unwrap() + "\n",
        )
        .unwrap();
        path
    }

    /// The armored SSH signature of `act` in `namespace`, hashed with
    /// SHA-512.
    pub fn sign(&self, namespace: &str, act: &[u8]) -> String {
        self.sign_hashed(namespace, HashAlg::Sha512, act)
    }

    /// The armored SSH signature of `act` in `namespace`, hashed with
    /// `hash`.
    pub fn sign_hashed(&self, namespace: &str, hash: HashAlg, act: &[u8]) -> String {
        let signed = SshSig::signed_data(namespace, hash, act).unwrap();
        let mut inner = Vec::new();
        match self.made {
            Made::Plain => {
                put_string(&mut inner, b"ssh-ed25519");
                put_string(&mut inner, &self.ed25519().sign(&signed).to_bytes());
            }
            Made::Ed25519Sk => {
                put_string(&mut inner, b"sk-ssh-ed25519@openssh.com");
                let signature = self.ed25519().sign(&self.authenticated(&signed));
                put_string(&mut inner, &signature.to_bytes());
                self.put_flags_and_counter(&mut inner);
            }
            Made::EcdsaSk => {
                put_string(&mut inner, b"sk-ecdsa-sha2-nistp256@openssh.com");
                let signature: p256::ecdsa::Signature =
                    self.ecdsa().sign(&self.authenticated(&signed));
                let (r, s) = signature.split_bytes();
                let mut ecdsa = Vec::new();
                put_mpint(&mut ecdsa, &r);
                put_mpint(&mut ecdsa, &s);
                put_string(&mut inner, &ecdsa);
                self.put_flags_and_counter(&mut inner);
            }
        }
        envelope(&self.public_key(), namespace, hash, &inner)
    }

    /// What an authenticator signs over `signed`: the application's hash,
    /// the flags, the counter and the hash of `signed`.
    fn authenticated(&self, signed: &[u8]) -> Vec<u8> {
        let mut data = Sha256::digest(APPLICATION.as_bytes()).to_vec();
        self.put_flags_and_counter(&mut data);
        data.extend_from_slice(&Sha256::digest(signed));
        data
    }

    fn put_flags_and_counter(&self, out: &mut Vec<u8>) {
        out.push(self.flags);
        out.extend_from_slice(&COUNTER.to_be_bytes());
    }
}

/// An armored SSH signature by `key` in `namespace`, hashed with `hash`,
/// that wraps the signature `inner`.
pub fn envelope(key: &PublicKey, namespace: &str, hash: HashAlg, inner: &[u8]) -> String {
    let mut blob = b"SSHSIG".to_vec();
    blob.extend_from_slice(&1u32.to_be_bytes());
    put_string(&mut blob, &key.to_bytes().unwrap());
    put_string(&mut blob, namespace.as_bytes());
    put_string(&mut blob, b"");
    put_string(&mut blob, hash.as_str().as_bytes());
    put_string(&mut blob, inner);
    let encoded = base64::engine::general_purpose::STANDARD.encode(blob);
    let mut text = String::from("-----BEGIN SSH SIGNATURE-----\n");
    for line in encoded.as_bytes().chunks(70) {
        text.push_str(std::str::from_utf8(line).unwrap());
        text.push('\n');
    }
    text.push_str("-----END SSH SIGNATURE-----\n");
    text
}

/// Appends `bytes` to `out` as an SSH string: its length, then itself.
pub fn put_string(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&u32::try_from(bytes.len()).unwrap().to_be_bytes());
    out.extend_from_slice(bytes);
}

/// Appends a scalar's big-endian bytes to `out` as an SSH mpint.
fn put_mpint(out: &mut Vec<u8>, scalar: &[u8]) {
    let start = scalar
        .iter()
        .position(|byte| *byte != 0)
        .unwrap_or(scalar.len());
    let mut bytes = Vec::new();
    if scalar.get(start).is_some_and(|byte| byte & 0x80 != 0) {
        bytes.push(0);
    }
    bytes.extend_from_slice(&scalar[start..]);
    put_string(out, &bytes);
}
