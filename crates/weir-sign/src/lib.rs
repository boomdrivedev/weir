//! A person's act signed at the machine with their security key, and the
//! check of a person's signature, a security key's or a passkey's, in the
//! namespace that its caller gives
//! (weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace,
//! every-tool-takes-a-passkey-and-both-security-key-types).
//!
//! - A person's key is a security key or a passkey, of one of the two
//!   [`TYPES`], whose signature carries the authenticator's user-presence
//!   flag. A key of any other type signs with no one present, so it never
//!   signs a person's act.
//! - [`SshKeygen`] signs at the machine with a security key, by running
//!   `ssh-keygen -Y sign -n <namespace> -f <key>` with the act on standard
//!   input, and with the passphrase program that its caller names. The
//!   program's standard error reaches the person as the program writes
//!   it, so they see the key ask for a touch. Its signer answers only a
//!   signature that [`verify`] takes. A passkey signs in a page, through
//!   WebAuthn, over the challenge that [`signed_data`] gives, and the page
//!   writes its signature in OpenSSH's webauthn form, [`PASSKEY`].
//! - [`verify`] checks a security key's signature, or a passkey's in
//!   OpenSSH's webauthn form, in the crate's own code, with no OpenSSH:
//!   the key's type, then the namespace, SHA-512, the key, a passkey's own
//!   form where it is a passkey's, the signature over the act, and last
//!   the user-presence flag. [`form`] tells the two forms apart.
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

#[cfg(test)]
mod tests;
