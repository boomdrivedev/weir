//! The keys of each member, machine and host of the account, read from the
//! key events under the copy's last head taken and checked again as every
//! copy checks them
//! (a-key-event-counts-only-with-its-domains-proof,
//! each-principals-key-events-form-their-own-chain,
//! a-key-the-ledger-has-held-is-never-registered-in-it-again,
//! a-policy-pins-its-trust-domain-by-its-first-entry).
//!
//! The fold keeps two things. [`Keys`] is the pure fold of key steps, each
//! a registration or a revocation of a key for a principal at an entry, or
//! the account's setting of persons' plain SSH keys at an entry: it refuses
//! a key registered twice, a member's plain key registered while the
//! setting forbids it and a revocation of a key that does not stand, and it
//! answers the keys that stand at an entry, a key's holder and the setting
//! (an-accounts-ledger-forbids-a-persons-plain-ssh-key-until-an-owner-allows-it).
//! [`KeyFold`] reads each key event before its step: its chain of
//! `previous` digests, or a setting's place after the setting before it, a
//! machine event's head, each `timber-key` signature under a key that
//! stands for its signer, and a host's signed registration, checked with
//! weir-attach's check of a host's statement. A member's signature needs a
//! touch, whatever the setting, so a member's plain key signs no key event
//! and no setting; a new plain key's own `possession` alone is made by it
//! (a-person-signs-each-act-with-the-key-itself). A signed first key is
//! checked under its own key over this ledger's domain: the cloud alone
//! checked that the key stands for the member in another ledger
//! (the-cloud-writes-a-first-key-only-at-a-sign-in).
//! Keys are compared by their key data, read from the OpenSSH line, never
//! by the comment. In a local domain's ledger the one person is its owner, who
//! is no member of an account: the domain's digest is their id, their plain
//! keys sign as their security keys do, and no setting forbids one
//! (an-accounts-ledger-forbids-a-persons-plain-ssh-key-until-an-owner-allows-it,
//! a-local-trust-domain-holds-one-person-its-owner). The fold reads no signer's role: the ledger's object
//! judged it before it wrote the event, and the read counts only events
//! under a head.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use ssh_key::public::KeyData;
use ssh_key::PublicKey;
use weir_attach::{check_statement, CallLabels, Statement};
use weir_sign::Touch;

use crate::events::{v1, v2, v3, v4};
use crate::read::Fault;

/// The namespace of every key event's signature, which the ledger's schema
/// fixes.
pub(crate) const NAMESPACE: &str = "timber-key";

/// The first line of every key event's message, which the ledger's schema
/// fixes.
pub(crate) const VERSION: &str = "timber-key/1";

/// The principal of a reset of a stage's test drives, which removes a host
/// with no signature.
const RESET: &str = "test-drives:";

/// Whose key it is: a member by their id, a machine by its name, or a host
/// by its id, each as its key events name it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Principal {
    /// A person: a member of an account by their id, `mbr-` and a UUID, or a
    /// local domain's owner by theirs, the domain's digest, `sha256:` and 64
    /// hex digits.
    Member(String),
    /// A machine, by its name in the account.
    Machine(String),
    /// A host, by its id, `hst-` and 32 hex digits.
    Host(String),
}

impl fmt::Display for Principal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Principal::Member(id) if id.starts_with("sha256:") => write!(f, "the owner `{id}`"),
            Principal::Member(id) => write!(f, "the member `{id}`"),
            Principal::Machine(name) => write!(f, "the machine `{name}`"),
            Principal::Host(id) => write!(f, "the host `{id}`"),
        }
    }
}

/// A key that stands for a principal at an entry: the key, its
/// registration's entry, a passkey's credential where it is one, and
/// whether the account's setting there forbids it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandingKey {
    /// The key, with no comment.
    pub key: PublicKey,
    /// The entry of its registration.
    pub registered: u64,
    /// A passkey's credential id, where the key is a passkey.
    pub credential: Option<String>,
    /// Whether the key is a member's plain key and the account's setting
    /// before the entry asked forbids plain keys, so that no act it signs
    /// there counts. It stands for its member all the same, until it is
    /// revoked.
    pub forbidden: bool,
}

/// The account's setting of persons' plain SSH keys at an entry, which a
/// ledger that holds none forbids
/// (an-accounts-ledger-forbids-a-persons-plain-ssh-key-until-an-owner-allows-it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlainKeys {
    /// A member's plain key signs for the account.
    Allowed {
        /// The entry of the setting that allows it, or a local domain's
        /// first entry, whose owner chooses their keys for themselves.
        entry: u64,
    },
    /// No member's plain key signs for the account.
    Forbidden {
        /// The entry of the setting that forbids it, or none where the
        /// ledger holds no setting before the entry asked.
        entry: Option<u64>,
    },
}

/// The one principal that the ledger registered a key for before an
/// entry: the principal, its registration's entry, its revocation's where
/// one comes before the entry, and whether the account's setting there
/// forbids the key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    /// Whose key it is.
    pub principal: Principal,
    /// The entry of its registration.
    pub registered: u64,
    /// The entry of its revocation, where one comes before the entry
    /// asked.
    pub revoked: Option<u64>,
    /// Whether the key is a member's plain key and the account's setting
    /// before the entry asked forbids plain keys.
    pub forbidden: bool,
}

/// Which signature of a key event a fault names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// The entry's signature, by its signer.
    Signature,
    /// A new key's own signature, that its member holds it.
    Possession,
}

impl fmt::Display for Part {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Part::Signature => write!(f, "signature"),
            Part::Possession => write!(f, "possession"),
        }
    }
}

/// What a key step does to its key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Change {
    /// The key is registered for the principal, with a passkey's
    /// credential where it is one.
    Registered {
        /// A passkey's credential id.
        credential: Option<String>,
    },
    /// The key is revoked.
    Revoked,
}

/// One key step: a registration or a revocation of `key` for `principal`
/// at the entry `entry`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Step {
    /// The entry's number.
    pub(crate) entry: u64,
    /// Whose key it is.
    pub(crate) principal: Principal,
    /// The key, with no comment.
    pub(crate) key: PublicKey,
    /// What the step does.
    pub(crate) change: Change,
}

/// A key registered for a principal: where, and where it was revoked.
#[derive(Debug, Clone)]
struct Registration {
    principal: Principal,
    key: PublicKey,
    registered: u64,
    credential: Option<String>,
    revoked: Option<u64>,
}

impl Registration {
    /// Whether the key stands for its principal before `entry`.
    fn stands_before(&self, entry: u64) -> bool {
        self.registered < entry && self.revoked.is_none_or(|revoked| revoked >= entry)
    }
}

/// Whether `key` is a plain key of a member, the one kind of key that the
/// account's setting forbids or allows: a machine's and a host's plain key
/// are taken under either.
pub(crate) fn is_members_plain(principal: &Principal, key: &PublicKey) -> bool {
    matches!(principal, Principal::Member(_)) && weir_sign::check_key_type(key) == Ok(Touch::No)
}

/// The pure fold of key steps: each key the ledger ever held, with its
/// holder, its registration and its revocation, and each setting of plain
/// keys. A key stands for its principal at an entry exactly where its
/// registration comes before the entry and no revocation of it does, and a
/// member's plain key that stands is forbidden there exactly where the last
/// setting before the entry does not allow it
/// (a-rule-over-every-input-is-one-property-test).
#[derive(Debug, Clone, Default)]
pub(crate) struct Keys {
    /// Each registration, in the log's order.
    registered: Vec<Registration>,
    /// The place in `registered` of each key the ledger ever held.
    held: BTreeMap<KeyData, usize>,
    /// Each setting of plain keys, its entry and whether it allows them, in
    /// the log's order.
    settings: Vec<(u64, bool)>,
    /// Whether the ledger is a local domain's, whose owner's plain keys no
    /// setting forbids.
    local: bool,
}

impl Keys {
    /// Folds `step`, or refuses it: a registration of a key that the ledger
    /// has held for any principal, standing or revoked, a registration of a
    /// member's plain key where the setting before the step's entry forbids
    /// it, or a revocation of a key that does not stand for its principal
    /// before the step's entry
    /// (a-key-the-ledger-has-held-is-never-registered-in-it-again,
    /// an-accounts-ledger-forbids-a-persons-plain-ssh-key-until-an-owner-allows-it).
    pub(crate) fn step(&mut self, step: Step) -> Result<(), Fault> {
        let data = step.key.key_data().clone();
        match step.change {
            Change::Registered { credential } => {
                if let Some(at) = self.held.get(&data) {
                    return Err(Fault::HeldAlready {
                        key: line(&step.key),
                        holder: self.registered[*at].principal.clone(),
                    });
                }
                if let (Principal::Member(member), PlainKeys::Forbidden { entry }) =
                    (&step.principal, self.plain_keys(step.entry))
                {
                    if is_members_plain(&step.principal, &step.key) {
                        return Err(Fault::PlainForbidden {
                            key: line(&step.key),
                            member: member.clone(),
                            entry,
                        });
                    }
                }
                self.held.insert(data, self.registered.len());
                self.registered.push(Registration {
                    principal: step.principal,
                    key: step.key,
                    registered: step.entry,
                    credential,
                    revoked: None,
                });
                Ok(())
            }
            Change::Revoked => {
                let standing = self.held.get(&data).map(|at| &mut self.registered[*at]);
                match standing {
                    Some(held)
                        if held.principal == step.principal && held.stands_before(step.entry) =>
                    {
                        held.revoked = Some(step.entry);
                        Ok(())
                    }
                    _ => Err(Fault::NotHeld {
                        key: line(&step.key),
                        principal: step.principal,
                    }),
                }
            }
        }
    }

    /// Folds the step of a setting of plain keys at `entry`, which allows
    /// them where `allowed` and forbids them otherwise.
    pub(crate) fn set(&mut self, entry: u64, allowed: bool) {
        self.settings.push((entry, allowed));
    }

    /// The setting of plain keys before the entry `entry`: that of the last
    /// setting before it, or forbidden where there is none. A local domain's
    /// owner's plain keys are allowed from its first entry on.
    pub(crate) fn plain_keys(&self, entry: u64) -> PlainKeys {
        if self.local {
            return PlainKeys::Allowed { entry: 1 };
        }
        match self.settings.iter().rev().find(|(at, _)| *at < entry) {
            Some((at, true)) => PlainKeys::Allowed { entry: *at },
            Some((at, false)) => PlainKeys::Forbidden { entry: Some(*at) },
            None => PlainKeys::Forbidden { entry: None },
        }
    }

    /// Whether the setting before the entry `entry` forbids `key` of
    /// `principal`.
    fn forbids(&self, principal: &Principal, key: &PublicKey, entry: u64) -> bool {
        is_members_plain(principal, key)
            && matches!(self.plain_keys(entry), PlainKeys::Forbidden { .. })
    }

    /// Each key that stands for `principal` before the entry `entry`: each
    /// registered for it before `entry` and not revoked before it, in the
    /// order of their registrations.
    pub(crate) fn standing(&self, principal: &Principal, entry: u64) -> Vec<StandingKey> {
        self.registered
            .iter()
            .filter(|held| held.principal == *principal && held.stands_before(entry))
            .map(|held| StandingKey {
                key: held.key.clone(),
                registered: held.registered,
                credential: held.credential.clone(),
                forbidden: self.forbids(principal, &held.key, entry),
            })
            .collect()
    }

    /// The one principal that the ledger registered `key` for before the
    /// entry `entry`, found by the key asked, with its revocation where one
    /// comes before `entry`, or none.
    pub(crate) fn holder(&self, key: &KeyData, entry: u64) -> Option<Held> {
        let held = &self.registered[*self.held.get(key)?];
        (held.registered < entry).then(|| Held {
            principal: held.principal.clone(),
            registered: held.registered,
            revoked: held.revoked.filter(|revoked| *revoked < entry),
            forbidden: self.forbids(&held.principal, &held.key, entry),
        })
    }

    /// The revocation of `key` for `principal` before the entry `entry`, or
    /// none.
    pub(crate) fn revoked_before(
        &self,
        key: &KeyData,
        principal: &Principal,
        entry: u64,
    ) -> Option<u64> {
        let held = &self.registered[*self.held.get(key)?];
        if held.principal != *principal || held.registered >= entry {
            return None;
        }
        held.revoked.filter(|revoked| *revoked < entry)
    }

    /// Each key that the ledger registered for a machine before the entry
    /// `entry`, in the order of their registrations: the machine's name, the
    /// key, and its revocation where one comes before `entry`.
    pub(crate) fn machines(
        &self,
        entry: u64,
    ) -> impl Iterator<Item = (&str, &PublicKey, Option<u64>)> {
        self.registered.iter().filter_map(move |held| {
            let Principal::Machine(name) = &held.principal else {
                return None;
            };
            let revoked = held.revoked.filter(|revoked| *revoked < entry);
            (held.registered < entry).then_some((name.as_str(), &held.key, revoked))
        })
    }

    /// The entry of the registration of `key` for `principal`, where the
    /// ledger registered it for that principal.
    pub(crate) fn registered_for(&self, key: &KeyData, principal: &Principal) -> Option<u64> {
        let held = &self.registered[*self.held.get(key)?];
        (held.principal == *principal).then_some(held.registered)
    }
}

/// `key`'s OpenSSH line, with no comment, as a fault names it.
fn line(key: &PublicKey) -> String {
    let mut key = key.clone();
    key.set_comment("");
    key.to_openssh().unwrap_or_default()
}

/// The key of the OpenSSH line `line`, with no comment, or the fault that
/// names a line that does not read.
pub(crate) fn key_of(line: &str) -> Result<PublicKey, Fault> {
    let mut key = PublicKey::from_openssh(line).map_err(|error| Fault::KeyLine {
        line: line.to_string(),
        why: error.to_string(),
    })?;
    key.set_comment("");
    Ok(key)
}

/// A member's later key registered, of version 1 or 4, whose fields and
/// messages are the same.
#[derive(Debug, Clone)]
pub(crate) struct MemberKeyRegistered {
    /// The member, by their id.
    pub(crate) member: String,
    /// The new key's OpenSSH line.
    pub(crate) key: String,
    /// A passkey's credential id, where the key is a passkey.
    pub(crate) credential: Option<String>,
    /// The digest of the member's previous key event.
    pub(crate) previous: String,
    /// The entry's signature, by a key that stands for the member.
    pub(crate) signature: String,
    /// The new key's own signature.
    pub(crate) possession: String,
}

impl From<v1::MemberKeyRegistered> for MemberKeyRegistered {
    fn from(event: v1::MemberKeyRegistered) -> MemberKeyRegistered {
        MemberKeyRegistered {
            member: event.member.0,
            key: event.key.0,
            credential: event.credential.map(|credential| credential.0),
            previous: event.previous.0,
            signature: event.signature.0,
            possession: event.possession.0,
        }
    }
}

impl From<v4::MemberKeyRegistered> for MemberKeyRegistered {
    fn from(event: v4::MemberKeyRegistered) -> MemberKeyRegistered {
        MemberKeyRegistered {
            member: event.member.0,
            key: event.key.0,
            credential: event.credential.map(|credential| credential.0),
            previous: event.previous.0,
            signature: event.signature.0,
            possession: event.possession.0,
        }
    }
}

/// A member's key revoked, of version 1 or 4, whose fields and message are
/// the same.
#[derive(Debug, Clone)]
pub(crate) struct MemberKeyRevoked {
    /// The member, by their id.
    pub(crate) member: String,
    /// The revoked key's OpenSSH line.
    pub(crate) key: String,
    /// The member who revoked it, by their id.
    pub(crate) by: String,
    /// The digest of the member's previous key event.
    pub(crate) previous: String,
    /// The entry's signature, by a key that stands for `by`.
    pub(crate) signature: String,
}

impl From<v1::MemberKeyRevoked> for MemberKeyRevoked {
    fn from(event: v1::MemberKeyRevoked) -> MemberKeyRevoked {
        MemberKeyRevoked {
            member: event.member.0,
            key: event.key.0,
            by: event.by.0,
            previous: event.previous.0,
            signature: event.signature.0,
        }
    }
}

impl From<v4::MemberKeyRevoked> for MemberKeyRevoked {
    fn from(event: v4::MemberKeyRevoked) -> MemberKeyRevoked {
        MemberKeyRevoked {
            member: event.member.0,
            key: event.key.0,
            by: event.by.0,
            previous: event.previous.0,
            signature: event.signature.0,
        }
    }
}

/// A key event of the ledger, as its version's check read it.
#[derive(Debug, Clone)]
pub(crate) enum KeyEvent {
    /// A member's first key, at their sign-in.
    First(v1::FirstKeyRegistered),
    /// A member's first key in this ledger, which the key itself signed at a
    /// visit.
    FirstSigned(v4::FirstKeySigned),
    /// A member's later key.
    MemberRegistered(MemberKeyRegistered),
    /// A member's key revoked.
    MemberRevoked(MemberKeyRevoked),
    /// The account's setting of persons' plain SSH keys, signed by an owner.
    PlainKeysSet(v4::PlainKeyPolicyChanged),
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

impl KeyEvent {
    /// Whether it is a machine's key event, the one kind that a local
    /// domain's ledger holds beside the domain's own.
    pub(crate) fn is_machines(&self) -> bool {
        matches!(
            self,
            KeyEvent::MachineRegistered(_) | KeyEvent::MachineRevoked(_)
        )
    }
}

/// The bytes of a message: each of `lines`, each ending in a newline, as
/// the ledger's schema lists them.
pub(crate) fn message(lines: &[&str]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for line in lines {
        bytes.extend_from_slice(line.as_bytes());
        bytes.push(b'\n');
    }
    bytes
}

/// The message of a `v4.FirstKeySigned` in the domain `domain`:
/// `timber-key/1`, `first-key`, the domain and the member.
pub(crate) fn first_key_message(domain: &str, event: &v4::FirstKeySigned) -> Vec<u8> {
    message(&[VERSION, "first-key", domain, &event.member.0])
}

/// The message of a `v4.PlainKeyPolicyChanged` in the domain `domain`:
/// `timber-key/1`, `plain-keys`, the domain, the setting, the previous
/// digest or an empty line, and the signer.
pub(crate) fn plain_keys_message(domain: &str, event: &v4::PlainKeyPolicyChanged) -> Vec<u8> {
    let setting = match event.setting {
        v4::PlainKeyPolicyChangedSetting::Allowed => "allowed",
        v4::PlainKeyPolicyChangedSetting::Forbidden => "forbidden",
    };
    let previous = event.previous.as_ref().map_or("", |previous| &previous.0);
    message(&[
        VERSION,
        "plain-keys",
        domain,
        setting,
        previous,
        &event.by.0,
    ])
}

/// The message of a `MemberKeyRegistered`'s `signature` in the domain
/// `domain`: `timber-key/1`, `registered`, the domain, the member, the
/// key, the credential or an empty line, and the previous digest.
pub(crate) fn registered_message(domain: &str, event: &MemberKeyRegistered) -> Vec<u8> {
    message(&[
        VERSION,
        "registered",
        domain,
        &event.member,
        &event.key,
        event.credential.as_deref().unwrap_or_default(),
        &event.previous,
    ])
}

/// The message of a `MemberKeyRegistered`'s `possession`:
/// `timber-key/1`, `holds`, the member and the key.
pub(crate) fn holds_message(event: &MemberKeyRegistered) -> Vec<u8> {
    message(&[VERSION, "holds", &event.member, &event.key])
}

/// The message of a `MemberKeyRevoked` in the domain `domain`:
/// `timber-key/1`, `revoked`, the domain, the member, the key, the previous
/// digest and the revoker.
pub(crate) fn revoked_message(domain: &str, event: &MemberKeyRevoked) -> Vec<u8> {
    message(&[
        VERSION,
        "revoked",
        domain,
        &event.member,
        &event.key,
        &event.previous,
        &event.by,
    ])
}

/// The message of a `v2.MachineKeyRegistered` in the domain `domain`:
/// `timber-key/1`, `machine-registered`, the domain, the machine, the key,
/// the KMS key or an empty line, the previous digest or an empty line, the
/// size, the head and the signer.
pub(crate) fn machine_registered_message(
    domain: &str,
    event: &v2::MachineKeyRegistered,
) -> Vec<u8> {
    let kms = event.kms.as_ref().map_or("", |kms| &kms.0);
    let previous = event.previous.as_ref().map_or("", |previous| &previous.0);
    let size = event.size.0.to_string();
    message(&[
        VERSION,
        "machine-registered",
        domain,
        &event.machine.0,
        &event.key.0,
        kms,
        previous,
        &size,
        &event.head.0,
        &event.by.0,
    ])
}

/// The message of a `v2.MachineKeyRevoked` in the domain `domain`:
/// `timber-key/1`, `machine-revoked`, the domain, the machine, the key,
/// the previous digest, the size, the head and the signer.
pub(crate) fn machine_revoked_message(domain: &str, event: &v2::MachineKeyRevoked) -> Vec<u8> {
    let size = event.size.0.to_string();
    message(&[
        VERSION,
        "machine-revoked",
        domain,
        &event.machine.0,
        &event.key.0,
        &event.previous.0,
        &size,
        &event.head.0,
        &event.by.0,
    ])
}

/// The message of a `v1.HostKeyRevoked` in the domain `domain`:
/// `timber-key/1`, `host-revoked`, the domain, the host, the key, the
/// previous digest and the member who removed it.
pub(crate) fn host_revoked_message(domain: &str, event: &v1::HostKeyRevoked) -> Vec<u8> {
    message(&[
        VERSION,
        "host-revoked",
        domain,
        &event.host.0,
        &event.key.0,
        &event.previous.0,
        &event.by.0,
    ])
}

/// The statement of a host's signed registration, and its signature.
fn statement_of(signed: &v3::Signed) -> (Statement, &str) {
    match signed {
        v3::Signed::Attach {
            digest,
            origin,
            signature,
        } => (
            Statement::Attach {
                origin: origin.0.clone(),
                digest: digest.clone(),
            },
            &signature.0,
        ),
        v3::Signed::Connect {
            nonce,
            origin,
            signature,
            time,
        } => (
            Statement::Connect {
                origin: origin.0.clone(),
                time: time.0.clone(),
                nonce: nonce.0.clone(),
            },
            &signature.0,
        ),
        v3::Signed::Sync {
            nonce,
            origin,
            signature,
            store,
            time,
        } => (
            Statement::Sync {
                origin: origin.0.clone(),
                time: time.0.clone(),
                nonce: nonce.0.clone(),
                store: store.0.clone(),
            },
            &signature.0,
        ),
    }
}

/// A principal's chain of key events: the digest of its first, its id,
/// and of its last.
#[derive(Debug, Clone)]
struct Chain {
    first: String,
    last: String,
}

/// The key fold as the read walks the copy's events: each principal's
/// chain, the digest of the last setting of plain keys, the pure fold of key
/// steps, and each host key that a
/// `v1.HostKeyRegistered` registered and no `v3.HostKeyRegistered` has
/// signed yet.
#[derive(Debug, Clone, Default)]
pub(crate) struct KeyFold {
    chains: BTreeMap<Principal, Chain>,
    setting: Option<String>,
    keys: Keys,
    unsigned: BTreeSet<KeyData>,
    /// The owner's id, the domain's digest, where the ledger is a local
    /// domain's.
    owner: Option<String>,
}

/// What the read gives the key fold of each key event: its entry, its
/// digest, the digest of each entry before it, the domain's digest and the
/// calls' words.
pub(crate) struct Entry<'a> {
    /// The entry's number.
    pub(crate) number: u64,
    /// The entry's digest.
    pub(crate) digest: &'a str,
    /// The digest of each entry before it, entry 1 first.
    pub(crate) before: &'a [String],
    /// The domain's digest.
    pub(crate) domain: &'a str,
    /// The calls' words, whose first word begins a host's statement.
    pub(crate) calls: &'a CallLabels,
}

impl KeyFold {
    /// The fold of the ledger of the local domain whose digest is `domain`,
    /// its owner's id.
    pub(crate) fn local(domain: &str) -> KeyFold {
        KeyFold {
            keys: Keys {
                local: true,
                ..Keys::default()
            },
            owner: Some(domain.to_string()),
            ..KeyFold::default()
        }
    }

    /// The owner's id, where the ledger is a local domain's.
    pub(crate) fn owner(&self) -> Option<&str> {
        self.owner.as_deref()
    }

    /// Folds the key step `step`.
    pub(crate) fn step(&mut self, step: Step) -> Result<(), Fault> {
        self.keys.step(step)
    }

    /// The principal that signs as `by`: in an account's ledger a member,
    /// and in a local domain's its owner alone, or none where the ledger
    /// holds no key of such a signer.
    fn signer_of(&self, by: &str) -> Option<Principal> {
        let signs = match &self.owner {
            Some(owner) => by == owner,
            None => by.starts_with("mbr-"),
        };
        signs.then(|| Principal::Member(by.to_string()))
    }

    /// Reads the key event `event` at `entry`, or refuses it with the first
    /// check that it fails: its chain or a setting's place, a machine
    /// event's head, each signature, a host's statement, and then its step
    /// (weir-gives-nothing-from-a-ledger-copy-whose-events-do-not-fold).
    pub(crate) fn event(&mut self, entry: &Entry<'_>, event: KeyEvent) -> Result<(), Fault> {
        match event {
            KeyEvent::First(first) => {
                let member = Principal::Member(first.member.0.clone());
                self.chain(&member, None, true, entry)?;
                let key = key_of(&first.key.0)?;
                self.keys.step(Step {
                    entry: entry.number,
                    principal: member,
                    key,
                    change: Change::Registered {
                        credential: Some(first.credential.0.clone()),
                    },
                })
            }
            KeyEvent::FirstSigned(first) => {
                let member = Principal::Member(first.member.0.clone());
                self.chain(&member, None, true, entry)?;
                let key = key_of(&first.key.0)?;
                touched(
                    &key,
                    &first_key_message(entry.domain, &first),
                    &first.signature.0,
                )
                .map_err(|why| Fault::Signature {
                    part: Part::Signature,
                    signer: first.member.0.clone(),
                    why,
                })?;
                self.keys.step(Step {
                    entry: entry.number,
                    principal: member,
                    key,
                    change: Change::Registered {
                        credential: Some(first.credential.0),
                    },
                })
            }
            KeyEvent::PlainKeysSet(changed) => {
                let named = changed.previous.as_ref().map(|previous| &previous.0);
                if named != self.setting.as_ref() {
                    return Err(Fault::Setting {
                        named: named.cloned(),
                        last: self.setting.clone(),
                    });
                }
                self.signed_as(
                    &changed.by.0,
                    &changed.signature.0,
                    &plain_keys_message(entry.domain, &changed),
                    entry.number,
                )?;
                self.setting = Some(entry.digest.to_string());
                let allowed = matches!(changed.setting, v4::PlainKeyPolicyChangedSetting::Allowed);
                self.keys.set(entry.number, allowed);
                Ok(())
            }
            KeyEvent::MemberRegistered(registered) => {
                let member = Principal::Member(registered.member.clone());
                self.chain(&member, Some(&registered.previous), false, entry)?;
                let key = key_of(&registered.key)?;
                self.signed_by(
                    &member,
                    &registered.member,
                    &registered.signature,
                    &registered_message(entry.domain, &registered),
                    entry.number,
                )?;
                weir_sign::verify(
                    NAMESPACE,
                    &key,
                    &holds_message(&registered),
                    &registered.possession,
                )
                .map_err(|refusal| Fault::Signature {
                    part: Part::Possession,
                    signer: registered.member.clone(),
                    why: refusal.to_string(),
                })?;
                self.keys.step(Step {
                    entry: entry.number,
                    principal: member,
                    key,
                    change: Change::Registered {
                        credential: registered.credential,
                    },
                })
            }
            KeyEvent::MemberRevoked(revoked) => {
                let member = Principal::Member(revoked.member.clone());
                self.chain(&member, Some(&revoked.previous), false, entry)?;
                let key = key_of(&revoked.key)?;
                self.signed_as(
                    &revoked.by,
                    &revoked.signature,
                    &revoked_message(entry.domain, &revoked),
                    entry.number,
                )?;
                self.revoke(entry, member, key)
            }
            KeyEvent::HostRegistered(registered) => {
                let host = Principal::Host(registered.host.0.clone());
                let previous = registered
                    .previous
                    .as_ref()
                    .map(|previous| previous.0.as_str());
                self.chain(&host, previous, previous.is_none(), entry)?;
                let key = key_of(&registered.key.0)?;
                let data = key.key_data().clone();
                self.keys.step(Step {
                    entry: entry.number,
                    principal: host,
                    key,
                    change: Change::Registered { credential: None },
                })?;
                self.unsigned.insert(data);
                Ok(())
            }
            KeyEvent::HostRevoked(revoked) => {
                let host = Principal::Host(revoked.host.0.clone());
                self.chain(&host, Some(&revoked.previous.0), false, entry)?;
                let key = key_of(&revoked.key.0)?;
                if !revoked.by.0.starts_with(RESET) {
                    let Some(signature) = &revoked.signature else {
                        return Err(Fault::Unsigned {
                            by: revoked.by.0.clone(),
                        });
                    };
                    self.signed_as(
                        &revoked.by.0,
                        &signature.0,
                        &host_revoked_message(entry.domain, &revoked),
                        entry.number,
                    )?;
                }
                self.revoke(entry, host, key)
            }
            KeyEvent::MachineRegistered(registered) => {
                let machine = Principal::Machine(registered.machine.0.clone());
                let previous = registered
                    .previous
                    .as_ref()
                    .map(|previous| previous.0.as_str());
                self.chain(&machine, previous, previous.is_none(), entry)?;
                machine_head(entry, registered.size.0, &registered.head.0)?;
                let key = key_of(&registered.key.0)?;
                self.signed_as(
                    &registered.by.0,
                    &registered.signature.0,
                    &machine_registered_message(entry.domain, &registered),
                    entry.number,
                )?;
                self.keys.step(Step {
                    entry: entry.number,
                    principal: machine,
                    key,
                    change: Change::Registered { credential: None },
                })
            }
            KeyEvent::MachineRevoked(revoked) => {
                let machine = Principal::Machine(revoked.machine.0.clone());
                self.chain(&machine, Some(&revoked.previous.0), false, entry)?;
                machine_head(entry, revoked.size.0, &revoked.head.0)?;
                let key = key_of(&revoked.key.0)?;
                self.signed_as(
                    &revoked.by.0,
                    &revoked.signature.0,
                    &machine_revoked_message(entry.domain, &revoked),
                    entry.number,
                )?;
                self.revoke(entry, machine, key)
            }
            KeyEvent::HostSigned(signed) => {
                let host = Principal::Host(signed.host.0.clone());
                let previous = signed.previous.as_ref().map(|previous| previous.0.as_str());
                self.chain(&host, previous, previous.is_none(), entry)?;
                let key = key_of(&signed.key.0)?;
                let bytes =
                    key.key_data()
                        .ed25519()
                        .map(|key| key.0)
                        .ok_or_else(|| Fault::KeyLine {
                            line: signed.key.0.clone(),
                            why: "it is no Ed25519 key".to_string(),
                        })?;
                let (statement, signature) = statement_of(&signed.signed);
                check_statement(entry.calls, &bytes, &statement, signature).map_err(|refused| {
                    Fault::Statement {
                        why: refused.to_string(),
                    }
                })?;
                let data = key.key_data().clone();
                let stands = self
                    .keys
                    .standing(&host, entry.number)
                    .iter()
                    .any(|standing| *standing.key.key_data() == data);
                if stands && self.unsigned.remove(&data) {
                    return Ok(());
                }
                self.keys.step(Step {
                    entry: entry.number,
                    principal: host,
                    key,
                    change: Change::Registered { credential: None },
                })
            }
        }
    }

    /// Holds the key event of `principal` at `entry` to its chain: a first
    /// event, `first`, names no previous and comes of a principal with no
    /// key event, and every other names its principal's last digest
    /// (each-principals-key-events-form-their-own-chain). It then makes the
    /// entry the principal's last.
    pub(crate) fn chain(
        &mut self,
        principal: &Principal,
        previous: Option<&str>,
        first: bool,
        entry: &Entry<'_>,
    ) -> Result<(), Fault> {
        let last = self.chains.get(principal).map(|chain| chain.last.clone());
        let holds = if first {
            last.is_none() && previous.is_none()
        } else {
            last.is_some() && previous == last.as_deref()
        };
        if !holds {
            return Err(Fault::Chain {
                principal: principal.clone(),
                named: previous.map(str::to_string),
                last,
            });
        }
        let digest = entry.digest.to_string();
        self.chains
            .entry(principal.clone())
            .and_modify(|chain| chain.last.clone_from(&digest))
            .or_insert(Chain {
                first: digest.clone(),
                last: digest,
            });
        Ok(())
    }

    /// Holds a key event's or a setting's `signature` over `message` to a
    /// key that stands for `principal`, named `signer`, before the entry
    /// `entry`: the key that the signature carries must be one of them, the
    /// signature must verify under it, and in an account's ledger a touch
    /// must have signed it, whatever the setting of plain keys
    /// (who-signed-is-read-from-the-key,
    /// a-person-signs-each-act-with-the-key-itself).
    fn signed_by(
        &self,
        principal: &Principal,
        signer: &str,
        signature: &str,
        message: &[u8],
        entry: u64,
    ) -> Result<(), Fault> {
        let fault = |why: String| Fault::Signature {
            part: Part::Signature,
            signer: signer.to_string(),
            why,
        };
        let carried = weir_sign::signing_key(signature)
            .ok_or_else(|| fault("it is no signature that names its key".to_string()))?;
        let standing = self
            .keys
            .standing(principal, entry)
            .into_iter()
            .find(|standing| standing.key.key_data() == carried.key_data())
            .ok_or_else(|| fault(format!("no key that stands for {principal} signed it")))?;
        if self.owner.is_some() {
            return weir_sign::verify(NAMESPACE, &standing.key, message, signature)
                .map(|_| ())
                .map_err(|refusal| fault(refusal.to_string()));
        }
        touched(&standing.key, message, signature).map_err(fault)
    }

    /// Holds the signature of a key event by `by` over `message` to a key
    /// that stands for `by` before the entry `entry`.
    pub(crate) fn signed_as(
        &self,
        by: &str,
        signature: &str,
        message: &[u8],
        entry: u64,
    ) -> Result<(), Fault> {
        let Some(signer) = self.signer_of(by) else {
            return Err(Fault::Signature {
                part: Part::Signature,
                signer: by.to_string(),
                why: format!("the ledger holds no key of `{by}`"),
            });
        };
        self.signed_by(&signer, by, signature, message, entry)
    }

    /// The revocation of `key` for `principal` at `entry`.
    pub(crate) fn revoke(
        &mut self,
        entry: &Entry<'_>,
        principal: Principal,
        key: PublicKey,
    ) -> Result<(), Fault> {
        self.unsigned.remove(key.key_data());
        self.keys.step(Step {
            entry: entry.number,
            principal,
            key,
            change: Change::Revoked,
        })
    }

    /// The digest of `principal`'s first key event, its id.
    pub(crate) fn id(&self, principal: &Principal) -> Option<String> {
        self.chains.get(principal).map(|chain| chain.first.clone())
    }

    /// The pure fold of the key steps.
    pub(crate) fn keys(&self) -> &Keys {
        &self.keys
    }
}

/// Holds `signature` over `message` to `key` and to a touch: it verifies
/// under the key, and the key is a security key or a passkey, or why not.
fn touched(key: &PublicKey, message: &[u8], signature: &str) -> Result<(), String> {
    match weir_sign::verify(NAMESPACE, key, message, signature) {
        Ok(Touch::Yes) => Ok(()),
        Ok(Touch::No) => Err("a plain key made it, so no touch signed it".to_string()),
        Err(refusal) => Err(refusal.to_string()),
    }
}

/// Holds the `size` of a machine's event, or of a local owner's, to come before its entry, and its `head`
/// to be the digest of the entry `size`.
pub(crate) fn machine_head(entry: &Entry<'_>, size: i64, head: &str) -> Result<(), Fault> {
    let named = u64::try_from(size)
        .ok()
        .filter(|size| *size >= 1 && *size < entry.number)
        .and_then(|size| entry.before.get(usize::try_from(size - 1).ok()?));
    if named.map(String::as_str) == Some(head) {
        return Ok(());
    }
    Err(Fault::MachineHead {
        size,
        head: head.to_string(),
    })
}
