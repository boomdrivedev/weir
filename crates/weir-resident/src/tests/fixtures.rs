//! The cloud's test store, version 1, copied from the cloud's own, and its
//! Rust, which weir's generator writes and the proof against the cloud
//! builds on (store-sync, "A note reaches a second host through the
//! store's object").

use std::path::PathBuf;

use weir_schema::{Form, Outputs};

#[test]
fn the_test_stores_committed_rust() {
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/test-store");
    let rust = fixture.join("rust");
    let outputs = Outputs {
        form: Form::Store,
        rust: Some(&rust),
        typescript: None,
    };
    let differences = weir_schema::check(&fixture.join("schema"), &outputs).unwrap();
    let named: Vec<String> = differences.iter().map(ToString::to_string).collect();
    assert_eq!(
        named,
        Vec::<String>::new(),
        "`weir schema gen crates/weir-resident/tests/fixtures/test-store/schema --rust crates/weir-resident/tests/fixtures/test-store/rust` writes it again"
    );
}
