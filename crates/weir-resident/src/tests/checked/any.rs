//! No refusal holds a value (checked-events).

use proptest::prelude::*;
use serde_json::{json, Map};

use super::*;
use crate::check::check;

/// What stands where the token or the path goes.
const HERE: &str = "here";

/// Any arguments with [`HERE`] in them once, as a text or as a key, so many
/// levels down.
fn any_args() -> impl Strategy<Value = Value> {
    let start = prop_oneof![Just(json!(HERE)), Just(json!({ HERE: "milk" }))];
    let around = |inner: BoxedStrategy<Value>| {
        (inner, "[a-z/~]{1,6}", 0..3usize, any::<bool>()).prop_map(|(inner, key, before, list)| {
            if list {
                let mut items = vec![json!("milk"); before];
                items.push(inner);
                return Value::Array(items);
            }
            let mut fields = Map::new();
            fields.insert("a".to_string(), json!(before));
            fields.insert(format!("k{key}"), inner);
            Value::Object(fields)
        })
    };
    (0..4usize).prop_flat_map(move |deep| {
        let mut args = start.clone().boxed();
        for _ in 0..=deep {
            args = around(args).boxed();
        }
        args
    })
}

/// `args` with `value` in the place of [`HERE`].
fn put(args: &Value, value: &str) -> Value {
    match args {
        Value::String(text) if text == HERE => json!(value),
        Value::Array(items) => items.iter().map(|item| put(item, value)).collect(),
        Value::Object(fields) => fields
            .iter()
            .map(|(key, held)| {
                let key = if key == HERE { value } else { key };
                (key.to_string(), put(held, value))
            })
            .collect::<Map<_, _>>()
            .into(),
        other => other.clone(),
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn any_refused_event(
        args in any_args(),
        value in prop::sample::select(vec![
            token(),
            DIGEST.to_string(),
            PATH.to_string(),
            "~/notes".to_string(),
        ]),
        before in prop::sample::select(vec!["", "see "]),
    ) {
        let args = put(&args, &format!("{before}{value}"));
        let refused = check(&spoken(), &Fields::default(), None, "client", None, "v1.Kept", &args);
        let refused = refused.expect_err("the event is refused");
        let is = matches!(refused, Unfit::Secret { .. } | Unfit::Path { .. });
        prop_assert!(is, "{refused:?}");
        prop_assert!(!refused.to_string().contains(&value), "{refused}");
        prop_assert!(!format!("{refused:?}").contains(&value), "{refused:?}");
    }
}
