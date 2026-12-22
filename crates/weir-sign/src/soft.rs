//! Keys made in software for tests, behind the feature `soft` alone, which
//! a crate takes in its dev-dependencies: security keys of both types made
//! from a seed, signing as an authenticator does with the flags a test
//! chooses,
//! passkeys signing as a browser's passkey does, plain `ssh-ed25519` keys
//! signing as `ssh-keygen` does with no touch, and plain
//! `ecdsa-sha2-nistp256` keys, of a type that is refused. Each signature
//! is written byte by byte in OpenSSH's format (PROTOCOL.sshsig,
//! PROTOCOL.u2f), as `ssh-keygen -Y sign` writes a key's and a page
//! writes a passkey's, with no call to the code under test. A seed signs
//! no real act (no-credential-in-the-repository).

use std::path::{Path, PathBuf};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use ed25519_dalek::Signer as _;
use sha2::{Digest as _, Sha256};
use ssh_key::public::{EcdsaPublicKey, Ed25519PublicKey, KeyData, SkEcdsaSha2NistP256, SkEd25519};
use ssh_key::{HashAlg, PublicKey, SshSig};

/// The flags of a signature made with its person present.
pub const PRESENT: u8 = 0x01;
/// The flags of a signature made with no one present.
pub const ABSENT: u8 = 0x00;

/// The application that a security key made by `ssh-keygen -t
/// ed25519-sk` or `-t ecdsa-sk` names.
const APPLICATION: &str = "ssh:";

/// The address that the tests' passkeys are bound to, their keys'
/// application.
pub const ADDRESS: &str = "drive.example";

/// The algorithm of a passkey's signature in OpenSSH's form.
const WEBAUTHN: &str = "webauthn-sk-ecdsa-sha2-nistp256@openssh.com";

/// The signature counter of every signature the tests make.
const COUNTER: u32 = 1;

/// The type of a key made in software.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Made {
    /// A plain key, `ssh-ed25519`, whose signature carries no flags.
    Plain,
    /// A plain key of the curve P-256, `ecdsa-sha2-nistp256`, of a type
    /// that does not sign a person's act, whose signature carries no
    /// flags.
    Ecdsa,
    /// A security key, `sk-ssh-ed25519@openssh.com`.
    Ed25519Sk,
    /// A security key, `sk-ecdsa-sha2-nistp256@openssh.com`.
    EcdsaSk,
    /// A passkey: an `sk-ecdsa-sha2-nistp256@openssh.com` key whose
    /// application is [`ADDRESS`], signing as a browser's passkey does, in
    /// OpenSSH's webauthn form.
    Passkey,
}

/// The parts of a passkey's signature that a test sets, to make a
/// signature of any kind. By default, what a page writes from a browser's
/// passkey: the client data of `webauthn.get` whose challenge is the
/// signed data of the act and whose origin is the address's, the same
/// origin in the signature, no extensions, nothing added or trailing, and
/// the ECDSA signature's `s` the lower of the two.
#[derive(Clone, Debug)]
pub struct Assertion {
    /// The client data's type.
    pub kind: String,
    /// The bytes whose base64url the client data names as its challenge,
    /// the signed data of the act where none.
    pub challenge: Option<Vec<u8>>,
    /// The client data's origin.
    pub client_origin: String,
    /// The signature's origin field.
    pub origin: String,
    /// The authenticator's extensions.
    pub extensions: Vec<u8>,
    /// Text added to the end of the client data after the passkey signed
    /// it.
    pub added: String,
    /// Bytes written after the signature's last field.
    pub trailing: Vec<u8>,
    /// Whether the ECDSA signature's `s` is written as the curve's order
    /// less `s`.
    pub order_less_s: bool,
    /// The key that the envelope names, the passkey's own where none.
    pub named: Option<PublicKey>,
}

impl Default for Assertion {
    fn default() -> Self {
        Assertion {
            kind: "webauthn.get".to_owned(),
            challenge: None,
            client_origin: format!("https://{ADDRESS}"),
            origin: format!("https://{ADDRESS}"),
            extensions: Vec::new(),
            added: String::new(),
            trailing: Vec::new(),
            order_less_s: false,
            named: None,
        }
    }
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
            Made::Ecdsa => KeyData::Ecdsa(EcdsaPublicKey::NistP256(
                self.ecdsa().verifying_key().to_encoded_point(false),
            )),
            Made::Ed25519Sk => KeyData::SkEd25519(SkEd25519::new(
                Ed25519PublicKey(self.ed25519().verifying_key().to_bytes()),
                APPLICATION,
            )),
            Made::EcdsaSk => KeyData::SkEcdsaSha2NistP256(SkEcdsaSha2NistP256::new(
                self.ecdsa().verifying_key().to_encoded_point(false),
                APPLICATION,
            )),
            Made::Passkey => KeyData::SkEcdsaSha2NistP256(SkEcdsaSha2NistP256::new(
                self.ecdsa().verifying_key().to_encoded_point(false),
                ADDRESS,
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
        if self.made == Made::Passkey {
            return self.sign_passkey(namespace, hash, act, &Assertion::default());
        }
        let signed = SshSig::signed_data(namespace, hash, act).unwrap();
        let mut inner = Vec::new();
        match self.made {
            Made::Passkey => unreachable!("a passkey signs in its own form"),
            Made::Plain => {
                put_string(&mut inner, b"ssh-ed25519");
                put_string(&mut inner, &self.ed25519().sign(&signed).to_bytes());
            }
            Made::Ecdsa => {
                // The ECDSA signature over the SHA-256 of the signed data,
                // as `ssh-keygen` writes a nistp256 key's: `mpint r` and
                // `mpint s`, and no flags.
                put_string(&mut inner, b"ecdsa-sha2-nistp256");
                let signature: p256::ecdsa::Signature = self.ecdsa().sign(&signed);
                let (r, s) = signature.split_bytes();
                let mut ecdsa = Vec::new();
                put_mpint(&mut ecdsa, &r);
                put_mpint(&mut ecdsa, &s);
                put_string(&mut inner, &ecdsa);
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

    /// The armored SSH signature of `act` in `namespace`, hashed with
    /// SHA-512, that a passkey makes with `assertion`'s parts.
    pub fn sign_as(&self, namespace: &str, act: &[u8], assertion: &Assertion) -> String {
        assert_eq!(self.made, Made::Passkey, "only a passkey signs as one");
        self.sign_passkey(namespace, HashAlg::Sha512, act, assertion)
    }

    /// A passkey's signature in OpenSSH's webauthn form (PROTOCOL.u2f,
    /// `ssh-ecdsa-sk.c`): the client data that the browser signs, then
    /// the ECDSA signature over the address's hash, the flags, the
    /// counter, the extensions and the client data's hash.
    fn sign_passkey(
        &self,
        namespace: &str,
        hash: HashAlg,
        act: &[u8],
        assertion: &Assertion,
    ) -> String {
        let signed = SshSig::signed_data(namespace, hash, act).unwrap();
        let challenge = assertion.challenge.as_deref().unwrap_or(&signed);
        let mut client_data = format!(
            r#"{{"type":"{}","challenge":"{}","origin":"{}","crossOrigin":false}}"#,
            assertion.kind,
            URL_SAFE_NO_PAD.encode(challenge),
            assertion.client_origin
        );
        let mut data = Sha256::digest(ADDRESS.as_bytes()).to_vec();
        self.put_flags_and_counter(&mut data);
        data.extend_from_slice(&assertion.extensions);
        data.extend_from_slice(&Sha256::digest(client_data.as_bytes()));
        let signature: p256::ecdsa::Signature = self.ecdsa().sign(&data);
        let low = signature.normalize_s().unwrap_or(signature);
        let (r, s) = low.split_scalars();
        let s = if assertion.order_less_s { -s } else { s };
        client_data.push_str(&assertion.added);

        let mut ecdsa = Vec::new();
        put_mpint(&mut ecdsa, &p256::FieldBytes::from(r));
        put_mpint(&mut ecdsa, &p256::FieldBytes::from(s));
        let mut inner = Vec::new();
        put_string(&mut inner, WEBAUTHN.as_bytes());
        put_string(&mut inner, &ecdsa);
        self.put_flags_and_counter(&mut inner);
        put_string(&mut inner, assertion.origin.as_bytes());
        put_string(&mut inner, client_data.as_bytes());
        put_string(&mut inner, &assertion.extensions);
        inner.extend_from_slice(&assertion.trailing);
        let named = assertion.named.clone().unwrap_or_else(|| self.public_key());
        envelope(&named, namespace, hash, &inner)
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
