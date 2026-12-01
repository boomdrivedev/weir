//! Each body is held to its JSON Schema of version 1, which the crate
//! carries (host-calls-schema).

use serde_json::{json, Value};

use crate::bodies::{check, Body};

#[test]
fn the_check_holds_each_body_to_its_version() {
    for body in Body::ALL {
        let schema: Value = serde_json::from_str(body.schema()).unwrap();
        let examples = schema["examples"].as_array().unwrap();
        assert!(!examples.is_empty(), "{} gives no example", body.name());
        for example in examples {
            assert_eq!(check(body, example), Ok(()), "{}: {example}", body.name());
        }
    }
    let refused = check(
        Body::ForgeTokenRequest,
        &json!({"repository": "example/app", "drive": "d-1"}),
    )
    .unwrap_err();
    assert!(refused.contains("ForgeTokenRequest"), "{refused}");
    assert!(refused.contains("additionalProperties"), "{refused}");
    let secret = check(
        Body::SyncTokenAnswer,
        &json!({"token": "bds1.secret", "store": "test_atlas"}),
    )
    .unwrap_err();
    assert!(!secret.contains("secret"), "{secret}");
}
