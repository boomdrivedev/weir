//! Facts at rest are one `fact` field per value
//! (weir-policy-holds-the-facts-and-the-policy-and-a-rules-move-is-formed-at-the-tip-its-write-lands-on),
//! and soaks one `soak` field per installation
//! (a-soak-names-an-installation-and-a-duration-in-timber-and-weir).

use crate::{Facts, Soaks};
use jiff::Timestamp;
use serde_json::json;

#[test]
fn facts_at_rest_in_their_names_order() {
    let stated =
        Facts::stated(&json!({"level": "patch", "attendee": ["b@acme.com", "a@acme.com"]}))
            .expect("stated facts");
    let fields = stated.to_fields();
    assert_eq!(
        fields,
        [
            r#"attendee "b@acme.com""#,
            r#"attendee "a@acme.com""#,
            r#"level "patch""#
        ]
    );
    let read = Facts::from_fields(fields.iter().map(String::as_str)).expect("facts at rest");
    assert_eq!(read, stated);

    // A fact of one value and a list of one read back alike.
    let one = Facts::stated(&json!({"length": 900, "released": "2026-11-14", "recorded": true}))
        .expect("stated facts");
    let listed =
        Facts::stated(&json!({"length": [900], "released": ["2026-11-14"], "recorded": [true]}))
            .expect("stated facts");
    assert_eq!(one.to_fields(), listed.to_fields());
    let fields = one.to_fields();
    assert_eq!(
        fields,
        ["length 900", "recorded true", r#"released "2026-11-14""#]
    );
    assert_eq!(
        Facts::from_fields(fields.iter().map(String::as_str)).expect("facts at rest"),
        listed
    );
}

#[test]
fn a_recorded_fact_under_a_word_of_a_condition() {
    let field = r#"any "x""#;
    let read = Facts::from_fields([field]).expect("a fact at rest");
    assert_eq!(read.to_fields(), [field]);
}

#[test]
fn a_fact_field_out_of_shape() {
    let error = Facts::from_fields(["level patch"]).expect_err("not JSON");
    assert_eq!(error.field, "fact");
    assert!(error.reason.contains("`level patch`"), "{error}");
    for field in [
        "level",
        r#"level  "patch""#,
        r#"Level "patch""#,
        r#"says "request""#,
        r#"attendee.client true"#,
        r#"title "Daily stand-up""#,
        r#"level {"major": 2}"#,
        r#"level ["patch"]"#,
        "level null",
    ] {
        let error = Facts::from_fields([field]).expect_err(field);
        assert_eq!(error.field, "fact", "{field}");
    }
}

fn at(text: &str) -> Timestamp {
    text.parse().expect("an instant")
}

#[test]
fn soaks_at_rest_in_their_names_order() {
    let stated = Soaks::stated(&json!({
        "staging east": "2026-12-13T04:00:00-05:00",
        "production": "2026-12-14T09:00:00Z",
    }))
    .expect("stated soaks");
    assert_eq!(stated.get("production"), Some(at("2026-12-14T09:00:00Z")));
    assert_eq!(stated.get("staging east"), Some(at("2026-12-13T09:00:00Z")));
    let fields = stated.to_fields();
    assert_eq!(
        fields,
        [
            r#"2026-12-14T09:00:00Z "production""#,
            r#"2026-12-13T09:00:00Z "staging east""#
        ]
    );
    let read = Soaks::from_fields(fields.iter().map(String::as_str)).expect("soaks at rest");
    assert_eq!(read, stated);
    // Soaks serialize as the object they are read from.
    let json = serde_json::to_value(&stated).expect("soaks as JSON");
    assert_eq!(Soaks::stated(&json), Ok(stated));
}

#[test]
fn a_soak_field_out_of_shape() {
    for field in [
        "soak: production 2026-12-14T09:00:00Z",
        "soak: 2026-12-14T09:00:00Z production",
        r#"soak: 2026-12-14T09:00:00Z """#,
    ] {
        let value = field.strip_prefix("soak: ").expect("a soak field");
        let error = Soaks::from_fields([value]).expect_err(field);
        assert_eq!(error.field, "soak", "{field}");
        assert!(error.reason.contains(value), "{error}");
    }
}
