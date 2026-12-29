//! The field of an event that says who stands for it: `vouchedBy`,
//! `givenBy`, `writtenBy` and `removedBy` (ledger-read, "An event says who
//! stands for it in one field"). An event that lacks it, or whose kind is
//! none, is refused. An event is judged by its kind alone, without each
//! property that the kind lacks, one of another kind among them
//! (a-reader-ignores-properties-its-pinned-set-lacks), and the check that a
//! commit makes refuses such an event.

use serde_json::{json, Value};

use super::keys::{fault_at, refusal};
use super::log::{host, passkey, person, Log};
use super::{at, member, runtime, PREVIOUS, SIGNATURE};
use crate::{events, Fault, HeadWriter, Ledger};

/// `m1`'s first key at entry 1, their role at entry 2 and a host's key at
/// entry 3.
fn before() -> Log {
    let mut log = Log::new();
    log.first_key(&member(1), &person(1));
    let membership = json!({"is": "membership", "signedIn": at("08:55")});
    log.role(&member(1), "owner", membership);
    assert_eq!(log.host_key(&host(1), 7), 3);
    log
}

/// An event of the entry 4 that folds, its name and its arguments, for each
/// kind of each field, with the field.
fn of_each_kind(log: &Log) -> Vec<(&'static str, &'static str, Value)> {
    let (m1, m2, a, k) = (member(1), member(2), person(1), passkey(2));
    let first = |vouched_by| Log::first_key_args(&m2, &k, vouched_by);
    let role = |given_by: Value| json!({"member": m2, "role": "member", "givenBy": given_by, "at": at("09:10")});
    let head = |written_by: Value| {
        json!({
            "store": "notes",
            "drive": "7c9e6679-7425-40de-944b-e07fc1f90ae7",
            "writtenBy": written_by,
            "size": 1,
            "root": "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=",
            "checkpoint": "a checkpoint",
            "at": at("12:00"),
        })
    };
    vec![
        (
            "v1.FirstKeyRegistered",
            "vouchedBy",
            first(json!({"is": "sign_in", "signedIn": at("08:55")})),
        ),
        (
            "v1.FirstKeyRegistered",
            "vouchedBy",
            first(Log::passkey_vouches(&m2, &log.domain(), &k)),
        ),
        (
            "v1.RoleGranted",
            "givenBy",
            role(json!({"is": "membership", "signedIn": at("08:55")})),
        ),
        (
            "v1.RoleGranted",
            "givenBy",
            role(log.member_gives(&m2, "member", None, &m1, &a)),
        ),
        ("v1.HeadWritten", "writtenBy", head(json!({"is": "cloud"}))),
        (
            "v1.HeadWritten",
            "writtenBy",
            head(json!({"is": "host", "host": host(1)})),
        ),
        (
            "v1.HostKeyRevoked",
            "removedBy",
            log.revoke_host_key_args(&host(1), 7, &m1, &a),
        ),
    ]
}

/// [`before`] with the event `name` of `args` at entry 4.
fn with(name: &'static str, args: Value) -> Log {
    let mut log = before();
    assert_eq!(log.push(name, args), 4);
    log
}

/// The read of a copy of `log`, which reads.
async fn reads(log: &Log) -> Ledger {
    let scene = log.taken().await;
    let ledger = scene.ledger();
    scene.end().await;
    ledger
}

/// Asserts that the read of `log` refuses entry 4, `name`, as no event of its
/// version, and so does the check that a commit makes of `args`.
async fn assert_no_event(name: &'static str, args: Value) {
    assert!(events::check(name, &args).is_err(), "{name}: {args}");
    let (why, _) = fault_at(&refusal(&with(name, args.clone())).await, 4, name);
    assert!(matches!(why, Fault::Refused(_)), "{name}: {args}: {why:?}");
}

#[test]
fn each_kind_of_each_field() {
    runtime().block_on(async {
        for (name, _, args) in of_each_kind(&before()) {
            events::check(name, &args).unwrap_or_else(|why| panic!("{name}: {args}: {why}"));
            assert_eq!(reads(&with(name, args)).await.head().size, 4);
        }
    });
}

#[test]
fn an_event_that_does_not_say_who_stands_for_it() {
    runtime().block_on(async {
        for (name, field, args) in of_each_kind(&before()) {
            let mut lacks = args.clone();
            lacks.as_object_mut().unwrap().remove(field);
            assert_no_event(name, lacks).await;
            let mut no_kind = args.clone();
            no_kind[field].as_object_mut().unwrap().remove("is");
            assert_no_event(name, no_kind).await;
        }
    });
}

#[test]
fn an_event_whose_kind_is_none() {
    runtime().block_on(async {
        for (name, field, mut args) in of_each_kind(&before()) {
            args[field]["is"] = json!("script");
            assert_no_event(name, args).await;
        }
    });
}

/// A kind without a property of its own is refused, and is never read as the
/// kind that has none.
#[test]
fn an_event_that_lacks_a_property_of_its_kind() {
    runtime().block_on(async {
        for (name, field, args) in of_each_kind(&before()) {
            let own: Vec<String> = args[field].as_object().unwrap().keys().cloned().collect();
            for property in own.iter().filter(|property| *property != "is") {
                let mut lacks = args.clone();
                lacks[field].as_object_mut().unwrap().remove(property);
                assert_no_event(name, lacks).await;
            }
        }
    });
}

/// An event with a property beside those of its kind, one that no kind has or
/// one of another kind, is judged by its kind alone, and no commit takes it.
#[test]
fn an_event_with_a_property_that_its_kind_lacks() {
    runtime().block_on(async {
        for (name, field, args) in of_each_kind(&before()) {
            for (property, value) in [
                ("colour", json!("red")),
                ("signature", json!(SIGNATURE)),
                ("host", json!(host(2))),
                ("member", json!(member(3))),
                ("previous", json!(PREVIOUS)),
            ] {
                if args[field].get(property).is_some() {
                    continue;
                }
                let mut more = args.clone();
                more[field][property] = value;
                assert!(events::check(name, &more).is_err(), "{name}: {more}");
                let ledger = reads(&with(name, more.clone())).await;
                assert_eq!(ledger.head().size, 4, "{name}: {more}");
                if let [head] = ledger.heads() {
                    let writer = match more[field]["is"].as_str() {
                        Some("cloud") => HeadWriter::Cloud,
                        _ => HeadWriter::Host(host(1)),
                    };
                    assert_eq!(head.writer, writer, "{more}");
                }
            }
        }
    });
}

/// A property beside a signed kind takes nothing from its signature's check.
#[test]
fn a_wrong_signature_beside_a_property_that_its_kind_lacks() {
    runtime().block_on(async {
        for (name, field, mut args) in of_each_kind(&before()) {
            if args[field].get("signature").is_none() {
                continue;
            }
            args[field]["signature"] = json!(SIGNATURE);
            args[field]["colour"] = json!("red");
            let (why, _) = fault_at(&refusal(&with(name, args)).await, 4, name);
            assert!(matches!(why, Fault::Signature { .. }), "{name}: {why:?}");
        }
    });
}
