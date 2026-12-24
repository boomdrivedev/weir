//! The one form of a drive's id and of a store's name, a drive's id key, the drive's id derived
//! from it, the act and the proof of a drive's join to an Account, and the
//! one check of that proof. weir owns each of them, and every part that
//! takes a drive's id or a host's drive calls this crate for them
//! (a-rule-two-tools-apply-has-one-owner,
//! a-drive-keeps-the-id-it-was-made-with-for-life).
//!
//! - A drive's id is not empty, and each of its characters is an ASCII
//!   letter, a digit, `-` or `_`, the characters LiveStore allows in a
//!   store's id. The host's `host.toml` files and a store's opening take
//!   that one form, and refuse any other text in the same words
//!   (a-store-of-a-drive-is-named-by-its-store-and-its-drive).
//! - A store's name is 1 to 32 lowercase letters and digits, starting with
//!   a letter, as the cloud accepts it. With a drive's id it makes a
//!   store's id, so its form lies here, and a store's opening and an
//!   adapter's declaration of its trigger take it.
//! - A drive's id key is an Ed25519 key from 32 bytes that its caller
//!   gives. Its public half is an OpenSSH line, `ssh-ed25519` and the
//!   base64 of the key, with no comment
//!   (a-drives-join-holds-its-id-in-the-drive-before-any-write).
//! - A drive's id is the lower-case UUID of version 5 of RFC 9562 over the
//!   key's 32 public bytes, in a namespace that weir fixes. Its version
//!   tells it from every id that the cloud makes, of version 8, and it
//!   holds only letters, digits and `-`, so a store's name takes it
//!   (a-drive-keeps-the-id-it-was-made-with-for-life,
//!   a-store-of-a-drive-is-named-by-its-store-and-its-drive).
//! - The act of a join is `weir-drive-join/1`, the drive's id and the
//!   Account's id, each after a NUL byte, so it names its format and major
//!   (every-record-names-its-format-and-major).
//! - The proof is the id key's armored SSH signature of PROTOCOL.sshsig
//!   over the act, in the namespace `weir-drive-join`, hashed with
//!   SHA-512, signed in the process with no program and no file.
//! - The check takes a proof only from the key that gives the drive's id,
//!   never from a key that the proof names, and holds the proof to
//!   weir-sign's check of a plain key's signature
//!   (knowing-an-id-never-gives-control-of-it,
//!   who-signed-is-read-from-the-key,
//!   weir-sign-signs-and-checks-a-persons-act-in-its-callers-namespace).
//!
//! The crate reads no file, clock, setting, environment variable, program,
//! network or random source: its caller gives the key's 32 bytes. So it
//! builds for wasm32-unknown-unknown, where the cloud runs the code that
//! checks a drive's id
//! (rollway-composes-each-planning-brief-in-one-crate-that-the-host-and-the-cloud-run).
//! It keeps no state between calls
//! (no-crate-keeps-state-or-outlives-its-call), and no error, debug form
//! or text that it gives holds a byte of a key's private half
//! (no-record-of-weirs-holds-a-secret).
#![deny(missing_docs)]

mod check;
mod form;
mod join;
mod key;

pub use check::{check_join, Refusal};
pub use form::{is_drive_id, DriveId, NotADriveId, NotAStoreName, StoreName};
pub use join::{act, JoinProof, NoAct, FORMAT, NAMESPACE};
pub use key::{drive_id_of, is_host_drive_id, DriveIdKey, ID_NAMESPACE};

#[cfg(test)]
mod tests;
