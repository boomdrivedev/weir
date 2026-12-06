//! A host's attachment to the cloud, the one crate through which every
//! tool reads and writes it, keeps the host's key and signs its calls
//! (a-host-has-no-runner).
//!
//! It keeps `host.toml`, read and written at the path its caller gives: the
//! host's id, its account, the cloud's origin and the drives the host
//! serves, beside each tool's own keys, and no secret. It keeps the host's
//! key, an Ed25519 key pair made on the host, whose private half lies only
//! in the host's credential store. It calls the cloud's Worker by the
//! calls of version 1, the attach, a sync token and a forge token, each
//! signed by the key and each one try to the family's limit. It gives the
//! upgrade of the host's socket, version 1, signed by the key, which its
//! caller opens: weir sends nothing for it. A host in this
//! crate is a machine attached to the cloud, as the family's claims use the
//! word. The crate keeps no state past a call, reads no environment
//! variable, setting, clock or machine's name, and calls the cloud only
//! when its caller asks.
#![deny(missing_docs)]

mod attachment;
mod calls;
mod error;
mod key;
mod keychain;
mod origin;
mod socket;
mod statement;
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
pub use tokens::{forge_token, sync_token, SyncToken, RENEW_BEFORE};

// The calls' bodies, beside the folder `bodies` that weir's generator
// writes: its `mod.rs` is the generator's, so the module's own file is
// named by its path.
#[path = "bodies.rs"]
mod bodies;

#[cfg(test)]
mod tests;
