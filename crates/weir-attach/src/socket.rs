//! The upgrade for a host's version 1 socket to the cloud: the socket's
//! address at the cloud's origin, and the `Authorization` header carrying
//! a statement signed by the host's key.
//!
//! The upgrade's statement is built here, like every call's statement, so
//! no caller writes or signs its own
//! (a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach).
//! weir sends nothing for the upgrade: the caller opens the socket with its
//! own WebSocket client, passing it the address and the header. weir makes
//! no connection, starts no thread and keeps nothing after the call, and
//! the caller supplies the time (no-crate-keeps-state-or-outlives-its-call).

use std::fmt;
use std::path::Path;

use time::OffsetDateTime;
use weir_bounded::Halt;

use crate::error::CallError;
use crate::key::key_of;
use crate::keychain::KeyStore;
use crate::statement::{connect, CallLabels};
use crate::tokens::attached;

/// The path of the host's socket at the cloud's origin.
const ROUTE: &str = "/host/v1/connect";

/// The upgrade for a host's socket: the socket's address and the
/// `Authorization` header to send with the upgrade, both as text for the
/// caller's own WebSocket client. The cloud accepts each statement's nonce
/// only once, so a header works for one upgrade: a caller that reopens the
/// socket asks for a new upgrade. The header is a credential, so the debug
/// output shows only the address.
pub struct SocketUpgrade {
    address: String,
    authorization: String,
}

impl SocketUpgrade {
    /// The socket's address: the socket's path at the cloud's origin, over
    /// `wss` for an `https` origin and `ws` for an `http` one.
    pub fn address(&self) -> &str {
        &self.address
    }

    /// The value of the upgrade's `Authorization` header,
    /// `<auth scheme> <key>.<time>.<nonce>.<signature>`. It is a credential
    /// and works for one upgrade.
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

/// The upgrade for the socket of the host attached by the `host.toml` at
/// `path`: the socket's address at the file's `cloud_origin`, and a header
/// whose statement is made at `now` under a fresh nonce and signed by the
/// key that `store` keeps for the file. If no `host.toml` is at the path,
/// the host is not attached. weir opens no socket and sends nothing, and
/// the header works for one upgrade. The key's read is awaited, and ends at
/// its own limit or `halt`.
pub async fn socket_upgrade(
    labels: &CallLabels,
    path: &Path,
    store: &dyn KeyStore,
    now: OffsetDateTime,
    halt: &Halt,
) -> Result<SocketUpgrade, CallError> {
    let attachment = attached(path)?;
    let key = key_of(path, &attachment, store, halt).await?;
    let origin = &attachment.cloud_origin;
    let authorization = connect(labels, &key, origin.as_str(), now.unix_timestamp())?;
    Ok(SocketUpgrade {
        address: origin.socket_address(ROUTE),
        authorization,
    })
}
