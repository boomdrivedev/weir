//! A computer's own ledger read from the entries that the holder of its store
//! hands over (ledger-local). Every test of `local` and `local_heads` holds
//! its ledger to the same judgment by both ways in, as `Own::read_with` does;
//! here are the cases that only a list of entries, or what its caller knew,
//! can give. Every key is a plain key that the test makes, so no signature
//! marks a touch (no-gate-task-signs-with-a-persons-key).

use serde_json::{json, Value};

use super::local::{first, Own};
use super::log::plain;
use super::{at, made, runtime, team, words, PREVIOUS};
use crate::{At, Fault, HeadAt, Known, Ledger, LogEntry, Stop, TreeHash, TrustDomain, Unread};

/// The entries of a ledger that the owner's key makes at entry 1, with a
/// further key at entry 2 and a machine's at entry 3.
async fn three() -> Vec<LogEntry> {
    let (a, b) = (plain(1), plain(2));
    let mut own = Own::made(&a).await;
    own.register(&b, &a).await;
    let args = own.machine(&plain(3), &own.owner(), &b);
    assert_eq!(own.add("v2.MachineKeyRegistered", args).await, 3);
    let entries = own.entries();
    own.end().await;
    entries
}

/// The read of `entries` with nothing known.
fn read(entries: Vec<LogEntry>) -> Result<Ledger, Unread> {
    Ledger::read_entries(entries, &Known::Nothing, &words())
}

/// What a caller that took `ledger` knows at its next read.
fn last(ledger: &Ledger) -> Known {
    Known::Last {
        domain: ledger.domain().expect("a first entry").to_string(),
        head: ledger.head(),
    }
}

/// The refusal of `entries`: the entry that it names and why, once its words
/// name the entry too.
fn refused(entries: Vec<LogEntry>) -> (i64, Fault) {
    let unread = read(entries).expect_err("the entries are refused");
    let said = unread.to_string();
    match unread {
        Unread::Entry { number, why, .. } => {
            assert!(said.contains(&format!("entry `{number}`")), "{said}");
            (number, why)
        }
        other => panic!("no entry is named: {other:?}"),
    }
}

#[test]
fn the_entries_of_the_holders_answer() {
    runtime().block_on(async {
        let entries: Vec<Value> = three()
            .await
            .iter()
            .map(|entry| {
                json!({
                    "number": entry.number,
                    "parent": entry.parent,
                    "name": entry.name,
                    "args": entry.args,
                    "client": entry.client,
                    "session": entry.session,
                })
            })
            .collect();
        let answer = json!({
            "version": 1,
            "answer": "ok",
            "value": {"store": "ledger_local", "entries": entries},
        });
        let entries: Vec<LogEntry> =
            serde_json::from_value(answer["value"]["entries"].clone()).unwrap();
        let ledger = read(entries).expect("the entries read");
        assert_eq!(ledger.trust(), TrustDomain::Local);
        assert_eq!(ledger.head().size, 3);
        let owner = ledger.owner().expect("an owner");
        assert_eq!(ledger.keys(&owner, At::Head).unwrap().value.len(), 2);
    });
}

#[test]
fn a_ledger_that_goes_on_from_the_last_read() {
    runtime().block_on(async {
        let entries = three().await;
        let early = read(entries[..2].to_vec()).expect("the first two read");
        let known = last(&early);
        // The same entries again, and one more.
        for size in [2, 3] {
            let ledger = Ledger::read_entries(entries[..size].to_vec(), &known, &words())
                .expect("the ledger goes on");
            assert_eq!(ledger.head().size, size as u64);
        }
    });
}

#[test]
fn a_root_kept_as_text() {
    runtime().block_on(async {
        let entries = three().await;
        let ledger = read(entries.clone()).unwrap();
        let head = ledger.head();
        let kept = Known::Last {
            domain: ledger.domain().unwrap().to_string(),
            head: HeadAt {
                size: head.size,
                root: TreeHash::parse(&head.root.to_string()).unwrap(),
            },
        };
        Ledger::read_entries(entries, &kept, &words()).expect("the ledger goes on");
    });
}

#[test]
fn a_cut_end() {
    runtime().block_on(async {
        let entries = three().await;
        let whole = read(entries.clone()).unwrap();
        let (known, last) = (last(&whole), whole.head());
        let cut = entries[..2].to_vec();
        // Nothing in the entries shows the cut, nor does their first alone.
        let pinned = Known::Domain(whole.domain().unwrap().to_string());
        for known in [Known::Nothing, pinned] {
            Ledger::read_entries(cut.clone(), &known, &words())
                .expect("the entries before the cut read");
        }
        let unread = Ledger::read_entries(cut, &known, &words()).expect_err("the cut is refused");
        assert_eq!(
            unread,
            Unread::NotFromLast {
                last,
                size: 2,
                root: None
            }
        );
        let said = unread.to_string();
        assert!(said.contains("cut") && said.contains("size 3"), "{said}");
        // A ledger with no entry left is no ledger that was never made.
        let domain = whole.domain().unwrap().to_string();
        assert_eq!(
            Ledger::read_entries(Vec::new(), &known, &words()).expect_err("the cut is refused"),
            Unread::AnotherDomain {
                pinned: domain,
                found: None
            }
        );
    });
}

#[test]
fn an_entry_changed_since_the_last_read() {
    runtime().block_on(async {
        let mut entries = three().await;
        entries.truncate(2);
        let before = read(entries.clone()).unwrap();
        let (known, last) = (last(&before), before.head());
        // No signature covers the time of a further key.
        entries[1].args["at"] = json!(at("11:11"));
        let root = read(entries.clone())
            .expect("the signatures hold")
            .head()
            .root;
        let unread =
            Ledger::read_entries(entries, &known, &words()).expect_err("the change is refused");
        assert_eq!(
            unread,
            Unread::NotFromLast {
                last,
                size: 2,
                root: Some(root)
            }
        );
        assert!(unread.to_string().contains("changed"), "{unread}");
    });
}

#[test]
fn an_entry_whose_signed_words_changed() {
    runtime().block_on(async {
        let mut entries = three().await;
        entries[2].args["machine"] = json!("build");
        let (number, why) = refused(entries);
        assert_eq!(number, 3);
        assert!(matches!(why, Fault::Signature { .. }), "{why:?}");
    });
}

#[test]
fn another_first_entry_than_the_pinned() {
    runtime().block_on(async {
        let entries = three().await;
        let found = read(entries.clone()).unwrap().domain().map(str::to_string);
        let pinned = Known::Domain(PREVIOUS.to_string());
        for (entries, found) in [(entries, found), (Vec::new(), None)] {
            assert_eq!(
                Ledger::read_entries(entries, &pinned, &words())
                    .expect_err("another ledger is refused"),
                Unread::AnotherDomain {
                    pinned: PREVIOUS.to_string(),
                    found,
                }
            );
        }
    });
}

#[test]
fn entries_out_of_their_places() {
    runtime().block_on(async {
        let entries = three().await;
        let of = |places: &[usize]| -> Vec<LogEntry> {
            places.iter().map(|at| entries[at - 1].clone()).collect()
        };
        let mut parent = of(&[1, 2, 3]);
        parent[2].parent = 1;
        let mut zero = of(&[1, 2]);
        zero[0].number = 0;
        let cases = [
            (of(&[1, 3]), 3, Fault::Gap { next: 2 }, "entry 2 is missing"),
            (of(&[2, 3]), 2, Fault::Gap { next: 1 }, "entry 1 is missing"),
            (of(&[1, 2, 2, 3]), 2, Fault::Twice, "the same number"),
            (
                of(&[1, 3, 2]),
                3,
                Fault::Order { next: 2 },
                "entry 2 belongs in its place",
            ),
            (
                of(&[2, 1, 3]),
                2,
                Fault::Order { next: 1 },
                "entry 1 belongs in its place",
            ),
            (
                zero,
                0,
                Fault::Order { next: 1 },
                "entry 1 belongs in its place",
            ),
            (
                parent,
                3,
                Fault::Parent { parent: 1, last: 2 },
                "names the parent 1",
            ),
        ];
        for (entries, number, why, words) in cases {
            assert!(why.to_string().contains(words), "{why}");
            assert_eq!(refused(entries), (number, why));
        }
    });
}

#[test]
fn an_entry_of_an_unknown_name() {
    runtime().block_on(async {
        let mut entries = three().await;
        entries[2].name = "v9.NoteWritten".to_string();
        let ledger = read(entries.clone()).expect("the entries before it read");
        let stop = Stop {
            number: 3,
            event: "v9.NoteWritten".to_string(),
        };
        assert_eq!(ledger.stop(), Some(&stop));
        assert!(stop.to_string().contains("entry 3, `v9.NoteWritten`"));
        let owner = ledger.owner().expect("an owner");
        let keys = ledger.keys(&owner, At::Head).unwrap();
        assert_eq!((keys.value.len(), keys.stale), (2, Some(stop)));
        // An entry past it is held to its place all the same.
        let mut later = entries[2].clone();
        later.number = 5;
        entries.push(later);
        assert_eq!(refused(entries), (5, Fault::Gap { next: 4 }));
    });
}

#[test]
fn entries_that_are_no_computers_own_ledger() {
    let unread = read(Vec::new()).expect_err("no entry is no ledger");
    assert_eq!(unread, Unread::NoDomain { first: None });
    let entry = |number: u64, name: &str, args| LogEntry {
        number,
        parent: number - 1,
        name: name.to_string(),
        args,
        client: "c".to_string(),
        session: "s".to_string(),
    };
    let a = plain(1);
    let entries = vec![
        entry(1, "v3.TeamMade", made(&team(1), "release", &at("09:00"))),
        entry(2, "v4.LocalDomainMade", first(&a, &a)),
    ];
    let unread = read(entries).expect_err("an account's ledger is refused");
    assert_eq!(
        unread,
        Unread::NoDomain {
            first: Some("v3.TeamMade".to_string())
        }
    );
    assert!(unread.to_string().contains("v3.TeamMade"), "{unread}");
}
