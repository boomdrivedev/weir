//! `upgrade`, held to delivery-calls' "upgrade gives an earlier log in the
//! current majors" (an-earlier-logs-positions-end-each-readers-unbroken-run,
//! every-record-names-its-format-and-major).

use crate::{json, pending, rec, upgrade, Record};

/// Three deliveries of the earlier major for `ops`, the first and the third
/// confirmed and the second dispatched by a notice.
const EARLIER: &str = "format: weir-delivery/1\nkey: a\nreader: ops\nmessage: m\n\
                       recorded_at: 2026-11-08T10:02:00-05:00\nexpires_at: 2026-11-15T10:02:00-05:00\n\n\
                       format: weir-delivery/1\nkey: b\nreader: ops\nmessage: m\n\
                       recorded_at: 2026-11-08T10:03:00-05:00\nexpires_at: 2026-11-15T10:03:00-05:00\n\n\
                       format: weir-delivery/1\nkey: c\nreader: ops\nmessage: m\n\
                       recorded_at: 2026-11-08T10:04:00-05:00\nexpires_at: 2026-11-15T10:04:00-05:00\n\n\
                       format: weir-confirmation/1\nkey: a\nreader: ops\nat: 2026-11-08T10:40:12-05:00\n\n\
                       format: weir-handover/1\nkey: b\nreader: ops\nby: notice\nat: 2026-11-08T10:41:00-05:00\n\n\
                       format: weir-confirmation/1\nkey: c\nreader: ops\nat: 2026-11-08T10:42:00-05:00\n\n\
                       format: weir-known/1\nreader: ops\nknown_at: 2026-11-08T10:40:12-05:00\n";

#[test]
fn an_earlier_log_upgraded() {
    let records = rec::read(EARLIER).unwrap();
    let upgraded = upgrade(&records).unwrap();
    let lines: Vec<String> = upgraded.iter().map(json::write).collect();
    assert_eq!(
        lines,
        [
            r#"{"format": "weir-delivery/2", "key": "a", "sequence": 1, "readers": ["ops"], "message": "m", "recorded_at": "2026-11-08T10:02:00-05:00", "expires_at": "2026-11-15T10:02:00-05:00"}"#,
            r#"{"format": "weir-delivery/2", "key": "b", "sequence": 2, "readers": ["ops"], "message": "m", "recorded_at": "2026-11-08T10:03:00-05:00", "expires_at": "2026-11-15T10:03:00-05:00"}"#,
            r#"{"format": "weir-delivery/2", "key": "c", "sequence": 3, "readers": ["ops"], "message": "m", "recorded_at": "2026-11-08T10:04:00-05:00", "expires_at": "2026-11-15T10:04:00-05:00"}"#,
            r#"{"format": "weir-confirmation/2", "key": "a", "sequence": 1, "reader": "ops", "at": "2026-11-08T10:40:12-05:00"}"#,
            r#"{"format": "weir-handover/1", "key": "b", "reader": "ops", "by": "notice", "at": "2026-11-08T10:41:00-05:00"}"#,
            r#"{"format": "weir-known/1", "reader": "ops", "known_at": "2026-11-08T10:40:12-05:00"}"#,
        ],
        "the position in the place of the first's confirmation, the third's left out"
    );
    let now = "2026-11-08T12:00:00-05:00";
    assert_eq!(
        pending(&upgraded, now).unwrap(),
        pending(&records, now).unwrap()
    );
    assert_eq!(
        upgrade(&upgraded).unwrap(),
        upgraded,
        "the current majors upgrade to themselves"
    );
    let held_twice = [
        records.clone(),
        rec::read(&EARLIER[..EARLIER.find("\n\n").unwrap()]).unwrap(),
    ]
    .concat();
    assert_eq!(
        upgrade(&held_twice).unwrap(),
        upgraded,
        "a later delivery under a held key is left out"
    );
    assert!(upgraded
        .iter()
        .all(|record| !matches!(record, Record::Earlier(_))));
}
