//! The keys of each member, machine and host of the account, read from the
//! key events under the copy's last head taken and checked again as every
//! copy checks them
//! (a-key-event-counts-only-with-its-domains-proof,
//! each-principals-key-events-form-their-own-chain).

use crate::events::{v1, v2, v3};

/// A key event of the ledger, as its version's check read it.
#[derive(Debug, Clone)]
pub(crate) enum KeyEvent {
    /// A member's first key, at their sign-in.
    First(v1::FirstKeyRegistered),
    /// A member's later key.
    MemberRegistered(v1::MemberKeyRegistered),
    /// A member's key revoked.
    MemberRevoked(v1::MemberKeyRevoked),
    /// A host's key, at its attach.
    HostRegistered(v1::HostKeyRegistered),
    /// A host's key revoked, at its removal.
    HostRevoked(v1::HostKeyRevoked),
    /// A machine's key, signed by an owner.
    MachineRegistered(v2::MachineKeyRegistered),
    /// A machine's key revoked, signed by an owner.
    MachineRevoked(v2::MachineKeyRevoked),
    /// A host's key registered and signed by the host's own key.
    HostSigned(v3::HostKeyRegistered),
}
