//! A person's act signed at the machine with their security key or a
//! plain `ssh-ed25519` key, and the check of a person's signature, a
//! security key's, a passkey's or a plain key's, in the namespace that its
//! caller gives, which answers whether a touch signed the act
//! (weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace,
//! every-tool-takes-a-passkey-and-both-security-key-types,
//! timbers-key-store-decides-which-key-signs).
//!
//! - A person's key is of one of the three [`TYPES`]: a security key or a
//!   passkey, of either security key type, whose signature carries the
//!   authenticator's user-presence flag, or a plain key, `ssh-ed25519`,
//!   whose signature carries none. A key of any other type never signs a
//!   person's act.
//! - [`SshKeygen`] signs at the machine with a security key or a plain
//!   key, by running `ssh-keygen -Y sign -n <namespace> -f <key>` with the
//!   act on standard input, and with the passphrase program that its
//!   caller names. The program's standard error reaches the person as the
//!   program writes it, so they see a security key ask for a touch; a
//!   plain key asks for none. Its signer answers only a signature that
//!   [`verify`] takes. A passkey signs in a page, through WebAuthn, over
//!   the challenge that [`signed_data`] gives, and the page writes its
//!   signature in OpenSSH's webauthn form, [`PASSKEY`].
//! - [`verify`] checks a security key's or a plain key's signature, or a
//!   passkey's in OpenSSH's webauthn form, in the crate's own code, with
//!   no OpenSSH: the key's type, then the namespace, SHA-512, the key, a
//!   passkey's own form where it is a passkey's, the signature over the
//!   act, and last the user-presence flag, which it requires of a
//!   security key's and a passkey's signature. [`form`] tells the forms
//!   apart.
//! - [`verify`] answers whether a touch signed the act, [`Touch`], from the
//!   type of the key that the signature is held to, never from the
//!   signature: yes for a security key's or a passkey's, no for a plain
//!   key's. [`check_key_type`] gives the same answer for a key before it
//!   signs, so a caller can tell the person that the key signs with no
//!   touch, and a gate can refuse an act that no touch signed.
//!
//! - [`soft`], behind the feature `soft` alone, gives the software keys
//!   that the crate's own tests sign with, so that another crate's tests
//!   sign a person's act as a security key, a passkey or a plain key
//!   does, with no key of a person's
//!   (weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace,
//!   no-credential-in-the-repository).
//!
//! The crate reads no settings and no environment variable: its caller
//! names the key, the key's passphrase program and the namespace. It keeps
//! no state, and the program that it runs ends before the call returns
//! (no-crate-keeps-state-or-outlives-its-call).
#![deny(missing_docs)]

mod check;
mod key;
mod keygen;
mod passkey;

pub use check::{signing_key, verify, Refusal};
pub use key::{
    check_key_type, fingerprint, key_line, public_key_path, read_public_key, Key, Keys, SignError,
    Signer, Touch, TYPES,
};
pub use keygen::SshKeygen;
pub use passkey::{form, signed_data, Form, PASSKEY};
/// A public key, as the check and the signer take it.
pub use ssh_key::PublicKey;

#[cfg(feature = "soft")]
pub mod soft;

#[cfg(test)]
mod tests;
