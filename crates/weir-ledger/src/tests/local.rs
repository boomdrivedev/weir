//! A computer's own ledger, read with no cloud and proved by its owner's
//! signatures (ledger-local). Each test's copy is opened with no `host.toml`,
//! its events are committed as a tool commits them, and each entry is signed
//! by plain keys that the test makes, so no signature marks a touch
//! (no-gate-task-signs-with-a-persons-key). The messages are built here from
//! the schema's lines, apart from the reader's own builders.

use serde_json::{json, Value};
use tempfile::TempDir;
use weir_resident::store::{open, OpenStore};
use weir_resident::tasks::Tasks;
use weir_sign::soft::SoftKey;

use super::keys::{data, standing};
use super::log::{host, host_key_args, host_seed, line, message, person, plain, Log, NAMESPACE};
use super::{
    at, build, folders, made, member, runtime, stood, team, words, ACCOUNT, PREVIOUS, SIGNATURE,
};
use crate::events::Event;
use crate::read::digest_of;
use crate::{
    At, Counted, Fault, Held, Known, Ledger, LogEntry, Part, PlainKeys, Principal, TrustDomain,
    Unread, Words,
};

/// The machine of the tests.
pub(super) const MACHINE: &str = "deploy";

/// A ledger's copy with no backend, in a scratch folder of its own.
pub(super) struct Own {
    _root: TempDir,
    _tasks: Tasks,
    pub(super) copy: OpenStore,
    /// The digest of the last key event of the owner's.
    last: String,
}

impl Own {
    /// The empty copy of `id`, an account's or [`crate::LOCAL`].
    pub(super) async fn empty(id: &str) -> Own {
        let root = tempfile::tempdir().unwrap();
        let tasks = Tasks::new();
        let opening = crate::opening(&folders(root.path()), id, build());
        let copy = open(opening, tasks.tracker(), tasks.token().clone())
            .await
            .expect("the copy opens");
        Own {
            _root: root,
            _tasks: tasks,
            copy,
            last: String::new(),
        }
    }

    /// A computer's own ledger whose first entry `key` makes and signs.
    pub(super) async fn made(key: &SoftKey) -> Own {
        let mut own = Own::empty(crate::LOCAL).await;
        own.add_owners("v1.LocalDomainMade", first(key, key)).await;
        own
    }

    /// Commits the event `name` with `args`, and gives its entry.
    pub(super) async fn add(&self, name: &str, args: Value) -> u64 {
        let input = Event::read(name, args)
            .and_then(|event| event.input())
            .unwrap_or_else(|refused| panic!("{name}: {refused}"));
        self.copy
            .commit(vec![input])
            .await
            .unwrap_or_else(|refused| panic!("{name}: {refused}"));
        self.size()
    }

    /// Commits the owner's key event `name` with `args`, whose digest the
    /// next one names.
    pub(super) async fn add_owners(&mut self, name: &str, args: Value) -> u64 {
        let entry = self.add(name, args).await;
        self.last = self.digest(entry);
        entry
    }

    /// The number of entries.
    pub(super) fn size(&self) -> u64 {
        self.copy.history().unwrap().len() as u64
    }

    /// The digest of the entry `entry`.
    pub(super) fn digest(&self, entry: u64) -> String {
        let place = usize::try_from(entry - 1).unwrap();
        digest_of(&self.copy.history().unwrap()[place])
    }

    /// The owner's id.
    pub(super) fn owner(&self) -> String {
        self.digest(1)
    }

    /// The owner as a principal.
    pub(super) fn principal(&self) -> Principal {
        Principal::Member(self.owner())
    }

    /// The arguments of the change `kind` of the owner's key `key`, signed by
    /// `signer` at the ledger's last entry.
    pub(super) fn change(&self, kind: &str, key: &SoftKey, signer: &SoftKey) -> Value {
        let (size, head) = (self.size(), self.digest(self.size()));
        let signed = message(&[
            "timber-key/1",
            kind,
            &self.owner(),
            &line(key),
            &self.last,
            &size.to_string(),
            &head,
        ]);
        json!({
            "key": line(key),
            "previous": self.last,
            "size": size,
            "head": head,
            "signature": signer.sign(NAMESPACE, &signed),
            "at": at("10:00"),
        })
    }

    /// The arguments of the registration of the owner's further key `key`,
    /// signed by `signer` and held by `holder`.
    pub(super) fn further(&self, key: &SoftKey, signer: &SoftKey, holder: &SoftKey) -> Value {
        let holds = message(&["timber-key/1", "holds", &self.owner(), &line(key)]);
        let mut args = self.change("owner-registered", key, signer);
        args["possession"] = json!(holder.sign(NAMESPACE, &holds));
        args
    }

    /// Registers the owner's further key `key`, signed by `signer`.
    pub(super) async fn register(&mut self, key: &SoftKey, signer: &SoftKey) -> u64 {
        let args = self.further(key, signer, key);
        self.add_owners("v1.LocalOwnerKeyRegistered", args).await
    }

    /// Revokes the owner's key `key`, signed by `signer`.
    pub(super) async fn revoke(&mut self, key: &SoftKey, signer: &SoftKey) -> u64 {
        let args = self.change("owner-revoked", key, signer);
        self.add_owners("v1.LocalOwnerKeyRevoked", args).await
    }

    /// The arguments of the first registration of [`MACHINE`]'s key `key`,
    /// signed as `by` with `signer`.
    pub(super) fn machine(&self, key: &SoftKey, by: &str, signer: &SoftKey) -> Value {
        self.machine_named(MACHINE, key, by, signer)
    }

    /// The arguments of the first registration of the key `key` of the machine
    /// `machine`, signed as `by` with `signer`.
    pub(super) fn machine_named(
        &self,
        machine: &str,
        key: &SoftKey,
        by: &str,
        signer: &SoftKey,
    ) -> Value {
        let (size, head) = (self.size(), self.digest(self.size()));
        let signed = message(&[
            "timber-key/1",
            "machine-registered",
            &self.owner(),
            machine,
            &line(key),
            "",
            "",
            &size.to_string(),
            &head,
            by,
        ]);
        json!({
            "machine": machine,
            "key": line(key),
            "size": size,
            "head": head,
            "by": by,
            "signature": signer.sign(NAMESPACE, &signed),
            "at": at("12:00"),
        })
    }

    /// The copy's entries as another tool takes them, through JSON.
    pub(super) fn entries(&self) -> Vec<LogEntry> {
        let given = serde_json::to_string(&self.copy.history().unwrap()).unwrap();
        serde_json::from_str(&given).expect("the entries read")
    }

    /// The read of the copy.
    pub(super) fn read(&self) -> Result<Ledger, Unread> {
        self.read_with(&words())
    }

    /// The read of the copy with `words` and nothing known, once the read of
    /// its entries gave the same judgment, whole.
    pub(super) fn read_with(&self, words: &Words) -> Result<Ledger, Unread> {
        let read = Ledger::read_local(&self.copy, &Known::Nothing, words);
        let given = Ledger::read_entries(self.entries(), &Known::Nothing, words);
        assert_eq!(format!("{given:?}"), format!("{read:?}"));
        read
    }

    /// Asserts that the read is refused at the entry `entry`, and gives why.
    pub(super) fn refused_at(&self, entry: i64) -> Fault {
        let unread = self.read().expect_err("the ledger is refused");
        let said = unread.to_string();
        assert!(said.contains(&format!("entry `{entry}`")), "{said}");
        match unread {
            Unread::Entry { number, why, .. } if number == entry => why,
            other => panic!("it is not refused at entry {entry}: {other:?}"),
        }
    }

    /// Asserts that the read of an account's copy answers that this one has
    /// no backend.
    pub(super) fn has_no_backend(&self) {
        assert_eq!(
            Ledger::read(&self.copy, &words()).expect_err("the ledger is refused"),
            Unread::NoBackend {
                store: self.copy.id().to_string()
            }
        );
    }

    pub(super) async fn end(self) {
        self.copy.shut().await.unwrap();
    }
}

/// The arguments of a first entry of the owner's key `key`, signed by
/// `signer`.
pub(super) fn first(key: &SoftKey, signer: &SoftKey) -> Value {
    let at = at("09:00");
    let signed = message(&["timber-key/1", "domain-made", &line(key), &at]);
    json!({"key": line(key), "signature": signer.sign(NAMESPACE, &signed), "at": at})
}

/// The arguments of an account's first key, for which a sign-in alone stands.
fn accounts_first_key() -> Value {
    let vouched_by = json!({"is": "sign_in", "signedIn": at("08:55")});
    Log::first_key_args(&member(1), &person(9), vouched_by)
}

/// Whether `why` is of the signature `part`.
fn of_part(why: &Fault, part: Part) -> bool {
    matches!(why, Fault::Signature { part: of, .. } if *of == part)
}

#[test]
fn a_computers_own_ledger() {
    runtime().block_on(async {
        let (a, b, d) = (plain(1), plain(2), plain(3));
        let mut own = Own::made(&a).await;
        assert_eq!(own.register(&b, &a).await, 2);
        let args = own.machine(&d, &own.owner(), &b);
        assert_eq!(own.add("v1.MachineKeyRegistered", args).await, 3);
        assert_eq!(own.revoke(&a, &b).await, 4);
        let ledger = own.read().expect("the ledger reads");
        let owner = own.principal();
        assert_eq!(ledger.trust(), TrustDomain::Local);
        assert_eq!(ledger.owner(), Some(owner.clone()));
        assert_eq!(ledger.domain(), Some(own.owner().as_str()));
        assert_eq!(ledger.id(&owner), Some(own.owner()));
        assert_eq!(ledger.stop(), None);
        assert_eq!(ledger.head(), own.copy.head().unwrap());
        assert_eq!(ledger.head().size, 4);

        let (a, b, d) = (a.public_key(), b.public_key(), d.public_key());
        let before = ledger.keys(&owner, At::Entry(4)).unwrap();
        assert_eq!(before.trust, TrustDomain::Local);
        assert_eq!(standing(&before.value), [(data(&a), 1), (data(&b), 2)]);
        assert!(before.value.iter().all(|key| !key.forbidden));
        let head = ledger.keys(&owner, At::Head).unwrap().value;
        assert_eq!(standing(&head), [(data(&b), 2)]);
        let held = |revoked| {
            Some(Held {
                principal: owner.clone(),
                registered: 1,
                revoked,
                forbidden: false,
            })
        };
        assert_eq!(ledger.holder(&a, At::Entry(4)).unwrap().value, held(None));
        assert_eq!(ledger.holder(&a, At::Head).unwrap().value, held(Some(4)));

        let machine = Principal::Machine(MACHINE.to_string());
        let keys = ledger.keys(&machine, At::Head).unwrap().value;
        assert_eq!(standing(&keys), [(data(&d), 3)]);
        assert_eq!(ledger.id(&machine), Some(own.digest(3)));
        assert_eq!(
            ledger.plain_keys(At::Head).unwrap().value,
            PlainKeys::Allowed { entry: 1 }
        );
        let act = crate::Act {
            store: "notes".to_string(),
            drive: "local".to_string(),
            host: host(1),
            number: 1,
        };
        assert_eq!(stood(&ledger, &b, &owner, &act).value, Counted::HostOnly);
        assert_eq!(
            stood(&ledger, &a, &owner, &act).value,
            Counted::Revoked { entry: 4 }
        );
        own.end().await;
    });
}

#[test]
fn an_accounts_copy_with_no_cloud() {
    runtime().block_on(async {
        let a = plain(1);
        let accounts = ("v1.FirstKeyRegistered", accounts_first_key());
        let local = ("v1.LocalDomainMade", first(&a, &a));
        for entries in [
            vec![accounts.clone()],
            vec![local.clone(), accounts.clone()],
            vec![accounts.clone(), local.clone()],
            vec![local.clone()],
        ] {
            let own = Own::empty(ACCOUNT).await;
            for (name, args) in entries {
                own.add(name, args).await;
            }
            own.has_no_backend();
            let unread = Ledger::read_local(&own.copy, &Known::Nothing, &words())
                .expect_err("an account's copy is refused");
            let store = own.copy.id().to_string();
            assert!(unread.to_string().contains(&store), "{unread}");
            assert_eq!(unread, Unread::NotLocal { store });
            own.end().await;
        }
        // A computer's own store that an account's entry opens, and one that
        // holds none.
        let own = Own::empty(crate::LOCAL).await;
        let first = |own: &Own| match own.read().expect_err("the ledger is refused") {
            Unread::NoDomain { first } => first,
            other => panic!("it is not refused for its first entry: {other:?}"),
        };
        assert_eq!(first(&own), None);
        own.add(accounts.0, accounts.1).await;
        own.add(local.0, local.1).await;
        assert_eq!(first(&own).as_deref(), Some("v1.FirstKeyRegistered"));
        own.end().await;
    });
}

#[test]
fn an_opened_store_whose_last_entries_are_gone() {
    runtime().block_on(async {
        let (a, b) = (plain(1), plain(2));
        let mut own = Own::made(&a).await;
        own.register(&b, &a).await;
        // The ledger that the caller took goes on with the revocation of A,
        // which the store does not hold.
        let mut entries = own.entries();
        entries.push(LogEntry {
            number: 3,
            parent: 2,
            name: "v1.LocalOwnerKeyRevoked".to_string(),
            args: own.change("owner-revoked", &a, &b),
            ..entries[1].clone()
        });
        let whole =
            Ledger::read_entries(entries, &Known::Nothing, &words()).expect("the ledger reads");
        let held = |ledger: &Ledger| ledger.holder(&a.public_key(), At::Head).unwrap().value;
        assert_eq!(held(&whole).expect("A was held").revoked, Some(3));
        let last = |ledger: &Ledger| Known::Last {
            domain: own.owner(),
            head: ledger.head(),
        };

        // Nothing in the store shows the cut, so A stands to a caller that
        // knows no more than the first entry.
        for known in [Known::Nothing, Known::Domain(own.owner())] {
            let cut = Ledger::read_local(&own.copy, &known, &words()).expect("the store reads");
            assert_eq!(held(&cut).expect("A is held").revoked, None);
            Ledger::read_local(&own.copy, &last(&cut), &words()).expect("the ledger goes on");
        }
        let known = last(&whole);
        assert_eq!(
            Ledger::read_local(&own.copy, &known, &words()).expect_err("the cut is refused"),
            Unread::NotFromLast {
                last: whole.head(),
                size: 2,
                root: None
            }
        );
        // The read that asks its caller nothing gives nothing of the store.
        own.has_no_backend();

        // A store with no entry left is no ledger that was never made.
        let empty = Own::empty(crate::LOCAL).await;
        assert_eq!(
            Ledger::read_local(&empty.copy, &known, &words()).expect_err("the loss is refused"),
            Unread::AnotherDomain {
                pinned: own.owner(),
                found: None
            }
        );
        empty.end().await;
        own.end().await;
    });
}

#[test]
fn a_local_domains_first_entry_in_front_of_an_accounts_entries() {
    runtime().block_on(async {
        let a = plain(1);
        for (name, args) in [
            ("v1.FirstKeyRegistered", accounts_first_key()),
            ("v1.TeamMade", made(&team(1), "release", &at("09:00"))),
            (
                "v1.DriveStarted",
                json!({
                    "drive": "0bc8f58a-dcdf-80a9-974d-71196d4a35ed",
                    "member": member(1),
                    "signature": SIGNATURE,
                    "at": at("09:00"),
                }),
            ),
            (
                "v1.HostKeyRegistered",
                host_key_args(&host(1), &host_seed(4), &host_seed(4)),
            ),
            (
                "v1.RoleGranted",
                json!({
                    "member": member(1),
                    "role": "owner",
                    "givenBy": {"is": "membership", "signedIn": at("08:55")},
                    "at": at("09:10"),
                }),
            ),
        ] {
            let own = Own::made(&a).await;
            assert_eq!(own.add(name, args).await, 2);
            assert_eq!(own.refused_at(2), Fault::Unproved, "{name}");
            own.end().await;
        }
    });
}

#[test]
fn an_entry_signed_by_a_key_revoked_before_it() {
    runtime().block_on(async {
        let (a, b) = (plain(1), plain(2));
        let mut own = Own::made(&a).await;
        own.register(&b, &a).await;
        assert_eq!(own.revoke(&a, &b).await, 3);
        own.read().expect("the ledger reads up to the revocation");
        let args = own.machine(&plain(3), &own.owner(), &a);
        assert_eq!(own.add("v1.MachineKeyRegistered", args).await, 4);
        let why = own.refused_at(4);
        assert!(of_part(&why, Part::Signature), "{why:?}");
        own.end().await;
    });
}

#[test]
fn an_owner_who_revokes_their_last_key() {
    runtime().block_on(async {
        let a = plain(1);
        let mut own = Own::made(&a).await;
        assert_eq!(own.revoke(&a, &a).await, 2);
        let ledger = own.read().expect("the ledger reads");
        assert_eq!(ledger.keys(&own.principal(), At::Head).unwrap().value, []);
        own.register(&plain(2), &a).await;
        let why = own.refused_at(3);
        assert!(of_part(&why, Part::Signature), "{why:?}");
        own.end().await;
    });
}

#[test]
fn a_first_entry_that_another_key_signed() {
    runtime().block_on(async {
        let own = Own::empty(crate::LOCAL).await;
        own.add("v1.LocalDomainMade", first(&plain(1), &plain(2)))
            .await;
        let why = own.refused_at(1);
        assert!(of_part(&why, Part::Signature), "{why:?}");
        own.end().await;
    });
}

#[test]
fn a_second_first_entry() {
    runtime().block_on(async {
        let own = Own::made(&plain(1)).await;
        let other = plain(2);
        own.add("v1.LocalDomainMade", first(&other, &other)).await;
        assert!(matches!(own.refused_at(2), Fault::Chain { .. }));
        own.end().await;
    });
}

/// The refusal of an owner's further key at entry 2, whose arguments `args`
/// gives for the owner's key A, the new key B and another key.
async fn further_key_refused(
    args: impl FnOnce(&Own, &SoftKey, &SoftKey, &SoftKey) -> Value,
) -> Fault {
    let (a, b, other) = (plain(1), plain(2), plain(3));
    let own = Own::made(&a).await;
    let args = args(&own, &a, &b, &other);
    assert_eq!(own.add("v1.LocalOwnerKeyRegistered", args).await, 2);
    let why = own.refused_at(2);
    own.end().await;
    why
}

#[test]
fn an_owners_further_key_that_fails_a_check() {
    runtime().block_on(async {
        let why = further_key_refused(|own, a, b, _| {
            let mut args = own.further(b, a, b);
            args["head"] = json!(PREVIOUS);
            args
        })
        .await;
        assert!(matches!(why, Fault::MachineHead { .. }), "{why:?}");
        let why = further_key_refused(|own, a, b, _| {
            let mut args = own.further(b, a, b);
            args["previous"] = json!(PREVIOUS);
            args
        })
        .await;
        assert!(matches!(why, Fault::Chain { .. }), "{why:?}");
        let why = further_key_refused(|own, _, b, other| own.further(b, other, b)).await;
        assert!(of_part(&why, Part::Signature), "{why:?}");
        let why = further_key_refused(|own, a, b, other| own.further(b, a, other)).await;
        assert!(of_part(&why, Part::Possession), "{why:?}");
    });
}

#[test]
fn a_machines_key_that_a_member_signs_for() {
    runtime().block_on(async {
        let a = plain(1);
        let own = Own::made(&a).await;
        let args = own.machine(&plain(3), &member(1), &a);
        own.add("v1.MachineKeyRegistered", args).await;
        let why = own.refused_at(2);
        assert!(of_part(&why, Part::Signature), "{why:?}");
        own.end().await;
    });
}

#[test]
fn a_local_domains_entry_in_an_accounts_ledger() {
    runtime().block_on(async {
        let a = plain(1);
        let mut log = Log::new();
        log.first_key(&member(1), &person(9));
        log.push("v1.LocalDomainMade", first(&a, &a));
        let scene = log.taken().await;
        let ledger = scene.ledger();
        assert_eq!(ledger.trust(), TrustDomain::Account);
        assert_eq!(ledger.owner(), None);
        let holder = ledger.holder(&a.public_key(), At::Head).unwrap();
        assert_eq!((holder.value, holder.trust), (None, TrustDomain::Account));
        scene.end().await;
    });
}
