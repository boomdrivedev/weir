//! A test's ledger, built event by event as the kit's fake cloud writes it:
//! each entry's digest, the leaf of the event as the fake cloud gives it,
//! with its client and session; each principal's last key event; and each
//! key event signed in `timber-key` by weir-sign's software keys, as a
//! security key signs (person-signature, weir-sign's software keys). The
//! messages are built here from the schema's lines, apart from the
//! reader's own builder.

use std::collections::BTreeMap;

use serde_json::{json, Value};
use ssh_key::PublicKey;
use weir_resident::kit::cloud::{CLIENT, SESSION};
use weir_sign::soft::{Made, SoftKey};
use weir_tree::{leaf, Event};

use super::{at, member, taken_over, Scene, SIGNATURE};

/// The namespace of every key event's signature.
pub(crate) const NAMESPACE: &str = "timber-key";

/// A host of the tests, `hst-` and 32 hex digits.
pub(crate) fn host(n: u32) -> String {
    format!("hst-{n:032x}")
}

/// The attach code of the tests' host keys.
pub(crate) const CODE: &str = "2a9d4f6c-3e1b-4a7d-8c5e-9f0b1d2e3c4a";

/// A security key of the type `sk-ecdsa-sha2-nistp256@openssh.com` from
/// `seed`, a member's key.
pub(crate) fn person(seed: u8) -> SoftKey {
    SoftKey::new(Made::EcdsaSk, seed)
}

/// A plain `ssh-ed25519` key from `seed`, a machine's, a host's or a
/// member's key.
pub(crate) fn plain(seed: u8) -> SoftKey {
    SoftKey::new(Made::Plain, seed)
}

/// A passkey from `seed`, a member's key.
pub(crate) fn passkey(seed: u8) -> SoftKey {
    SoftKey::new(Made::Passkey, seed)
}

/// The credential id of the tests' passkeys.
pub(crate) const CREDENTIAL: &str = "credential-1";

/// The chain of a test's settings of plain keys, in the place of a
/// principal's name.
pub(crate) const SETTINGS: &str = "plain-keys";

/// `key`'s OpenSSH line, with no comment.
pub(crate) fn line_of(key: &PublicKey) -> String {
    key.to_openssh().unwrap()
}

/// `soft`'s OpenSSH line, with no comment.
pub(crate) fn line(soft: &SoftKey) -> String {
    line_of(&soft.public_key())
}

/// The bytes of `lines`, each ending in a newline.
pub(crate) fn message(lines: &[&str]) -> Vec<u8> {
    lines
        .iter()
        .flat_map(|line| format!("{line}\n").into_bytes())
        .collect()
}

/// A test's ledger: its events, each `(name, args)` in the log's order, and
/// the digest of each principal's last key event, by its id or name, and of
/// the last setting of plain keys, by [`SETTINGS`].
#[derive(Debug, Default)]
pub(crate) struct Log {
    events: Vec<(&'static str, Value)>,
    last: BTreeMap<String, String>,
}

impl Log {
    /// An empty ledger.
    pub(crate) fn new() -> Log {
        Log::default()
    }

    /// Appends the event `name` with `args`, and gives its entry.
    pub(crate) fn push(&mut self, name: &'static str, args: Value) -> u64 {
        self.events.push((name, args));
        self.len()
    }

    /// Appends the key event `name` with `args` of the principal `of`, whose
    /// last key event it becomes, and gives its entry.
    pub(crate) fn push_key(&mut self, of: &str, name: &'static str, args: Value) -> u64 {
        let entry = self.push(name, args);
        self.last.insert(of.to_string(), self.digest(entry));
        entry
    }

    /// The number of entries.
    pub(crate) fn len(&self) -> u64 {
        self.events.len() as u64
    }

    /// The digest of the entry `entry`, as the fake cloud writes it:
    /// `sha256:` and the lowercase hex of its leaf.
    pub(crate) fn digest(&self, entry: u64) -> String {
        let (name, args) = &self.events[usize::try_from(entry - 1).unwrap()];
        let event = Event {
            number: entry,
            parent: entry - 1,
            name: (*name).to_string(),
            args: args.clone(),
            client: CLIENT.to_string(),
            session: SESSION.to_string(),
        };
        let hex: String = leaf(&event).0.iter().map(|b| format!("{b:02x}")).collect();
        format!("sha256:{hex}")
    }

    /// The domain's digest, entry 1's.
    pub(crate) fn domain(&self) -> String {
        self.digest(1)
    }

    /// Makes `digest` the last key event of `of`, as the next key event of
    /// `of` names it.
    pub(crate) fn set_last(&mut self, of: &str, digest: &str) {
        self.last.insert(of.to_string(), digest.to_string());
    }

    /// Whether `of` has a key event.
    pub(crate) fn has_key_events(&self, of: &str) -> bool {
        self.last.contains_key(of)
    }

    /// The digest of the last key event of `of`.
    pub(crate) fn last(&self, of: &str) -> String {
        self.last
            .get(of)
            .cloned()
            .expect("a key event of the principal")
    }

    /// The events from the entry `from` on, each `(name, args)`.
    pub(crate) fn from(&self, from: u64) -> Vec<(&'static str, Value)> {
        self.events[usize::try_from(from - 1).unwrap()..].to_vec()
    }

    /// The scene whose fake cloud wrote every event, and whose copy took
    /// the head over them all.
    pub(crate) async fn taken(&self) -> Scene {
        taken_over(self.from(1)).await
    }

    /// Appends a `v1.DriveStarted`, an event of no team, no key and no
    /// head.
    pub(crate) fn nothing(&mut self) -> u64 {
        let drive = format!("0bc8f58a-dcdf-80a9-974d-{:012x}", self.len() + 1);
        self.push(
            "v1.DriveStarted",
            json!({"drive": drive, "member": member(1), "signature": SIGNATURE, "at": at("09:00")}),
        )
    }

    /// Appends a `v1.FirstKeyRegistered` of `member`'s key `key`.
    pub(crate) fn first_key(&mut self, member: &str, key: &SoftKey) -> u64 {
        self.push_key(
            member,
            "v1.FirstKeyRegistered",
            json!({
                "member": member,
                "credential": CREDENTIAL,
                "key": line(key),
                "signedIn": at("08:00"),
                "at": at("09:00"),
            }),
        )
    }

    /// The arguments of a `v4.FirstKeySigned` of `member`'s passkey `key`,
    /// signed by `signer` over the domain's digest `domain`.
    pub(crate) fn first_key_signed_args(
        member: &str,
        key: &SoftKey,
        domain: &str,
        signer: &SoftKey,
    ) -> Value {
        let signed = message(&["timber-key/1", "first-key", domain, member]);
        json!({
            "member": member,
            "credential": CREDENTIAL,
            "key": line(key),
            "signedIn": at("08:00"),
            "signature": signer.sign(NAMESPACE, &signed),
            "at": at("09:00"),
        })
    }

    /// Appends a `v4.FirstKeySigned` of `member`'s passkey `key`, signed by
    /// it over this ledger's domain.
    pub(crate) fn first_key_signed(&mut self, member: &str, key: &SoftKey) -> u64 {
        let args = Log::first_key_signed_args(member, key, &self.domain(), key);
        self.push_key(member, "v4.FirstKeySigned", args)
    }

    /// The arguments of a `v4.PlainKeyPolicyChanged` to `setting` by the
    /// member `by`, which names `previous`, signed by `signer`.
    pub(crate) fn plain_keys_args(
        &self,
        setting: &str,
        previous: Option<&str>,
        by: &str,
        signer: &SoftKey,
    ) -> Value {
        let signed = message(&[
            "timber-key/1",
            "plain-keys",
            &self.domain(),
            setting,
            previous.unwrap_or_default(),
            by,
        ]);
        let mut args = json!({
            "setting": setting,
            "by": by,
            "signature": signer.sign(NAMESPACE, &signed),
            "at": at("09:30"),
        });
        if let Some(previous) = previous {
            args["previous"] = json!(previous);
        }
        args
    }

    /// Appends a `v4.PlainKeyPolicyChanged` to `setting` by the member `by`,
    /// after the last setting where there is one, signed by `signer`.
    pub(crate) fn plain_keys(&mut self, setting: &str, by: &str, signer: &SoftKey) -> u64 {
        let previous = self.last.get(SETTINGS).cloned();
        let args = self.plain_keys_args(setting, previous.as_deref(), by, signer);
        self.push_key(SETTINGS, "v4.PlainKeyPolicyChanged", args)
    }

    /// The arguments of a `MemberKeyRegistered`, of version 1 or 4, of
    /// `member`'s new key
    /// `key`, after its last key event, signed by `signer` and held by
    /// `key`.
    pub(crate) fn member_key_args(&self, member: &str, key: &SoftKey, signer: &SoftKey) -> Value {
        let previous = self.last(member);
        let signed = message(&[
            "timber-key/1",
            "registered",
            &self.domain(),
            member,
            &line(key),
            "",
            &previous,
        ]);
        let holds = message(&["timber-key/1", "holds", member, &line(key)]);
        json!({
            "member": member,
            "key": line(key),
            "previous": previous,
            "signature": signer.sign(NAMESPACE, &signed),
            "possession": key.sign(NAMESPACE, &holds),
            "at": at("10:00"),
        })
    }

    /// Appends a `v1.MemberKeyRegistered` of `member`'s new key `key`,
    /// signed by `signer`.
    pub(crate) fn member_key(&mut self, member: &str, key: &SoftKey, signer: &SoftKey) -> u64 {
        let args = self.member_key_args(member, key, signer);
        self.push_key(member, "v1.MemberKeyRegistered", args)
    }

    /// Appends a `v4.MemberKeyRegistered` of `member`'s new key `key`, which
    /// may be a plain key, signed by `signer`.
    pub(crate) fn member_key_v4(&mut self, member: &str, key: &SoftKey, signer: &SoftKey) -> u64 {
        let args = self.member_key_args(member, key, signer);
        self.push_key(member, "v4.MemberKeyRegistered", args)
    }

    /// The arguments of a `MemberKeyRevoked`, of version 1 or 4, of
    /// `member`'s key `key` by the member `by`, signed by `signer`.
    pub(crate) fn revoke_member_key_args(
        &self,
        member: &str,
        key: &PublicKey,
        by: &str,
        signer: &SoftKey,
    ) -> Value {
        let previous = self.last(member);
        let signed = message(&[
            "timber-key/1",
            "revoked",
            &self.domain(),
            member,
            &line_of(key),
            &previous,
            by,
        ]);
        json!({
            "member": member,
            "key": line_of(key),
            "by": by,
            "previous": previous,
            "signature": signer.sign(NAMESPACE, &signed),
            "at": at("11:00"),
        })
    }

    /// Appends a `v1.MemberKeyRevoked` of `member`'s key `key` by `member`,
    /// signed by `signer`.
    pub(crate) fn revoke_member_key(
        &mut self,
        member: &str,
        key: &SoftKey,
        signer: &SoftKey,
    ) -> u64 {
        let args = self.revoke_member_key_args(member, &key.public_key(), member, signer);
        self.push_key(member, "v1.MemberKeyRevoked", args)
    }

    /// Appends a `v4.MemberKeyRevoked` of `member`'s key `key`, which may be
    /// a plain key, by `member`, signed by `signer`.
    pub(crate) fn revoke_member_key_v4(
        &mut self,
        member: &str,
        key: &SoftKey,
        signer: &SoftKey,
    ) -> u64 {
        let args = self.revoke_member_key_args(member, &key.public_key(), member, signer);
        self.push_key(member, "v4.MemberKeyRevoked", args)
    }

    /// The arguments of a `v2.MachineKeyRegistered` of `machine`'s key
    /// `key`, at the head of size `size` that the member `by` read and
    /// signed with `signer`, after the machine's last key event where it
    /// has one.
    pub(crate) fn machine_key_args(
        &self,
        machine: &str,
        key: &SoftKey,
        size: u64,
        by: &str,
        signer: &SoftKey,
    ) -> Value {
        let previous = self.last.get(machine).cloned();
        let head = self.digest(size);
        let size_text = size.to_string();
        let signed = message(&[
            "timber-key/1",
            "machine-registered",
            &self.domain(),
            machine,
            &line(key),
            "",
            previous.as_deref().unwrap_or_default(),
            &size_text,
            &head,
            by,
        ]);
        let mut args = json!({
            "machine": machine,
            "key": line(key),
            "size": size,
            "head": head,
            "by": by,
            "signature": signer.sign(NAMESPACE, &signed),
            "at": at("12:00"),
        });
        if let Some(previous) = previous {
            args["previous"] = json!(previous);
        }
        args
    }

    /// Appends a `v2.MachineKeyRegistered` of `machine`'s key `key`, at the
    /// head of size `size`, signed by the member `by` with `signer`.
    pub(crate) fn machine_key(
        &mut self,
        machine: &str,
        key: &SoftKey,
        size: u64,
        by: &str,
        signer: &SoftKey,
    ) -> u64 {
        let args = self.machine_key_args(machine, key, size, by, signer);
        self.push_key(machine, "v2.MachineKeyRegistered", args)
    }

    /// Appends a `v2.MachineKeyRevoked` of `machine`'s key `key`, at the
    /// head of size `size`, signed by the member `by` with `signer`.
    pub(crate) fn revoke_machine_key(
        &mut self,
        machine: &str,
        key: &SoftKey,
        size: u64,
        by: &str,
        signer: &SoftKey,
    ) -> u64 {
        let previous = self.last(machine);
        let head = self.digest(size);
        let size_text = size.to_string();
        let signed = message(&[
            "timber-key/1",
            "machine-revoked",
            &self.domain(),
            machine,
            &line(key),
            &previous,
            &size_text,
            &head,
            by,
        ]);
        let args = json!({
            "machine": machine,
            "key": line(key),
            "previous": previous,
            "size": size,
            "head": head,
            "by": by,
            "signature": signer.sign(NAMESPACE, &signed),
            "at": at("13:00"),
        });
        self.push_key(machine, "v2.MachineKeyRevoked", args)
    }

    /// Appends a `v1.HostKeyRegistered` of `host`'s key line `key`, after
    /// the host's last key event where it has one.
    pub(crate) fn host_key(&mut self, host: &str, key: &str) -> u64 {
        let mut args = json!({"host": host, "key": key, "code": CODE, "at": at("14:00")});
        if let Some(previous) = self.last.get(host) {
            args["previous"] = json!(previous);
        }
        self.push_key(host, "v1.HostKeyRegistered", args)
    }

    /// The arguments of a `v1.HostKeyRevoked` of `host`'s key line `key`
    /// by the member `by`, signed by `signer`, or carrying no signature
    /// where none.
    pub(crate) fn revoke_host_key_args(
        &self,
        host: &str,
        key: &str,
        by: &str,
        signer: Option<&SoftKey>,
    ) -> Value {
        let previous = self.last(host);
        let signed = message(&[
            "timber-key/1",
            "host-revoked",
            &self.domain(),
            host,
            key,
            &previous,
            by,
        ]);
        let mut args = json!({
            "host": host,
            "key": key,
            "code": CODE,
            "by": by,
            "previous": previous,
            "at": at("15:00"),
        });
        if let Some(signer) = signer {
            args["signature"] = json!(signer.sign(NAMESPACE, &signed));
        }
        args
    }
}
