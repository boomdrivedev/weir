//! The cloud's origin is stored as an origin only, and plain HTTP is
//! allowed only for this machine.

use super::attachment::{host_toml, ATTACHED};
use crate::{read_attachment, AttachmentError, Origin};

/// The file of an attached host whose `cloud_origin` is `origin`.
fn with_origin(origin: &str) -> String {
    ATTACHED.replace("https://cloud.example", origin)
}

#[test]
fn an_origin_of_this_machine_over_http() {
    for origin in [
        "http://localhost:8787",
        "http://127.0.0.1:8787",
        "http://[::1]:8787",
    ] {
        let scratch = tempfile::tempdir().unwrap();
        let path = host_toml(scratch.path(), &with_origin(origin));
        let attachment = read_attachment(&path).unwrap().unwrap();
        assert_eq!(attachment.cloud_origin.as_str(), origin);
    }
}

#[test]
fn another_machine_over_http() {
    let scratch = tempfile::tempdir().unwrap();
    let path = host_toml(scratch.path(), &with_origin("http://cloud.example"));
    match read_attachment(&path) {
        Err(AttachmentError::Refused { refusals, .. }) => {
            let keys: Vec<&str> = refusals.iter().map(|r| r.key.as_str()).collect();
            assert_eq!(keys, ["cloud_origin"]);
        }
        other => panic!("not refused: {other:?}"),
    }
    assert!(Origin::of_address("http://cloud.example").is_err());
    assert!(Origin::of_address("ftp://cloud.example").is_err());
}

#[test]
fn an_address_with_a_path() {
    let origin = Origin::of_address("https://Cloud.Example/console/").unwrap();
    assert_eq!(origin.as_str(), "https://cloud.example");
    let origin = Origin::of_address("https://cloud.example:443/").unwrap();
    assert_eq!(origin.as_str(), "https://cloud.example");
    let origin = Origin::of_address("https://cloud.example:8443").unwrap();
    assert_eq!(origin.as_str(), "https://cloud.example:8443");
    let error = Origin::read("https://Cloud.Example/console/").unwrap_err();
    assert!(
        error.to_string().contains("https://cloud.example"),
        "{error}"
    );
}

#[test]
fn the_address_of_a_socket() {
    let address = |origin: &str| {
        Origin::of_address(origin)
            .unwrap()
            .socket_address("/host/v1/connect")
    };
    assert_eq!(
        address("https://cloud.example"),
        "wss://cloud.example/host/v1/connect"
    );
    assert_eq!(
        address("https://cloud.example:8443"),
        "wss://cloud.example:8443/host/v1/connect"
    );
    assert_eq!(
        address("http://localhost:8787"),
        "ws://localhost:8787/host/v1/connect"
    );
    assert_eq!(
        address("http://[::1]:8787"),
        "ws://[::1]:8787/host/v1/connect"
    );
}
