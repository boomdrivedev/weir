//! Each store's heads in a computer's own ledger, which count only by the
//! key of a machine that the ledger held for the head's host at the head's
//! entry, and the acts that they hold (ledger-local,
//! an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation).
//! Every key is a plain key that the test makes, so no signature marks a
//! touch (no-gate-task-signs-with-a-persons-key).

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde_json::{json, Value};
use weir_attach::{host_id_of, CallLabels, HeadWords};
use weir_resident::check::Unfit;
use weir_resident::kit::cloud::{head_note, DOMAIN};
use weir_resident::store::CommitError;
use weir_sign::soft::SoftKey;
use weir_tree::TreeHash;

use super::local::{Own, MACHINE};
use super::log::{line, message, plain, NAMESPACE};
use super::{at, examples_of, held_by, runtime, stood, words};
use crate::events::Event;
use crate::{Act, Counted, HeadFault, Known, Ledger, Words};

/// The store of the tests' heads.
const STORE: &str = "notes";

/// The seed of the machine's key, the host's.
const HOST: u8 = 5;

/// The id of the host whose key is the plain key of `seed`.
fn host_of(seed: u8) -> String {
    let key = plain(seed).public_key();
    host_id_of(&key.key_data().ed25519().expect("an Ed25519 key").0)
}

/// The origin of the head of `notes` in the drive `local` of `host`.
fn origin(host: &str) -> String {
    format!("{DOMAIN}/{STORE}/local/{host}")
}

/// A `v1.HeadWritten` of `store` in `drive` by `host` at `size`, whose root
/// is 32 bytes all `root`, with `checkpoint`.
fn head(store: &str, drive: &str, host: &str, size: u64, root: u8, checkpoint: &str) -> Value {
    json!({
        "store": store,
        "drive": drive,
        "writtenBy": {"is": "host", "host": host},
        "size": size,
        "root": STANDARD.encode([root; 32]),
        "checkpoint": checkpoint,
        "at": at("12:00"),
    })
}

/// The head of `notes` in `local` by `host` at `size`, signed by the plain
/// key of `seed`.
fn written(host: &str, size: u64, seed: u8) -> Value {
    let note = head_note(&origin(host), size, TreeHash([3; 32]), [seed; 32]);
    head(STORE, "local", host, size, 3, &note)
}

/// The act numbered `number` of `notes` in `local` of the machine's host.
fn act(number: u64) -> Act {
    Act {
        store: STORE.to_string(),
        drive: "local".to_string(),
        host: host_of(HOST),
        number,
    }
}

impl Own {
    /// Registers the machine's key, signed by the owner's key `signer`.
    async fn host_key(&self, signer: &SoftKey) -> u64 {
        let args = self.machine(&plain(HOST), &self.owner(), signer);
        self.add("v1.MachineKeyRegistered", args).await
    }

    /// Revokes the machine's key, registered at the entry `registered`, signed
    /// by the owner's key `signer`.
    async fn revoke_host_key(&self, registered: u64, signer: &SoftKey) -> u64 {
        let (owner, key) = (self.owner(), line(&plain(HOST)));
        let previous = self.digest(registered);
        let (size, last) = (self.size(), self.digest(self.size()));
        let signed = message(&[
            "timber-key/1",
            "machine-revoked",
            &owner,
            MACHINE,
            &key,
            &previous,
            &size.to_string(),
            &last,
            &owner,
        ]);
        let args = json!({
            "machine": MACHINE,
            "key": key,
            "previous": previous,
            "size": size,
            "head": last,
            "by": owner,
            "signature": signer.sign(NAMESPACE, &signed),
            "at": at("13:00"),
        });
        self.add("v1.MachineKeyRevoked", args).await
    }

    /// Adds the head `args`, and gives its entry.
    async fn head(&self, args: Value) -> u64 {
        self.add("v1.HeadWritten", args).await
    }
}

/// The entry of each head that counts.
fn counted(ledger: &Ledger) -> Vec<u64> {
    ledger.heads().iter().map(|head| head.entry).collect()
}

/// The entry of each head that counts for nothing, with why.
fn uncounted(ledger: &Ledger) -> Vec<(u64, HeadFault)> {
    ledger
        .uncounted()
        .iter()
        .map(|uncounted| (uncounted.head.entry, uncounted.why.clone()))
        .collect()
}

/// The domain of the origins in the published schema's example of a
/// `v1.HeadWritten`.
fn published_domain() -> String {
    let examples = examples_of("v1.HeadWritten");
    let checkpoint = examples[0]["checkpoint"]
        .as_str()
        .expect("an example's checkpoint");
    let (domain, _) = checkpoint.split_once('/').expect("an origin");
    domain.to_string()
}

/// Three heads that the tests of `timber`, which writes them, make of its
/// store: two of the drive `local` and one of the drive `d1`, each signed by
/// the machine's key of the seed 5. The host's id and the signatures are the
/// bytes that those tests' keys and roots give, worked out apart from weir's
/// code.
#[test]
fn a_ledger_after_three_writes_of_the_tool_that_writes_heads() {
    const WRITER: &str = "hst-7599776c3085e3f9da0d13071eb0b4ab";
    const NOTES: [(&str, u64, u8, &str); 3] = [
        ("local", 3, 3, "2oxi7kxq2MtEpoOfp60g7djbDkYM1+D4t2BdS4SLm+FuQ/TPEtLZ4+m977ke2C5kXr9/7+Lt2+O3mPSx00BM5fBIGQY="),
        ("local", 4, 4, "2oxi7pHImQQsDPzyhWegvYd3M3Vo0UlInFAOt0hJ6KQuvvTjHIpU4WRBum8TmMdUOK42guPQra/4qWj7XT9I8JGUGQo="),
        ("d1", 2, 3, "wQoVn9BpNgsRcMf1wv0/2rw/l35UlG2DYrfX3hCh7McnDHj4JqmO1lbE5HqddeIa43CiqMibseWxVUDVtOjw4fJJNwM="),
    ];
    runtime().block_on(async {
        let a = plain(1);
        let own = Own::made(&a).await;
        assert_eq!(own.host_key(&a).await, 2);
        let domain = published_domain();
        for (drive, size, root, signature) in NOTES {
            let origin = match drive {
                "local" => format!("{domain}/timber/local/{WRITER}"),
                drive => format!("{domain}/timber/{drive}"),
            };
            let root_line = STANDARD.encode([root; 32]);
            let note = format!("{origin}\n{size}\n{root_line}\n\n\u{2014} {origin} {signature}\n");
            own.head(head("timber", drive, WRITER, size, root, &note))
                .await;
        }
        let words = Words::new(
            HeadWords::new(&domain, "example").unwrap(),
            CallLabels::new("example", "ExampleHost").unwrap(),
        );
        let ledger = own.read_with(&words).expect("the ledger reads");
        assert_eq!(uncounted(&ledger), []);
        assert_eq!(counted(&ledger), [3, 4, 5]);
        let of = |drive: &str, number| Act {
            store: "timber".to_string(),
            drive: drive.to_string(),
            host: WRITER.to_string(),
            number,
        };
        let holding = |act: &Act| held_by(&ledger, act).value.map(|head| head.entry);
        assert_eq!(holding(&of("local", 3)), Some(3));
        assert_eq!(holding(&of("local", 4)), Some(4));
        assert_eq!(holding(&of("d1", 2)), Some(5));
        assert_eq!(holding(&of("d1", 3)), None);
        own.end().await;
    });
}

#[test]
fn an_act_before_and_an_act_after_the_revocation_of_its_key() {
    runtime().block_on(async {
        let (a, b) = (plain(1), plain(2));
        let mut own = Own::made(&a).await;
        own.register(&b, &a).await;
        assert_eq!(own.host_key(&b).await, 3);
        let host = host_of(HOST);
        assert_eq!(own.head(written(&host, 3, HOST)).await, 4);
        assert_eq!(own.revoke(&a, &b).await, 5);
        assert_eq!(own.head(written(&host, 5, HOST)).await, 6);
        let ledger = own.read().expect("the ledger reads");
        assert_eq!(counted(&ledger), [4, 6]);
        let owner = own.principal();
        let counts =
            |key: &SoftKey, number| stood(&ledger, &key.public_key(), &owner, &act(number)).value;
        assert_eq!(counts(&a, 3), Counted::ForGood { entry: 4 });
        assert_eq!(counts(&a, 5), Counted::Revoked { entry: 5 });
        // An act that no head holds yet.
        assert_eq!(counts(&a, 6), Counted::Revoked { entry: 5 });
        assert_eq!(counts(&b, 5), Counted::ForGood { entry: 6 });
        assert_eq!(counts(&b, 6), Counted::HostOnly);
        own.end().await;
    });
}

#[test]
fn a_head_by_a_key_registered_after_it() {
    runtime().block_on(async {
        let (a, b) = (plain(1), plain(2));
        let mut own = Own::made(&a).await;
        own.register(&b, &a).await;
        let host = host_of(HOST);
        assert_eq!(own.head(written(&host, 3, HOST)).await, 3);
        assert_eq!(own.host_key(&b).await, 4);
        assert_eq!(own.revoke(&a, &b).await, 5);
        assert_eq!(own.head(written(&host, 4, HOST)).await, 6);
        let ledger = own.read().expect("the ledger reads");
        assert_eq!(uncounted(&ledger), [(3, HeadFault::NoKey)]);
        assert!(ledger.uncounted()[0].to_string().starts_with("entry 3, "));
        assert_eq!(counted(&ledger), [6]);
        assert_eq!(
            held_by(&ledger, &act(3)).value.map(|head| head.entry),
            Some(6)
        );
        let counts = stood(&ledger, &a.public_key(), &own.principal(), &act(3));
        assert_eq!(counts.value, Counted::Revoked { entry: 5 });
        own.end().await;
    });
}

#[test]
fn a_head_by_a_key_revoked_before_it() {
    runtime().block_on(async {
        let a = plain(1);
        let own = Own::made(&a).await;
        assert_eq!(own.host_key(&a).await, 2);
        let host = host_of(HOST);
        assert_eq!(own.head(written(&host, 1, HOST)).await, 3);
        assert_eq!(own.revoke_host_key(2, &a).await, 4);
        assert_eq!(own.head(written(&host, 2, HOST)).await, 5);
        let ledger = own.read().expect("the ledger reads");
        assert_eq!(counted(&ledger), [3]);
        let revoked = HeadFault::Revoked {
            machine: MACHINE.to_string(),
            entry: 4,
        };
        assert_eq!(uncounted(&ledger), [(5, revoked)]);
        let counts = |number| stood(&ledger, &a.public_key(), &own.principal(), &act(number)).value;
        assert_eq!(counts(1), Counted::ForGood { entry: 3 });
        assert_eq!(counts(2), Counted::HostOnly);
        own.end().await;
    });
}

#[test]
fn a_head_by_another_hosts_key() {
    runtime().block_on(async {
        let a = plain(1);
        let own = Own::made(&a).await;
        assert_eq!(own.host_key(&a).await, 2);
        let args = own.machine_named("build", &plain(6), &own.owner(), &a);
        assert_eq!(own.add("v1.MachineKeyRegistered", args).await, 3);
        assert_eq!(own.head(written(&host_of(HOST), 2, 6)).await, 4);
        let ledger = own.read().expect("the ledger reads");
        let another = HeadFault::AnotherHost {
            machine: "build".to_string(),
            host: host_of(6),
        };
        assert_eq!(uncounted(&ledger), [(4, another)]);
        assert_eq!(ledger.heads(), []);
        assert_eq!(held_by(&ledger, &act(1)).value, None);
        own.end().await;
    });
}

#[test]
fn a_head_whose_checkpoint_does_not_prove_it() {
    runtime().block_on(async {
        let a = plain(1);
        let own = Own::made(&a).await;
        own.host_key(&a).await;
        let host = host_of(HOST);
        let note =
            |origin: &str, size, root| head_note(origin, size, TreeHash([root; 32]), [HOST; 32]);
        let of = |checkpoint: &str| head(STORE, "local", &host, 4, 3, checkpoint);
        let own_origin = origin(&host);
        let in_drive = format!("{DOMAIN}/{STORE}/d1");
        own.head(of("no note")).await;
        own.head(of(&note(&in_drive, 4, 3))).await;
        own.head(of(&note(&own_origin, 5, 3))).await;
        own.head(of(&note(&own_origin, 4, 9))).await;
        own.head(of(&head_note(&own_origin, 4, TreeHash([3; 32]), [8; 32])))
            .await;
        assert_eq!(own.head(of(&note(&own_origin, 4, 3))).await, 8);

        let ledger = own.read().expect("the ledger reads");
        let found = uncounted(&ledger);
        assert!(
            matches!(found[0], (3, HeadFault::Checkpoint { .. })),
            "{found:?}"
        );
        assert_eq!(
            found[1..],
            [
                (
                    4,
                    HeadFault::Origin {
                        named: in_drive,
                        origin: own_origin,
                    }
                ),
                (5, HeadFault::Size { named: 5 }),
                (
                    6,
                    HeadFault::Root {
                        named: STANDARD.encode([9; 32]),
                    }
                ),
                (7, HeadFault::NoKey),
            ]
        );
        assert_eq!(counted(&ledger), [8]);
        own.end().await;
    });
}

/// A head that names the cloud as its writer: no copy of a computer's own
/// ledger takes it, and one that such a ledger holds all the same holds no
/// act, though the machine's key signed it.
#[test]
fn a_head_by_the_cloud_in_a_computers_own_ledger() {
    runtime().block_on(async {
        let a = plain(1);
        let own = Own::made(&a).await;
        own.host_key(&a).await;
        let mut clouds = written(&host_of(HOST), 2, HOST);
        clouds["writtenBy"] = json!({"is": "cloud"});
        let input = Event::read("v1.HeadWritten", clouds.clone())
            .and_then(|event| event.input())
            .expect("the event passes its version's check");
        let refusal = own
            .copy
            .commit(vec![input])
            .await
            .expect_err("the commit is refused");
        assert!(
            matches!(
                &refusal,
                CommitError::Unfit {
                    why: Unfit::Own {
                        field: "/writtenBy/is",
                        ..
                    },
                    ..
                }
            ),
            "{refusal:?}"
        );
        assert_eq!(own.head(written(&host_of(HOST), 2, HOST)).await, 3);
        let mut entries = own.entries();
        entries[2].args = clouds;
        let ledger =
            Ledger::read_entries(entries, &Known::Nothing, &words()).expect("the ledger reads");
        assert_eq!(uncounted(&ledger), [(3, HeadFault::ByCloud)]);
        assert_eq!(counted(&ledger), Vec::<u64>::new());
        assert_eq!(held_by(&ledger, &act(1)).value, None);
        let said = ledger.uncounted()[0].to_string();
        assert!(said.contains("the cloud"), "{said}");
        own.end().await;
    });
}
