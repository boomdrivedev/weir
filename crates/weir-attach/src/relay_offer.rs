//! A host's signed offer of a terminal's relay: what a page checks to know
//! which computer it speaks with over a relay that the cloud carries and
//! cannot read.
//!
//! The signed bytes are formed here from the offer's fields, like every
//! other statement of the host's key, so no caller writes or signs its own
//! (a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach).
//! weir makes no key of a relay, seals nothing and sends nothing: the caller
//! checks the member, the drive and the time before it asks, and sends the
//! offer (no-crate-keeps-state-or-outlives-its-call).

use std::fmt;
use std::path::Path;

use weir_bounded::Halt;

use crate::error::CallError;
use crate::key::key_of;
use crate::keychain::KeyStore;
use crate::origin::Origin;
use crate::statement::{check_offer, terminal_relay, CallLabels};
use crate::tokens::attached;

/// The fields of an offer of a terminal's relay, which the host's key signs
/// in the order given here, with the host's public key after the nonce. Each
/// text is signed as it is given, and none may be empty or hold a NUL byte.
#[derive(Debug, Clone, Copy)]
pub struct RelayOffer<'a> {
    /// The cloud's origin that the page is at.
    pub origin: &'a Origin,
    /// The relay's id.
    pub relay: &'a str,
    /// The id of the drive whose terminal it is.
    pub drive: &'a str,
    /// The id of the place whose terminal it is.
    pub place: &'a str,
    /// The id of the member who asked for the relay.
    pub member: &'a str,
    /// The browser's public key for the relay, a P-256 point of 65 bytes.
    pub browser_key: &'a [u8],
    /// The ask's nonce, 16 bytes.
    pub nonce: &'a [u8],
    /// The host's public key for this relay alone, a P-256 point of 65
    /// bytes.
    pub relay_key: &'a [u8],
    /// When the relay ends, as the text that the offer carries.
    pub ends_at: &'a str,
}

/// What a host's key gives for an offer of a terminal's relay: its public
/// half and its signature. The debug form shows neither.
pub struct SignedRelayOffer {
    key: [u8; 32],
    signature: [u8; 64],
}

impl SignedRelayOffer {
    /// The 32 bytes of the host's public key.
    pub fn key(&self) -> &[u8; 32] {
        &self.key
    }

    /// The 64 bytes of the key's Ed25519 signature over the offer.
    pub fn signature(&self) -> &[u8; 64] {
        &self.signature
    }
}

impl fmt::Debug for SignedRelayOffer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SignedRelayOffer").finish_non_exhaustive()
    }
}

/// Signs `offer` with the key that `store` keeps for the `host.toml` at
/// `path`. A field of no form is refused first, by its name, before the file
/// or the key is read. If no `host.toml` is at the path, the host is not
/// attached. weir sends nothing. The key's read is awaited, and ends at its
/// own limit or `halt`.
pub async fn relay_offer(
    labels: &CallLabels,
    path: &Path,
    store: &dyn KeyStore,
    offer: &RelayOffer<'_>,
    halt: &Halt,
) -> Result<SignedRelayOffer, CallError> {
    check_offer(offer)?;
    let attachment = attached(path)?;
    let key = key_of(path, &attachment, store, halt).await?;
    let public = key.public();
    Ok(SignedRelayOffer {
        key: public,
        signature: key.sign(&terminal_relay(labels, &public, offer)),
    })
}
