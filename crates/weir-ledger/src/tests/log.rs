//! A test's ledger, built event by event as the kit's fake cloud writes it:
//! each entry's digest, the leaf of the event as the fake cloud gives it,
//! with its client and session; each principal's last key event and each
//! member's last role event, and the last entry of a drive's access; each key event signed in `timber-key` and each
//! role event and each entry of a drive's access in `timber-grant` by weir-sign's software keys, as a security
//! key signs (person-signature, weir-sign's software keys); and each host's
//! key signed by itself, as a host attaches. The
//! messages are built here from the schema's lines, apart from the
//! reader's own builder.

use std::collections::BTreeMap;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use ed25519_dalek::{Signer as _, SigningKey};
use serde_json::{json, Value};
use ssh_key::public::{Ed25519PublicKey, KeyData};
use ssh_key::PublicKey;
use weir_resident::kit::cloud::{CLIENT, SESSION};
use weir_sign::soft::{Made, SoftKey};
use weir_tree::{leaf, Event};

use super::{at, member, taken_over, Scene, SIGNATURE};

/// The namespace of every key event's signature.
pub(crate) const NAMESPACE: &str = "timber-key";

/// The namespace of the signature of every role event and every entry of a
/// drive's access.
pub(crate) const GRANTS: &str = "timber-grant";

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

/// The chain of the role events of `member`, in the place of a principal's
/// name.
fn roles_of(member: &str) -> String {
    format!("roles {member}")
}

/// The drive whose access the tests' entries change.
const ACCESS_DRIVE: &str = "0bc8f58a-dcdf-80a9-974d-000000000004";

/// The chain of the entries of that drive's access, in the place of a
/// principal's name.
const ACCESS: &str = "drive access";

/// The origin that the tests' statements bind.
const ORIGIN: &str = "https://cloud.example";

/// The attach code's digest that the tests' attach statements bind.
const CODE_DIGEST: &str = "sha256:85bd7254a391e33fcc25fb2d7a9a3db401ad257d0f107b2f77a73afb41abd7f9";

/// The OpenSSH line of the Ed25519 key `key`.
pub(crate) fn host_line(key: &SigningKey) -> String {
    let data = KeyData::Ed25519(Ed25519PublicKey(key.verifying_key().to_bytes()));
    line_of(&PublicKey::new(data, ""))
}

/// The host's key of `seed`, the one that [`plain`] gives.
pub(crate) fn host_seed(seed: u8) -> SigningKey {
    SigningKey::from_bytes(&[seed; 32])
}

/// The `signed` of an attach of the host key `key` at [`ORIGIN`], signed by
/// `signer` under the word `example`, its context built here byte by byte:
/// `example.v1 attach`, then the origin, the code's digest and the key's
/// 32 bytes, each after a NUL byte.
fn attach_signed(key: &SigningKey, signer: &SigningKey) -> Value {
    let mut context = b"example.v1 attach".to_vec();
    for field in [
        ORIGIN.as_bytes(),
        CODE_DIGEST.as_bytes(),
        key.verifying_key().as_bytes(),
    ] {
        context.push(0);
        context.extend_from_slice(field);
    }
    let signature = URL_SAFE_NO_PAD.encode(signer.sign(&context).to_bytes());
    json!({"call": "attach", "origin": ORIGIN, "digest": CODE_DIGEST, "signature": signature})
}

/// The arguments of a `v1.HostKeyRegistered` of `host`'s first key `key`,
/// whose attach `signer` signed.
pub(crate) fn host_key_args(host: &str, key: &SigningKey, signer: &SigningKey) -> Value {
    json!({
        "host": host,
        "key": host_line(key),
        "code": CODE,
        "by": member(1),
        "signed": attach_signed(key, signer),
        "at": at("14:00"),
    })
}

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

    /// The arguments of a `v1.FirstKeyRegistered` of `member`'s key `key`,
    /// for which `vouched_by` stands.
    pub(crate) fn first_key_args(member: &str, key: &SoftKey, vouched_by: Value) -> Value {
        json!({
            "member": member,
            "credential": CREDENTIAL,
            "key": line(key),
            "vouchedBy": vouched_by,
            "at": at("09:00"),
        })
    }

    /// Appends a `v1.FirstKeyRegistered` of `member`'s key `key`, for which
    /// a sign-in five minutes before it stands.
    pub(crate) fn first_key(&mut self, member: &str, key: &SoftKey) -> u64 {
        let vouched_by = json!({"is": "sign_in", "signedIn": at("08:55")});
        let args = Log::first_key_args(member, key, vouched_by);
        self.push_key(member, "v1.FirstKeyRegistered", args)
    }

    /// The `vouchedBy` of `member`'s passkey at a visit an hour after their
    /// sign-in, signed by `signer` over the domain's digest `domain`.
    pub(crate) fn passkey_vouches(member: &str, domain: &str, signer: &SoftKey) -> Value {
        let signed = message(&["timber-key/1", "first-key", domain, member]);
        json!({
            "is": "passkey",
            "signedIn": at("08:00"),
            "signature": signer.sign(NAMESPACE, &signed),
        })
    }

    /// Appends a `v1.FirstKeyRegistered` of `member`'s passkey `key`, signed
    /// by it over this ledger's domain.
    pub(crate) fn first_key_signed(&mut self, member: &str, key: &SoftKey) -> u64 {
        let vouched_by = Log::passkey_vouches(member, &self.domain(), key);
        let args = Log::first_key_args(member, key, vouched_by);
        self.push_key(member, "v1.FirstKeyRegistered", args)
    }

    /// The digest of the last role event of `member`, or none.
    pub(crate) fn last_role(&self, member: &str) -> Option<String> {
        self.last.get(&roles_of(member)).cloned()
    }

    /// Appends the role event `name` with `args` of `member`, whose last role
    /// event it becomes.
    pub(crate) fn push_role(&mut self, member: &str, name: &'static str, args: Value) -> u64 {
        self.push_key(&roles_of(member), name, args)
    }

    /// Appends a `v1.RoleGranted` of `role` to `member`, for which
    /// `given_by` stands.
    pub(crate) fn role(&mut self, member: &str, role: &str, given_by: Value) -> u64 {
        let args = json!({
            "member": member,
            "role": role,
            "givenBy": given_by,
            "at": at("09:10"),
        });
        self.push_role(member, "v1.RoleGranted", args)
    }

    /// The `givenBy` of a grant of `role` to `member` by the member `by`,
    /// which names `previous`, signed by `signer`.
    pub(crate) fn member_gives(
        &self,
        member: &str,
        role: &str,
        previous: Option<&str>,
        by: &str,
        signer: &SoftKey,
    ) -> Value {
        let signed = message(&[
            "timber-grant/1",
            "role-granted",
            &self.domain(),
            member,
            role,
            previous.unwrap_or_default(),
            by,
        ]);
        json!({
            "is": "member",
            "member": by,
            "previous": previous,
            "signature": signer.sign(GRANTS, &signed),
        })
    }

    /// Appends a `v1.RoleGranted` of `role` to `member` by the member `by`,
    /// after the member's last role event, signed by `signer`.
    pub(crate) fn grant(&mut self, member: &str, role: &str, by: &str, signer: &SoftKey) -> u64 {
        let previous = self.last_role(member);
        let given_by = self.member_gives(member, role, previous.as_deref(), by, signer);
        self.role(member, role, given_by)
    }

    /// The arguments of a `v1.RoleRemoved` of `role` from `member` by the
    /// member `by`, which names `previous`, signed by `signer`.
    pub(crate) fn remove_role_args(
        &self,
        member: &str,
        role: &str,
        previous: &str,
        by: &str,
        signer: &SoftKey,
    ) -> Value {
        let signed = message(&[
            "timber-grant/1",
            "role-removed",
            &self.domain(),
            member,
            role,
            previous,
            by,
        ]);
        json!({
            "member": member,
            "role": role,
            "by": by,
            "previous": previous,
            "signature": signer.sign(GRANTS, &signed),
            "at": at("09:20"),
        })
    }

    /// Appends a `v1.RoleRemoved` of `role` from `member` by the member `by`,
    /// after the member's last role event, signed by `signer`.
    pub(crate) fn remove_role(
        &mut self,
        member: &str,
        role: &str,
        by: &str,
        signer: &SoftKey,
    ) -> u64 {
        let previous = self.last_role(member).expect("a role event of the member");
        let args = self.remove_role_args(member, role, &previous, by, signer);
        self.push_role(member, "v1.RoleRemoved", args)
    }

    /// The signature by `signer` of the entry of a drive's access that `args`
    /// hold: a grant, which has a role, or a removal.
    pub(crate) fn access_signed(&self, args: &Value, signer: &SoftKey) -> String {
        let text = |value: &Value| value.as_str().unwrap_or_default().to_string();
        let to = &args["to"];
        let id = to.get("team").unwrap_or(&to["member"]);
        let mut lines = vec![
            "timber-grant/1".to_string(),
            "drive-access-removed".to_string(),
            self.domain(),
            text(&args["drive"]),
            text(&to["is"]),
            text(id),
        ];
        if let Some(role) = args.get("role") {
            lines[1] = "drive-access-granted".to_string();
            lines.push(text(role));
        }
        lines.extend([text(&args["previous"]), text(&args["by"])]);
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        signer.sign(GRANTS, &message(&lines))
    }

    /// The arguments of a `v1.DriveAccessGranted` of `role` to `to`, or with no
    /// role of a `v1.DriveAccessRemoved`, by the member `by`, after the drive's
    /// last entry of its access, signed by `signer`.
    pub(crate) fn access_args(
        &self,
        to: &Value,
        role: Option<&str>,
        by: &str,
        signer: &SoftKey,
    ) -> Value {
        let mut args = json!({
            "drive": ACCESS_DRIVE,
            "to": to,
            "by": by,
            "at": at("09:40"),
        });
        if let Some(role) = role {
            args["role"] = json!(role);
        }
        if let Some(previous) = self.last.get(ACCESS) {
            args["previous"] = json!(previous);
        }
        args["signature"] = json!(self.access_signed(&args, signer));
        args
    }

    /// Appends the entry of [`Log::access_args`].
    pub(crate) fn access(
        &mut self,
        to: &Value,
        role: Option<&str>,
        by: &str,
        signer: &SoftKey,
    ) -> u64 {
        let args = self.access_args(to, role, by, signer);
        let name = match role {
            Some(_) => "v1.DriveAccessGranted",
            None => "v1.DriveAccessRemoved",
        };
        self.push_key(ACCESS, name, args)
    }

    /// The arguments of a `v1.PlainKeyPolicyChanged` to `setting` by the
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

    /// Appends a `v1.PlainKeyPolicyChanged` to `setting` by the member `by`,
    /// after the last setting where there is one, signed by `signer`.
    pub(crate) fn plain_keys(&mut self, setting: &str, by: &str, signer: &SoftKey) -> u64 {
        let previous = self.last.get(SETTINGS).cloned();
        let args = self.plain_keys_args(setting, previous.as_deref(), by, signer);
        self.push_key(SETTINGS, "v1.PlainKeyPolicyChanged", args)
    }

    /// The arguments of a `v1.MemberKeyRegistered` of `member`'s new key
    /// `key`, which may be a plain key, after its last key event, signed by `signer` and held by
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

    /// The arguments of a `v1.MemberKeyRevoked` of `member`'s key
    /// `key`, which may be a plain key, by the member `by`, signed by `signer`.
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

    /// The arguments of a `v1.MachineKeyRegistered` of `machine`'s key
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

    /// Appends a `v1.MachineKeyRegistered` of `machine`'s key `key`, at the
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
        self.push_key(machine, "v1.MachineKeyRegistered", args)
    }

    /// Appends a `v1.MachineKeyRevoked` of `machine`'s key `key`, at the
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
        self.push_key(machine, "v1.MachineKeyRevoked", args)
    }

    /// Appends a `v1.HostKeyRegistered` of `host`'s first key, [`plain`]'s
    /// of `seed`, signed by itself.
    pub(crate) fn host_key(&mut self, host: &str, seed: u8) -> u64 {
        let key = host_seed(seed);
        self.push_key(
            host,
            "v1.HostKeyRegistered",
            host_key_args(host, &key, &key),
        )
    }

    /// The arguments of a `v1.HostKeyRevoked` of `host`'s key, [`plain`]'s of
    /// `seed`, by the member `by`, signed by `signer`.
    pub(crate) fn revoke_host_key_args(
        &self,
        host: &str,
        seed: u8,
        by: &str,
        signer: &SoftKey,
    ) -> Value {
        let (key, previous) = (line(&plain(seed)), self.last(host));
        let signed = message(&[
            "timber-key/1",
            "host-revoked",
            &self.domain(),
            host,
            &key,
            &previous,
            by,
        ]);
        json!({
            "host": host,
            "key": key,
            "code": CODE,
            "removedBy": {
                "is": "member",
                "member": by,
                "signature": signer.sign(NAMESPACE, &signed),
            },
            "previous": previous,
            "at": at("15:00"),
        })
    }
}
