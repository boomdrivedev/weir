//! Each store's signed heads in the ledger, as the ledger holds them, and an
//! act's standing against them (each-store-writes-its-signed-head-into-the-ledger,
//! each-account-has-one-ledger-of-its-keys-and-its-stores-heads,
//! an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
//!
//! The ledger keeps each store's head as written, and the read has no store's
//! tree: a head holds an act only where the act's store answers that the head
//! is of its own tree, and the caller asks it. Of an account's ledger it checks no checkpoint's signature
//! either: the head that the account's cloud signed proves each entry. A
//! computer's own ledger has no such head, so there a store's head counts only
//! by its checkpoint, a signed note of its store's origin that a machine's key
//! signed, one that the ledger held for the head's host at the head's entry:
//! registered before it and not revoked before it. Any other head holds no
//! act, and [`Uncounted`] names it with why. It refuses no read, since it says
//! nothing of who may sign.
//!
//! The read orders each act, by the
//! first head that holds it, against each revocation of the act's key and
//! against the account's setting of plain keys, which is read at the same
//! entry as the key
//! (a-signers-standing-is-read-where-its-acts-head-entered-the-ledger).

use std::fmt::{self, Write as _};

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use weir_attach::host_id_of;
use weir_tree::{read_head, HeadKey};

use crate::events::v1;
use crate::keys::Keys;
use crate::plain::Plain;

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

    /// Whether the head reaches `act`: it is of the act's store and drive,
    /// of the act's host for the drive `local`, and its size is at least
    /// the act's number, which is 1 or more. No head reaches the number 0,
    /// which no act of a log has. It holds the act only where it is of the store's own
    /// tree too, which the store alone answers
    /// ([`Ledger::holding`](crate::Ledger::holding)).
    pub fn reaches(&self, act: &Act) -> bool {
        let of_host = act.drive != LOCAL || self.host.as_deref() == Some(act.host.as_str());
        let of_size = (1..=self.size).contains(&act.number);
        self.store == act.store && self.drive == act.drive && of_host && of_size
    }
}

impl StoreHead {
    /// The origin of the head that `host` writes, and the key name that its
    /// checkpoint is signed under: `<domain>/<store>/<drive>`, and
    /// `<domain>/<store>/local/<host>` for the drive `local`, which every host
    /// has.
    fn origin(&self, domain: &str, host: &str) -> String {
        let (store, drive) = (&self.store, &self.drive);
        if drive == LOCAL {
            format!("{domain}/{store}/{drive}/{host}")
        } else {
            format!("{domain}/{store}/{drive}")
        }
    }

    /// Holds the head to its proof in a computer's own ledger, whose keys
    /// before the head are `keys`: its checkpoint is a signed note of its
    /// origin in `domain`, of its size and its root, and an Ed25519 key signed
    /// it that the ledger held at the head's entry for a machine and whose
    /// host is the head's; or why it counts for nothing.
    pub(crate) fn proved(&self, domain: &str, keys: &Keys) -> Result<(), HeadFault> {
        let host = self.host.as_deref().ok_or(HeadFault::NoHost)?;
        let origin = self.origin(domain, host);
        let read = read_head(&self.checkpoint, &origin, &[]);
        let (Some(size), Some(root)) = (read.size, read.root) else {
            return Err(HeadFault::Checkpoint {
                why: read.signed.err().unwrap_or_default(),
            });
        };
        let named = self.checkpoint.lines().next().unwrap_or_default();
        if named != origin {
            return Err(HeadFault::Origin {
                named: named.to_string(),
                origin,
            });
        }
        if size != self.size {
            return Err(HeadFault::Size { named: size });
        }
        let root = STANDARD.encode(root.0);
        if root != self.root {
            return Err(HeadFault::Root { named: root });
        }
        let mut why = HeadFault::NoKey;
        for (machine, key, revoked) in keys.machines(self.entry) {
            let Some(public) = key.key_data().ed25519().map(|key| key.0) else {
                continue;
            };
            let signed = HeadKey::parse(&STANDARD.encode(public))
                .is_ok_and(|key| read_head(&self.checkpoint, &origin, &[key]).signed.is_ok());
            if !signed {
                continue;
            }
            let machine = machine.to_string();
            let signer = host_id_of(&public);
            why = match revoked {
                Some(entry) => HeadFault::Revoked { machine, entry },
                None if signer != host => HeadFault::AnotherHost {
                    machine,
                    host: signer,
                },
                None => return Ok(()),
            };
        }
        Err(why)
    }
}

/// A store's head in a computer's own ledger that counts for nothing, and
/// why. It holds no act, and the rest of the ledger is read all the same.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Uncounted {
    /// The head, whose `entry` is its number in the ledger.
    pub head: StoreHead,
    /// Why it counts for nothing.
    pub why: HeadFault,
}

impl fmt::Display for Uncounted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let f = &mut Plain(f);
        let StoreHead {
            entry,
            store,
            drive,
            size,
            ..
        } = &self.head;
        write!(
            f,
            "entry {entry}, the head of `{store}` in `{drive}` at size {size}, counts for nothing: {}",
            self.why
        )
    }
}

/// Why a store's head in a computer's own ledger counts for nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeadFault {
    /// The event names no host, as a `v1.HourlyHeadWritten`, which a store's
    /// object in a cloud writes.
    NoHost,
    /// Its checkpoint is no checkpoint in a signed note.
    Checkpoint {
        /// Why it does not read.
        why: String,
    },
    /// Its checkpoint is of another origin than its store's.
    Origin {
        /// The origin that the checkpoint names.
        named: String,
        /// The store's origin.
        origin: String,
    },
    /// Its checkpoint is of another size than the entry's.
    Size {
        /// The size that the checkpoint names.
        named: u64,
    },
    /// Its checkpoint is of another root than the entry's.
    Root {
        /// The root that the checkpoint names, in base64.
        named: String,
    },
    /// A machine's key signed its checkpoint, and was revoked before it.
    Revoked {
        /// The machine, by its name.
        machine: String,
        /// The entry of the revocation.
        entry: u64,
    },
    /// A machine's key signed its checkpoint, and it is the key of another
    /// host than the head names.
    AnotherHost {
        /// The machine, by its name.
        machine: String,
        /// The host whose key it is.
        host: String,
    },
    /// No key that the ledger held for a machine before the head signed its
    /// checkpoint.
    NoKey,
}

impl fmt::Display for HeadFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let f = &mut Plain(f);
        match self {
            HeadFault::NoHost => write!(f, "it names no host whose key would sign it"),
            HeadFault::Checkpoint { why } => write!(f, "its checkpoint does not read: {why}"),
            HeadFault::Origin { named, origin } => write!(
                f,
                "its checkpoint's origin is `{named}`, and its store's is `{origin}`"
            ),
            HeadFault::Size { named } => {
                write!(f, "its checkpoint's size is {named}, and not the entry's")
            }
            HeadFault::Root { named } => {
                write!(f, "its checkpoint's root is `{named}`, and not the entry's")
            }
            HeadFault::Revoked { machine, entry } => write!(
                f,
                "a key of the machine `{machine}` signed its checkpoint, and entry {entry} revoked that key before it"
            ),
            HeadFault::AnotherHost { machine, host } => write!(
                f,
                "a key of the machine `{machine}` signed its checkpoint, and it is the key of the host `{host}`, not of the head's"
            ),
            HeadFault::NoKey => write!(
                f,
                "no key that the ledger held for a machine before it signed its checkpoint"
            ),
        }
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
