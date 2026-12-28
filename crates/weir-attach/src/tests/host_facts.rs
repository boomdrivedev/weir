//! What a host says of itself, the hosts connected to a store and the
//! cloud's refusal read and write as the calls `sync` spell them
//! (sync-calls).

use serde_json::{json, Value};

use crate::{ConnectedHostsAnswer, FactsRefusal, HostFacts};

/// The store of the examples.
const STORE: &str = "sluice_7c9e6679-7425-40de-944b-e07fc1f90ae7";

/// The three examples of `HostFacts`, as the form gives them.
fn facts() -> [Value; 3] {
    [
        json!({
            "host": "deneb",
            "signer": "deneb",
            "signer_key_fingerprint": "SHA256:FLERNAwV33Oo5uEsZVW5xjK2hOWcWg0ZAiBHpvY7/XM",
            "platforms": ["aarch64-darwin"],
            "free_cpu_cores": 6,
            "free_memory_bytes": 17179869184_u64,
            "is_draining": false,
            "unpushable_repositories": []
        }),
        json!({
            "host": "vega",
            "signer": null,
            "signer_key_fingerprint": null,
            "platforms": ["x86_64-linux", "aarch64-linux"],
            "free_cpu_cores": 0.5,
            "free_memory_bytes": 0,
            "is_draining": true,
            "unpushable_repositories": ["acme/shop"]
        }),
        json!({
            "host": "altair",
            "signer": "altair",
            "signer_key_fingerprint": "SHA256:2iO3koGaTXNpslvwugvxfEQjp1S0OAngwT0Q0+HqjGo",
            "platforms": ["x86_64-linux"],
            "free_cpu_cores": 8,
            "free_memory_bytes": 34359738368_u64,
            "is_draining": false,
            "unpushable_repositories": ["*"]
        }),
    ]
}

/// The two examples of `ConnectedHostsAnswer`, as the form gives them.
fn answers() -> [Value; 2] {
    let [mut deneb, mut vega, _] = facts();
    deneb["last_seen_at"] = json!("2026-12-26T09:40:05.000Z");
    vega["last_seen_at"] = json!("2026-12-26T09:39:58.412Z");
    [
        json!({"store": STORE, "hosts": [deneb, vega]}),
        json!({"store": STORE, "hosts": []}),
    ]
}

#[test]
fn each_example_of_the_forms_reads_and_writes_back_the_same() {
    for example in facts() {
        let read: HostFacts = serde_json::from_value(example.clone()).unwrap();
        assert_eq!(serde_json::to_value(read).unwrap(), example);
    }
    for example in answers() {
        let read: ConnectedHostsAnswer = serde_json::from_value(example.clone()).unwrap();
        assert_eq!(serde_json::to_value(read).unwrap(), example);
    }
    for example in [
        json!({
            "refused": "size",
            "words": "a host's facts are at most 2,048 bytes of JSON, and these are 2,300"
        }),
        json!({
            "refused": "host",
            "words": "these facts name the host deneb, and the cloud holds this host as vega; give the name it attached under"
        }),
    ] {
        let read: FactsRefusal = serde_json::from_value(example.clone()).unwrap();
        assert_eq!(serde_json::to_value(read).unwrap(), example);
    }
}
