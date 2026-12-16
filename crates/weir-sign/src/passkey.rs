//! A passkey's signature, in OpenSSH's form [`PASSKEY`]: the envelope of
//! an SSH signature (PROTOCOL.sshsig) that wraps the signature a page
//! writes from the passkey's WebAuthn assertion (PROTOCOL.u2f,
//! `ssh-ecdsa-sk.c`). `ssh-key` 0.6 does not read it, so the crate reads
//! it in its own code (every-tool-takes-a-passkey-and-both-security-key-types).
//! It checks it as `ssh-keygen -Y verify` does, and gives a signature's
//! form and the challenge that a passkey signs for an act.

use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine as _;
use p256::ecdsa::signature::Verifier as _;
use sha2::{Digest as _, Sha256};
use ssh_key::{HashAlg, PublicKey, SshSig};

use crate::check::{Refusal, USER_PRESENT};
use crate::key::{PLAIN, SK_ECDSA, SK_ED25519};

/// The attested data bit of a passkey's flags, which OpenSSH refuses in a
/// signature.
const ATTESTED_DATA: u8 = 0x40;

/// The extension data bit of a passkey's flags, set exactly where the
/// signature carries extensions.
const EXTENSION_DATA: u8 = 0x80;

/// The algorithm of a passkey's signature in OpenSSH's form: an
/// `sk-ecdsa-sha2-nistp256@openssh.com` key's signature made through
/// WebAuthn, which carries the client data that the browser signed.
pub const PASSKEY: &str = "webauthn-sk-ecdsa-sha2-nistp256@openssh.com";

/// The form of a person's signature, from which a caller shows a person
/// which key signed, as `(passkey)`. Whether a touch signed the act is
/// [`crate::verify`]'s answer, from the key, never the form.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// A security key's signature, of either security key type.
    SecurityKey,
    /// A passkey's signature, in OpenSSH's form [`PASSKEY`].
    Passkey,
    /// A plain key's signature, of `ssh-ed25519`, which carries no flags.
    Plain,
}

/// The form of `signature`, an armored SSH signature, from the algorithm
/// of the signature that it wraps: a passkey's for [`PASSKEY`], a
/// security key's for either security key type, a plain key's for
/// `ssh-ed25519`, and none for any other algorithm, a plain
/// `ecdsa-sha2-nistp256` key's among them, or for text that is no SSH
/// signature.
pub fn form(signature: &str) -> Option<Form> {
    let blob = dearmor(signature).ok()?;
    let envelope = Envelope::read(&blob, false).ok()?;
    let algorithm = Wire::new(envelope.signature).string("algorithm").ok()?;
    if algorithm == PASSKEY.as_bytes() {
        Some(Form::Passkey)
    } else if algorithm == SK_ED25519.as_bytes() || algorithm == SK_ECDSA.as_bytes() {
        Some(Form::SecurityKey)
    } else if algorithm == PLAIN.as_bytes() {
        Some(Form::Plain)
    } else {
        None
    }
}

/// The data that a passkey signs for `act` in `namespace`, whose
/// base64url with no padding is its client data's challenge: the signed
/// data that PROTOCOL.sshsig writes for `act` in `namespace` with
/// SHA-512. None for an empty namespace, which PROTOCOL.sshsig does not
/// allow.
pub fn signed_data(namespace: &str, act: &[u8]) -> Option<Vec<u8>> {
    SshSig::signed_data(namespace, HashAlg::Sha512, act).ok()
}

/// The public key that a passkey's armored signature names as its
/// signer, with no comment, where its envelope can be read.
pub(crate) fn signing_key(signature: &str) -> Option<PublicKey> {
    let blob = dearmor(signature).ok()?;
    let envelope = Envelope::read(&blob, false).ok()?;
    PublicKey::from_bytes(envelope.public_key).ok()
}

/// Verifies a passkey's armored signature over `act` by `key`, in
/// `namespace`, as `ssh-keygen -Y verify` does (`ssh-ecdsa-sk.c`): the
/// envelope and the passkey's signature read whole, the namespace,
/// SHA-512 and the key, as a security key's; then the flags, the origin
/// and the client data, whose challenge is [`signed_data`] of `act` in
/// `namespace`; then the ECDSA signature over the application's hash, the
/// flags, the counter, the extensions and the client data's hash; and
/// last the user-presence flag (a-person-signs-each-act-with-the-key-itself).
/// Refuses at the first check that fails, in that order.
pub(crate) fn verify(
    namespace: &str,
    key: &PublicKey,
    act: &[u8],
    signature: &str,
) -> Result<(), Refusal> {
    let not_ssh = |why: String| Refusal::NotSsh { why };
    let blob = dearmor(signature).map_err(not_ssh)?;
    let envelope = Envelope::read(&blob, true).map_err(not_ssh)?;
    let passkey = Passkey::read(envelope.signature).map_err(not_ssh)?;
    let signer = PublicKey::from_bytes(envelope.public_key)
        .map_err(|error| not_ssh(format!("its key is not an SSH key: {error}")))?;
    if envelope.namespace != namespace.as_bytes() {
        return Err(Refusal::Namespace {
            found: String::from_utf8_lossy(envelope.namespace).into_owned(),
            asked: namespace.to_owned(),
        });
    }
    if envelope.hash != HashAlg::Sha512.as_str().as_bytes() {
        return Err(Refusal::Hash {
            found: String::from_utf8_lossy(envelope.hash).into_owned(),
        });
    }
    if signer.key_data() != key.key_data() {
        return Err(Refusal::AnotherKey);
    }
    if passkey.flags & ATTESTED_DATA != 0 {
        return Err(Refusal::AttestedData);
    }
    if (passkey.flags & EXTENSION_DATA != 0) == passkey.extensions.is_empty() {
        return Err(Refusal::Extensions);
    }
    if passkey.origin.contains(&b'"') {
        return Err(Refusal::Origin);
    }
    let challenge = signed_data(namespace, act).ok_or(Refusal::ClientData)?;
    let mut begins = br#"{"type":"webauthn.get","challenge":""#.to_vec();
    begins.extend_from_slice(URL_SAFE_NO_PAD.encode(challenge).as_bytes());
    begins.extend_from_slice(br#"","origin":""#);
    begins.extend_from_slice(passkey.origin);
    begins.push(b'"');
    if !passkey.client_data.starts_with(&begins) {
        return Err(Refusal::ClientData);
    }
    let does_not_verify = |why: String| Refusal::DoesNotVerify { why };
    // A curve's error in `ssh-key`'s words, so a passkey's signature that
    // does not verify is refused as a security key's is.
    let crypto =
        |error: p256::ecdsa::Error| does_not_verify(ssh_key::Error::from(error).to_string());
    let held = key
        .key_data()
        .sk_ecdsa_p256()
        .ok_or_else(|| does_not_verify(format!("a passkey's key is of type {SK_ECDSA}")))?;
    let verifying_key =
        p256::ecdsa::VerifyingKey::from_sec1_bytes(held.ec_point().as_bytes()).map_err(crypto)?;
    let ecdsa = p256::ecdsa::Signature::from_scalars(
        scalar(passkey.r, "ECDSA r").map_err(does_not_verify)?,
        scalar(passkey.s, "ECDSA s").map_err(does_not_verify)?,
    )
    .map_err(crypto)?;
    // What the authenticator signed: the application's hash, the flags,
    // the counter, the extensions and the client data's hash. p256
    // verifies an `s` above half the curve's order, as OpenSSL does under
    // OpenSSH, so a browser's signature verifies whichever `s` it holds.
    let mut message = Sha256::digest(held.application().as_bytes()).to_vec();
    message.push(passkey.flags);
    message.extend_from_slice(&passkey.counter.to_be_bytes());
    message.extend_from_slice(passkey.extensions);
    message.extend_from_slice(&Sha256::digest(passkey.client_data));
    verifying_key.verify(&message, &ecdsa).map_err(crypto)?;
    if passkey.flags & USER_PRESENT == 0 {
        return Err(Refusal::NotPresent);
    }
    Ok(())
}

/// A reader of SSH's wire encoding (RFC 4251): a byte, a `uint32` and a
/// `string`, each refused where the bytes end first.
struct Wire<'a> {
    bytes: &'a [u8],
}

impl<'a> Wire<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Wire { bytes }
    }

    fn take(&mut self, length: usize, what: &str) -> Result<&'a [u8], String> {
        if self.bytes.len() < length {
            return Err(format!("it ends before its {what}"));
        }
        let (taken, rest) = self.bytes.split_at(length);
        self.bytes = rest;
        Ok(taken)
    }

    fn byte(&mut self, what: &str) -> Result<u8, String> {
        Ok(self.take(1, what)?[0])
    }

    fn uint32(&mut self, what: &str) -> Result<u32, String> {
        let bytes = self.take(4, what)?;
        Ok(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    /// A `string`, naming `what` it holds where it is refused.
    fn string(&mut self, what: &str) -> Result<&'a [u8], String> {
        let length = self.uint32(what)?;
        let length = usize::try_from(length).map_err(|_| format!("its {what} is too long"))?;
        self.take(length, what)
    }

    /// Refuses bytes after the last field of `what`.
    fn end(&self, what: &str) -> Result<(), String> {
        if self.bytes.is_empty() {
            Ok(())
        } else {
            Err(format!("it holds bytes after the last field of its {what}"))
        }
    }
}

/// The bytes of an armored SSH signature, as `ssh-keygen -Y sign` writes
/// it (PROTOCOL.sshsig).
fn dearmor(signature: &str) -> Result<Vec<u8>, String> {
    let mut lines = signature.trim().lines().map(str::trim);
    if lines.next() != Some("-----BEGIN SSH SIGNATURE-----") {
        return Err("it does not begin as an SSH signature".to_owned());
    }
    let mut text = String::new();
    let mut ended = false;
    for line in lines {
        if ended {
            return Err("it holds text after its end".to_owned());
        }
        if line == "-----END SSH SIGNATURE-----" {
            ended = true;
        } else {
            text.push_str(line);
        }
    }
    if !ended {
        return Err("it does not end as an SSH signature".to_owned());
    }
    STANDARD
        .decode(text)
        .map_err(|error| format!("it is not base64: {error}"))
}

/// The envelope of an SSH signature (PROTOCOL.sshsig): the key, the
/// namespace, the hash and the signature it wraps.
struct Envelope<'a> {
    public_key: &'a [u8],
    namespace: &'a [u8],
    hash: &'a [u8],
    signature: &'a [u8],
}

impl<'a> Envelope<'a> {
    /// Reads the envelope in `blob`, of version 1 and with a namespace,
    /// as `ssh-key` reads a security key's, and holds it whole where
    /// `whole`.
    fn read(blob: &'a [u8], whole: bool) -> Result<Self, String> {
        let mut wire = Wire::new(blob);
        if wire.take(6, "preamble")? != b"SSHSIG" {
            return Err("it does not begin with SSHSIG".to_owned());
        }
        let version = wire.uint32("version")?;
        if version != 1 {
            return Err(format!("it is of version {version}, not 1"));
        }
        let envelope = Envelope {
            public_key: wire.string("key")?,
            namespace: wire.string("namespace")?,
            hash: {
                wire.string("reserved field")?;
                wire.string("hash algorithm")?
            },
            signature: wire.string("signature")?,
        };
        if envelope.namespace.is_empty() {
            return Err("its namespace is empty".to_owned());
        }
        if whole {
            wire.end("envelope")?;
        }
        Ok(envelope)
    }
}

/// A passkey's signature in OpenSSH's form (PROTOCOL.u2f): the ECDSA
/// signature, the authenticator's flags and counter, the origin, the
/// client data that the browser signed, and the authenticator's
/// extensions.
struct Passkey<'a> {
    r: &'a [u8],
    s: &'a [u8],
    flags: u8,
    counter: u32,
    origin: &'a [u8],
    client_data: &'a [u8],
    extensions: &'a [u8],
}

impl<'a> Passkey<'a> {
    /// Reads the passkey's signature in `signature`, whole.
    fn read(signature: &'a [u8]) -> Result<Self, String> {
        let mut wire = Wire::new(signature);
        if wire.string("algorithm")? != PASSKEY.as_bytes() {
            return Err(format!("its algorithm is not {PASSKEY}"));
        }
        let mut ecdsa = Wire::new(wire.string("ECDSA signature")?);
        let r = ecdsa.string("ECDSA r")?;
        let s = ecdsa.string("ECDSA s")?;
        ecdsa.end("ECDSA signature")?;
        let passkey = Passkey {
            r,
            s,
            flags: wire.byte("flags")?,
            counter: wire.uint32("counter")?,
            origin: wire.string("origin")?,
            client_data: wire.string("client data")?,
            extensions: wire.string("extensions")?,
        };
        wire.end("signature")?;
        if passkey.origin.contains(&0) {
            return Err("its origin holds a NUL".to_owned());
        }
        Ok(passkey)
    }
}

/// An SSH `mpint` of an ECDSA signature as the curve's 32 bytes, refused
/// where it is negative or longer.
fn scalar(mpint: &[u8], what: &str) -> Result<p256::FieldBytes, String> {
    if mpint.first().is_some_and(|byte| byte & 0x80 != 0) {
        return Err(format!("its {what} is negative"));
    }
    let start = mpint
        .iter()
        .position(|byte| *byte != 0)
        .unwrap_or(mpint.len());
    let digits = &mpint[start..];
    if digits.len() > 32 {
        return Err(format!("its {what} is longer than the curve's"));
    }
    let mut bytes = p256::FieldBytes::default();
    bytes[32 - digits.len()..].copy_from_slice(digits);
    Ok(bytes)
}
