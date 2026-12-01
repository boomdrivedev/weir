//! A store's backend: the store's object in the cloud while `host.toml`
//! names its drive, and none otherwise; the sync's address; the sync token
//! that each connection carries; and the TLS of the sync's socket
//! (store-sync; design 5 to 7, 9).

use weir_attach::Origin;

/// A store's backend, which the opening answers and which stays fixed for
/// as long as the store is open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Backend {
    /// No backend: nothing of the store leaves the host.
    None,
    /// The store's object in the cloud at `origin`.
    Cloud {
        /// The cloud's origin, as `host.toml` names it.
        origin: Origin,
    },
}
