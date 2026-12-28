//! Each store's signed heads in the account's ledger, as the ledger holds
//! them under the copy's last head taken, and an act's standing against
//! them (each-store-writes-its-signed-head-into-the-ledger,
//! each-account-has-one-ledger-of-its-keys-and-its-stores-heads,
//! an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
//!
//! The ledger keeps each store's head as written, and the read checks no
//! checkpoint's signature and no store's tree: it orders each act, by the
//! first head that holds it, against each revocation of the act's key and
//! against the account's setting of plain keys, which is read at the same
//! entry as the key
//! (a-signers-standing-is-read-where-its-acts-head-entered-the-ledger).

use crate::events::v1;

/// The drive of a host's own store, whose heads only its host writes.
pub(crate) const LOCAL: &str = "local";

/// A head event of the ledger, as its version's check read it.
#[derive(Debug, Clone)]
pub(crate) enum HeadEvent {
    /// A `v1.HeadWritten`: a store's head as the host that keeps it wrote
    /// it.
    Written(v1::HeadWritten),
    /// A `v1.HourlyHeadWritten`: a store's head as its object in the cloud
    /// wrote it.
    Hourly(v1::HourlyHeadWritten),
}

/// A store's signed head as the ledger holds it: its entry, its store, its
/// drive, the host that wrote it where the event names one, its size, its
/// root and its checkpoint, each as written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreHead {
    /// The entry of the ledger that holds it.
    pub entry: u64,
    /// The store whose head it is, by its name.
    pub store: String,
    /// The store's drive, or `local` for a host's own.
    pub drive: String,
    /// The host that wrote it, where a `v1.HeadWritten` names one; none for
    /// a `v1.HourlyHeadWritten`, which the store's object wrote.
    pub host: Option<String>,
    /// The size of the store's tree at the head.
    pub size: u64,
    /// The store's tree's root at that size, in base64, as written.
    pub root: String,
    /// The head as its writer signed it, a signed note, as written.
    pub checkpoint: String,
}

impl StoreHead {
    /// The store's head that `event` at `entry` holds.
    pub(crate) fn of(entry: u64, event: HeadEvent) -> StoreHead {
        let size = |size: i64| u64::try_from(size).unwrap_or_default();
        match event {
            HeadEvent::Written(written) => StoreHead {
                entry,
                store: written.store.0,
                drive: written.drive.0,
                host: Some(written.host.0),
                size: size(written.size),
                root: written.root.0,
                checkpoint: written.checkpoint,
            },
            HeadEvent::Hourly(hourly) => StoreHead {
                entry,
                store: hourly.store.0,
                drive: hourly.drive.0,
                host: None,
                size: size(hourly.size),
                root: hourly.root.0,
                checkpoint: hourly.checkpoint,
            },
        }
    }

    /// Whether the head holds `act`: it is of the act's store and drive,
    /// of the act's host for the drive `local`, and its size is at least
    /// the act's number.
    pub(crate) fn holds(&self, act: &Act) -> bool {
        let of_host = act.drive != LOCAL || self.host.as_deref() == Some(act.host.as_str());
        self.store == act.store && self.drive == act.drive && of_host && self.size >= act.number
    }
}

/// An act, by where it lies: its store, its drive, the host that keeps it,
/// which a host's own store of the drive `local` needs, and its number in
/// the store's log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Act {
    /// The store, by its name.
    pub store: String,
    /// The store's drive, or `local` for a host's own.
    pub drive: String,
    /// The host that keeps the store.
    pub host: String,
    /// The act's number in the store's log, from 1.
    pub number: u64,
}

/// Whether a key stood for a principal for an act
/// (an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Counted {
    /// The key stood for the principal when the first head that holds the
    /// act entered the ledger, at `entry`, so the act counts for good.
    ForGood {
        /// The entry of the head that holds the act.
        entry: u64,
    },
    /// The key's revocation for the principal comes before the head that
    /// holds the act, or under the last head taken where no head holds
    /// it, at `entry`.
    Revoked {
        /// The entry of the revocation.
        entry: u64,
    },
    /// The key is a member's plain key that stands for them, and the
    /// account's setting forbids plain keys where the head that holds the
    /// act entered the ledger, or at the last head taken where no head
    /// holds it
    /// (an-accounts-ledger-forbids-a-persons-plain-ssh-key-until-an-owner-allows-it).
    Forbidden {
        /// The entry of the setting that forbids it, or none where the
        /// ledger holds no setting there.
        entry: Option<u64>,
    },
    /// No head under the last head taken holds the act, and the key stands
    /// for the principal and is not forbidden: the act counts on its host alone, and never for
    /// good.
    HostOnly,
    /// No registration of the key for the principal comes before the head
    /// that holds the act, or under the last head taken where none holds
    /// it.
    NeverHeld,
}
