//! The keys of each member, machine and host of the account, read from the
//! key events under the copy's last head taken and checked again as every
//! copy checks them
//! (a-key-event-counts-only-with-its-domains-proof,
//! each-principals-key-events-form-their-own-chain,
//! a-key-the-ledger-has-held-is-never-registered-in-it-again,
//! a-policy-pins-its-trust-domain-by-its-first-entry).
//!
//! The fold keeps two things. [`Keys`] is the pure fold of key steps, each
//! a registration or a revocation of a key for a principal at an entry: it
//! refuses a key registered twice and a revocation of a key that does not
//! stand, and it answers the keys that stand at an entry and a key's
//! holder. [`KeyFold`] reads each key event before its step: its chain of
//! `previous` digests, a machine event's head, each `timber-key` signature
//! under a key that stands for its signer, and a host's signed
//! registration, checked with weir-attach's check of a host's statement.
//! Keys are compared by their key data, read from the OpenSSH line, never
//! by the comment. The fold reads no signer's role: the ledger's object
//! judged it before it wrote the event, and the read counts only events
//! under a head.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use ssh_key::public::KeyData;
use ssh_key::PublicKey;
use weir_attach::{check_statement, CallLabels, Statement};

use crate::events::{v1, v2, v3};
use crate::read::Fault;

/// The namespace of every key event's signature, which the ledger's schema
/// fixes.
const NAMESPACE: &str = "timber-key";

/// The first line of every key event's message, which the ledger's schema
/// fixes.
const VERSION: &str = "timber-key/1";

/// The principal of a reset of a stage's test drives, which removes a host
/// with no signature.
const RESET: &str = "test-drives:";

/// Whose key it is: a member by their id, a machine by its name, or a host
/// by its id, each as its key events name it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Principal {
    /// A member, by their id, `mbr-` and a UUID.
    Member(String),
    /// A machine, by its name in the account.
    Machine(String),
    /// A host, by its id, `hst-` and 32 hex digits.
    Host(String),
}

impl fmt::Display for Principal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Principal::Member(id) => write!(f, "the member `{id}`"),
            Principal::Machine(name) => write!(f, "the machine `{name}`"),
            Principal::Host(id) => write!(f, "the host `{id}`"),
        }
    }
}

/// A key that stands for a principal at an entry: the key, its
/// registration's entry, and a passkey's credential where it is one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StandingKey {
    /// The key, with no comment.
    pub key: PublicKey,
    /// The entry of its registration.
    pub registered: u64,
    /// A passkey's credential id, where the key is a passkey.
    pub credential: Option<String>,
}

/// The one principal that the ledger registered a key for before an
/// entry: the principal, its registration's entry, and its revocation's
/// where one comes before the entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Held {
    /// Whose key it is.
    pub principal: Principal,
    /// The entry of its registration.
    pub registered: u64,
    /// The entry of its revocation, where one comes before the entry
    /// asked.
    pub revoked: Option<u64>,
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

/// The pure fold of key steps: each key the ledger ever held, with its
/// holder, its registration and its revocation. A key stands for its
/// principal at an entry exactly where its registration comes before the
/// entry and no revocation of it does
/// (a-rule-over-every-input-is-one-property-test).
#[derive(Debug, Clone, Default)]
pub(crate) struct Keys {
    /// Each registration, in the log's order.
    registered: Vec<Registration>,
    /// The place in `registered` of each key the ledger ever held.
    held: BTreeMap<KeyData, usize>,
}

impl Keys {
    /// Folds `step`, or refuses it: a registration of a key that the ledger
    /// has held for any principal, standing or revoked, or a revocation of
    /// a key that does not stand for its principal before the step's entry
    /// (a-key-the-ledger-has-held-is-never-registered-in-it-again).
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
fn key_of(line: &str) -> Result<PublicKey, Fault> {
    let mut key = PublicKey::from_openssh(line).map_err(|error| Fault::KeyLine {
        line: line.to_string(),
        why: error.to_string(),
    })?;
    key.set_comment("");
    Ok(key)
}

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

/// The bytes of a message: each of `lines`, each ending in a newline, as
/// the ledger's schema lists them.
fn message(lines: &[&str]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for line in lines {
        bytes.extend_from_slice(line.as_bytes());
        bytes.push(b'\n');
    }
    bytes
}

/// The message of a `v1.MemberKeyRegistered`'s `signature` in the domain
/// `domain`: `timber-key/1`, `registered`, the domain, the member, the
/// key, the credential or an empty line, and the previous digest.
pub(crate) fn registered_message(domain: &str, event: &v1::MemberKeyRegistered) -> Vec<u8> {
    let credential = event
        .credential
        .as_ref()
        .map_or("", |credential| &credential.0);
    message(&[
        VERSION,
        "registered",
        domain,
        &event.member.0,
        &event.key.0,
        credential,
        &event.previous.0,
    ])
}

/// The message of a `v1.MemberKeyRegistered`'s `possession`:
/// `timber-key/1`, `holds`, the member and the key.
pub(crate) fn holds_message(event: &v1::MemberKeyRegistered) -> Vec<u8> {
    message(&[VERSION, "holds", &event.member.0, &event.key.0])
}

/// The message of a `v1.MemberKeyRevoked` in the domain `domain`:
/// `timber-key/1`, `revoked`, the domain, the member, the key, the previous
/// digest and the revoker.
pub(crate) fn revoked_message(domain: &str, event: &v1::MemberKeyRevoked) -> Vec<u8> {
    message(&[
        VERSION,
        "revoked",
        domain,
        &event.member.0,
        &event.key.0,
        &event.previous.0,
        &event.by.0,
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

/// The principal that signs as `by`: a member where it names one, or none
/// where it names a signer that the account's ledger holds no key for.
fn signer_of(by: &str) -> Option<Principal> {
    by.starts_with("mbr-")
        .then(|| Principal::Member(by.to_string()))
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
/// chain, the pure fold of key steps, and each host key that a
/// `v1.HostKeyRegistered` registered and no `v3.HostKeyRegistered` has
/// signed yet.
#[derive(Debug, Clone, Default)]
pub(crate) struct KeyFold {
    chains: BTreeMap<Principal, Chain>,
    keys: Keys,
    unsigned: BTreeSet<KeyData>,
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
    /// Reads the key event `event` at `entry`, or refuses it with the first
    /// check that it fails: its chain, a machine event's head, each
    /// signature, a host's statement, and then its step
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
            KeyEvent::MemberRegistered(registered) => {
                let member = Principal::Member(registered.member.0.clone());
                self.chain(&member, Some(&registered.previous.0), false, entry)?;
                let key = key_of(&registered.key.0)?;
                self.signed_by(
                    &member,
                    &registered.member.0,
                    Part::Signature,
                    &registered.signature.0,
                    &registered_message(entry.domain, &registered),
                    entry.number,
                )?;
                weir_sign::verify(
                    NAMESPACE,
                    &key,
                    &holds_message(&registered),
                    &registered.possession.0,
                )
                .map_err(|refusal| Fault::Signature {
                    part: Part::Possession,
                    signer: registered.member.0.clone(),
                    why: refusal.to_string(),
                })?;
                self.keys.step(Step {
                    entry: entry.number,
                    principal: member,
                    key,
                    change: Change::Registered {
                        credential: registered.credential.map(|credential| credential.0),
                    },
                })
            }
            KeyEvent::MemberRevoked(revoked) => {
                let member = Principal::Member(revoked.member.0.clone());
                self.chain(&member, Some(&revoked.previous.0), false, entry)?;
                let key = key_of(&revoked.key.0)?;
                self.signed_as(
                    &revoked.by.0,
                    &revoked.signature.0,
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
    fn chain(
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

    /// Holds the `part` of a key event, `signature`, over `message`, to a
    /// key that stands for `principal`, named `signer`, before the entry
    /// `entry`: the key that the signature carries must be one of them, and
    /// the signature must verify under it
    /// (who-signed-is-read-from-the-key).
    fn signed_by(
        &self,
        principal: &Principal,
        signer: &str,
        part: Part,
        signature: &str,
        message: &[u8],
        entry: u64,
    ) -> Result<(), Fault> {
        let fault = |why: String| Fault::Signature {
            part,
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
        weir_sign::verify(NAMESPACE, &standing.key, message, signature)
            .map(|_| ())
            .map_err(|refusal| fault(refusal.to_string()))
    }

    /// Holds the signature of a key event by `by` over `message` to a key
    /// that stands for `by` before the entry `entry`.
    fn signed_as(
        &self,
        by: &str,
        signature: &str,
        message: &[u8],
        entry: u64,
    ) -> Result<(), Fault> {
        let Some(signer) = signer_of(by) else {
            return Err(Fault::Signature {
                part: Part::Signature,
                signer: by.to_string(),
                why: format!("the account's ledger holds no key of `{by}`"),
            });
        };
        self.signed_by(&signer, by, Part::Signature, signature, message, entry)
    }

    /// The revocation of `key` for `principal` at `entry`.
    fn revoke(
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

/// Holds a machine event's `size` to come before its entry, and its `head`
/// to be the digest of the entry `size`.
fn machine_head(entry: &Entry<'_>, size: i64, head: &str) -> Result<(), Fault> {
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
