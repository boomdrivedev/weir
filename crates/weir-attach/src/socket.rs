//! The upgrade of a host's socket to the cloud, version 1: the address of
//! the connect's route at the cloud's origin, and the `Authorization`
//! header of the connect's statement, signed by the host's key (host-calls).
//!
//! The statement of the socket's upgrade comes from here, as each call's
//! does, so no caller writes or signs one of its own
//! (a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach).
//! weir sends nothing for an upgrade: its caller opens the socket with its
//! own WebSocket client, giving it the address and the header. weir makes
//! no connection, starts no thread and keeps nothing past the call, and the
//! time is the caller's (no-crate-keeps-state-or-outlives-its-call).

use std::fmt;
use std::path::Path;

use time::OffsetDateTime;

use crate::error::CallError;
use crate::key::key_of;
use crate::keychain::KeyStore;
use crate::statement::{connect, CallLabels};
use crate::tokens::attached;

/// The route of the host's socket at the cloud's origin.
const ROUTE: &str = "/host/v1/connect";

/// The upgrade of a host's socket: the socket's address, and the
/// `Authorization` header that its upgrade carries. Each is text, for the
/// caller's own WebSocket client. A header is good for one upgrade, since
/// the cloud takes each statement's nonce once: a caller that opens the
/// socket again asks for a new upgrade. The header is a credential, so the
/// debug form shows the address alone.
pub struct SocketUpgrade {
    address: String,
    authorization: String,
}

impl SocketUpgrade {
    /// The socket's address: the connect's route at the cloud's origin,
    /// over `wss` for an `https` origin and `ws` for an `http` one.
    pub fn address(&self) -> &str {
        &self.address
    }

    /// The value of the upgrade's `Authorization` header,
    /// `<scheme> <key>.<time>.<nonce>.<signature>`: a credential, good for
    /// one upgrade.
    pub fn authorization(&self) -> &str {
        &self.authorization
    }
}

impl fmt::Debug for SocketUpgrade {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SocketUpgrade")
            .field("address", &self.address)
            .finish_non_exhaustive()
    }
}

/// The upgrade of the socket of the host attached by the `host.toml` at
/// `path`: the address of the connect's route at the file's
/// `cloud_origin`, and the header of the connect's statement at `now`,
/// under a fresh nonce, signed by the key that `store` keeps for the file.
/// Where no `host.toml` is at the path, the host is not attached. weir
/// opens no socket and sends nothing; a header is good for one upgrade.
pub fn socket_upgrade(
    labels: &CallLabels,
    path: &Path,
    store: &dyn KeyStore,
    now: OffsetDateTime,
) -> Result<SocketUpgrade, CallError> {
    let attachment = attached(path)?;
    let key = key_of(path, &attachment, store)?;
    let origin = &attachment.cloud_origin;
    let authorization = connect(labels, &key, origin.as_str(), now.unix_timestamp())?;
    Ok(SocketUpgrade {
        address: origin.socket_address(ROUTE),
        authorization,
    })
}
