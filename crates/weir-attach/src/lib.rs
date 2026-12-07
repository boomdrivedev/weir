//! A host's attachment to the cloud. Every tool reads and writes the
//! attachment through this crate, which also keeps the host's key and
//! signs the host's calls (a-host-has-no-runner).
//!
//! - `host.toml`, at the path the caller gives, records the host's id, its
//!   account, the cloud's origin and the drives the host serves. Tools may
//!   add their own keys beside these. The file holds no secret.
//! - The host's key is an Ed25519 key pair made on the host. Its private
//!   half is kept only in the host's credential store: the macOS keychain,
//!   or on Linux a credential that the user's `systemd-creds` encrypts
//!   (the-hosts-key-is-kept-only-in-the-hosts-credential-store).
//! - The crate makes the three version 1 calls to the cloud's Worker:
//!   attach, sync token and forge token. Each is signed by the host's key,
//!   and is async, on its caller's tokio runtime: the crate starts no
//!   runtime and no thread
//!   (weir-attach-calls-the-worker-with-reqwest-under-one-retry-policy).
//!   Each try runs within the limit in `weir_bounded` and ends at its
//!   caller's halt
//!   (no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit).
//! - The crate builds the signed upgrade for the host's version 1 socket.
//!   The caller opens the socket; weir sends nothing for it.
//!
//! Here a host is a machine attached to the cloud. The crate keeps no
//! state between calls, reads no environment variable, setting, clock or
//! machine name, and calls the cloud only when its caller asks.
#![deny(missing_docs)]

mod attachment;
mod calls;
mod error;
mod key;
mod keychain;
mod origin;
mod policy;
mod socket;
mod statement;
mod systemd;
mod tokens;

pub use attachment::{
    can_write_attachment, read_attachment, write_attachment, Attachment, AttachmentError, Drive,
    Refusal, ATTACH_LINE, FORMAT,
};
pub use calls::{attach, ForgeToken};
pub use error::{Call, CallError, Failure};
pub use key::{key_for_attach, key_of, HostKey, KeyError, KeyName, SERVICE};
pub use keychain::{credential_store, credential_store_for, KeyStore, Keychain};
pub use origin::{Origin, OriginError};
pub use socket::{socket_upgrade, SocketUpgrade};
pub use statement::CallLabels;
pub use systemd::SystemdCreds;
pub use tokens::{forge_token, sync_token, SyncToken, RENEW_BEFORE};

// The request and answer bodies. weir's generator writes the folder
// `bodies`, including its `mod.rs`, so this module's own file is named
// with `#[path]`.
#[path = "bodies.rs"]
mod bodies;

#[cfg(test)]
mod tests;
