//! The statement that a host's key signs, the call labels that the
//! caller supplies, and the check of a statement from its fields
//! (a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach).

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use ed25519_dalek::{Signature, VerifyingKey};

use super::key::rfc_8032_key;
use crate::error::{Call, CallError};
use crate::statement::{
    attach_signature, code_digest, context, header, registry, statement, CONNECT, REGISTRY,
};
use crate::{check_statement, CallLabels, Statement, StatementRefused};

/// The call labels the tests use, which name no tool.
pub(crate) fn example() -> CallLabels {
    CallLabels::new("example", "ExampleHost").unwrap()
}

/// Whether `signature`, in base64url, is a valid signature of `message` by
/// RFC 8032's first test key, checked strictly.
pub(crate) fn verifies(signature: &str, message: &[u8]) -> bool {
    let key = VerifyingKey::from_bytes(&rfc_8032_key().public()).unwrap();
    let bytes: [u8; 64] = URL_SAFE_NO_PAD
        .decode(signature)
        .unwrap()
        .try_into()
        .unwrap();
    key.verify_strict(message, &Signature::from_bytes(&bytes))
        .is_ok()
}

#[test]
fn labels_of_the_wrong_form_are_refused() {
    let error = CallLabels::new("ex ample", "ExampleHost").unwrap_err();
    assert!(matches!(error, CallError::Given(_)), "{error:?}");
    assert!(error.to_string().contains("ex ample"), "{error}");
    for (prefix, scheme) in [
        ("Example", "ExampleHost"),
        ("1example", "ExampleHost"),
        ("", "ExampleHost"),
        ("example", "Example Host"),
        ("example", "Example-Host"),
        ("example", ""),
    ] {
        assert!(
            CallLabels::new(prefix, scheme).is_err(),
            "{prefix} {scheme}"
        );
    }
    assert!(CallLabels::new("example2", "Example2Host").is_ok());
}

#[test]
fn a_sync_tokens_statement() {
    let origin = "https://cloud.example";
    let header = header(
        &example(),
        &rfc_8032_key(),
        origin,
        1_796_000_000,
        &[0; 16],
        Call::SyncToken.context_name().unwrap(),
        &[b"test_atlas"],
    );
    let prefix = "ExampleHost 11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo.1796000000.AAAAAAAAAAAAAAAAAAAAAA.";
    assert!(header.starts_with(prefix), "{header}");
    let signature = &header[prefix.len()..];
    let mut message = b"example.v1 sync".to_vec();
    for field in [
        origin.as_bytes(),
        &rfc_8032_key().public(),
        b"1796000000",
        &[0; 16],
        b"test_atlas",
    ] {
        message.push(0);
        message.extend_from_slice(field);
    }
    assert!(
        verifies(signature, &message),
        "the signature does not verify"
    );
}

#[test]
fn a_forge_tokens_context() {
    let bytes = context(
        &example(),
        Call::ForgeToken.context_name().unwrap(),
        &[b"https://cloud.example", b"example/app"],
    );
    assert!(bytes.starts_with(b"example.v1 forge token\0"));
    assert!(bytes.ends_with(b"\0example/app"));
    let header = header(
        &example(),
        &rfc_8032_key(),
        "https://cloud.example",
        1_796_000_000,
        &[0; 16],
        Call::ForgeToken.context_name().unwrap(),
        &[b"example/app"],
    );
    let signature = header.rsplit('.').next().unwrap();
    let mut message = b"example.v1 forge token".to_vec();
    for field in [
        "https://cloud.example".as_bytes(),
        &rfc_8032_key().public(),
        b"1796000000",
        &[0; 16],
        b"example/app",
    ] {
        message.push(0);
        message.extend_from_slice(field);
    }
    assert!(verifies(signature, &message));
}

/// The context for `name` with the origin `https://cloud.example`, RFC
/// 8032's first test key, the time 1796000000 and a nonce of 16 zero
/// bytes, followed by each field in `after`.
fn example_context(name: &str, after: &[&[u8]]) -> Vec<u8> {
    let mut message = format!("example.v1 {name}").into_bytes();
    for field in [
        "https://cloud.example".as_bytes(),
        &rfc_8032_key().public(),
        b"1796000000",
        &[0; 16],
    ]
    .into_iter()
    .chain(after.iter().copied())
    {
        message.push(0);
        message.extend_from_slice(field);
    }
    message
}

#[test]
fn a_connects_statement() {
    let header = header(
        &example(),
        &rfc_8032_key(),
        "https://cloud.example",
        1_796_000_000,
        &[0; 16],
        CONNECT,
        &[],
    );
    let prefix = "ExampleHost 11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo.1796000000.AAAAAAAAAAAAAAAAAAAAAA.";
    assert!(header.starts_with(prefix), "{header}");
    let signature = &header[prefix.len()..];
    let context = example_context("connect", &[]);
    assert!(
        verifies(signature, &context),
        "the signature does not verify over the connect's context"
    );
    let mut with_nul = context.clone();
    with_nul.push(0);
    assert!(
        !verifies(signature, &with_nul),
        "the signature verifies over a context with a NUL byte after the nonce"
    );
    assert!(
        !verifies(signature, &example_context("sync", &[b""])),
        "the signature verifies over the sync context of an empty store"
    );
}

#[test]
fn a_fresh_nonce_for_each_statement() {
    let make = || {
        statement(
            &example(),
            &rfc_8032_key(),
            "https://cloud.example",
            1_796_000_000,
            Call::SyncToken,
            &[("store id", "test_atlas")],
        )
        .unwrap()
    };
    let nonce = |header: &str| header.split('.').nth(2).unwrap().to_string();
    let (one, two) = (make(), make());
    assert_ne!(nonce(&one), nonce(&two));
    assert_eq!(URL_SAFE_NO_PAD.decode(nonce(&one)).unwrap().len(), 16);
}

#[test]
fn a_store_id_with_a_nul_byte() {
    for store in ["test_\0atlas", ""] {
        let error = statement(
            &example(),
            &rfc_8032_key(),
            "https://cloud.example",
            1_796_000_000,
            Call::SyncToken,
            &[("store id", store)],
        )
        .unwrap_err();
        assert!(matches!(error, CallError::Given(_)), "{error:?}");
        assert!(error.to_string().contains("store id"), "{error}");
    }
}

/// The following drive, the follow and the repository of the read's tests.
const DRIVE: &str = "7c9e6679-7425-40de-944b-e07fc1f90ae7";
const FOLLOW: &str = "3f2b8c1d-5e6a-4b7c-9d8e-0f1a2b3c4d5e";
const REPOSITORY: &str = "example/app";

#[test]
fn the_reads_statement() {
    let name = Call::FollowReleases.context_name().unwrap();
    assert_eq!(name, "follow releases");
    let after: [&[u8]; 3] = [DRIVE.as_bytes(), FOLLOW.as_bytes(), REPOSITORY.as_bytes()];
    let header = header(
        &example(),
        &rfc_8032_key(),
        "https://cloud.example",
        1_796_000_000,
        &[0; 16],
        name,
        &after,
    );
    let prefix = "ExampleHost 11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo.1796000000.AAAAAAAAAAAAAAAAAAAAAA.";
    assert!(header.starts_with(prefix), "{header}");
    let signature = &header[prefix.len()..];
    let context = example_context("follow releases", &after);
    assert!(context.ends_with(
        b"\x007c9e6679-7425-40de-944b-e07fc1f90ae7\x003f2b8c1d-5e6a-4b7c-9d8e-0f1a2b3c4d5e\x00example/app"
    ));
    assert!(
        verifies(signature, &context),
        "the signature does not verify over the read's context"
    );
    let signed = statement(
        &example(),
        &rfc_8032_key(),
        "https://cloud.example",
        1_796_000_000,
        Call::FollowReleases,
        &[
            ("drive", DRIVE),
            ("follow", FOLLOW),
            ("repository", REPOSITORY),
        ],
    )
    .unwrap();
    let parts: Vec<&str> = signed.split('.').collect();
    assert_eq!(parts.len(), 4, "{signed}");
    let nonce = URL_SAFE_NO_PAD.decode(parts[2]).unwrap();
    let mut message = b"example.v1 follow releases".to_vec();
    for field in [
        "https://cloud.example".as_bytes(),
        &rfc_8032_key().public(),
        b"1796000000",
        &nonce,
        DRIVE.as_bytes(),
        FOLLOW.as_bytes(),
        REPOSITORY.as_bytes(),
    ] {
        message.push(0);
        message.extend_from_slice(field);
    }
    assert!(
        verifies(parts[3], &message),
        "the statement does not sign the drive, the follow and the repository in order"
    );
    for (what, fields) in [
        (
            "follow",
            [("drive", DRIVE), ("follow", ""), ("repository", REPOSITORY)],
        ),
        (
            "repository",
            [
                ("drive", DRIVE),
                ("follow", FOLLOW),
                ("repository", "example/\0app"),
            ],
        ),
    ] {
        let error = statement(
            &example(),
            &rfc_8032_key(),
            "https://cloud.example",
            1_796_000_000,
            Call::FollowReleases,
            &fields,
        )
        .unwrap_err();
        assert!(matches!(error, CallError::Given(_)), "{error:?}");
        assert!(
            error.to_string().contains(&format!("the {what}")),
            "{error}"
        );
    }
}

/// The registry statement of RFC 8032's first test key for
/// `https://packages.example` at the time 1796000000, with the word
/// `example`, as another implementation of Ed25519 signed it.
const REGISTRY_STATEMENT: &str = "host.11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo.1796000000.RC8Jiz6N8WUe9DqKY0ZjVfRf9w8RxoFudaOTuIexnbJyjlvVHQRBa3G2-097WGvsIf5GzQAJleDNJpTQBWE2Cw";

#[test]
fn a_registry_statements_bytes() {
    let statement = registry(
        &example(),
        &rfc_8032_key(),
        "https://packages.example",
        1_796_000_000,
    );
    assert_eq!(statement, REGISTRY_STATEMENT);
}

#[test]
fn another_origin_time_or_word() {
    let first = context(
        &example(),
        REGISTRY,
        &[
            b"https://packages.example",
            &rfc_8032_key().public(),
            b"1796000000",
        ],
    );
    let signature = |statement: &str| statement.rsplit('.').next().unwrap().to_string();
    assert!(
        verifies(&signature(REGISTRY_STATEMENT), &first),
        "the first statement does not verify over its own context"
    );
    let other = CallLabels::new("other", "ExampleHost").unwrap();
    for (labels, origin, time) in [
        (&example(), "https://other.example", 1_796_000_000),
        (&example(), "https://packages.example", 1_796_000_001),
        (&other, "https://packages.example", 1_796_000_000),
    ] {
        let statement = registry(labels, &rfc_8032_key(), origin, time);
        assert!(
            !verifies(&signature(&statement), &first),
            "{labels:?} {origin} {time}: the signature verifies over the first statement's context"
        );
    }
}

/// The attach code of the checks' attach, which is no real code.
const CODE: &str = "2a9d4f6c-3e1b-4a7d-8c5e-9f0b1d2e3c4a";

/// The parts of a header that weir formed: its time, its nonce and its
/// signature.
fn parts(header: &str) -> (String, String, String) {
    let parts: Vec<&str> = header.split_once(' ').unwrap().1.split('.').collect();
    (
        parts[1].to_string(),
        parts[2].to_string(),
        parts[3].to_string(),
    )
}

#[test]
fn an_attachs_statement_checked() {
    let origin = "https://cloud.example";
    let signature = attach_signature(&example(), &rfc_8032_key(), origin, CODE);
    let attach = Statement::Attach {
        origin: origin.to_string(),
        digest: code_digest(CODE),
    };
    assert_eq!(
        check_statement(&example(), &rfc_8032_key().public(), &attach, &signature),
        Ok(())
    );
}

#[test]
fn a_statement_checked_under_another_word() {
    let origin = "https://cloud.example";
    let signature = attach_signature(&example(), &rfc_8032_key(), origin, CODE);
    let attach = Statement::Attach {
        origin: origin.to_string(),
        digest: code_digest(CODE),
    };
    let other = CallLabels::new("other", "OtherHost").unwrap();
    let refused =
        check_statement(&other, &rfc_8032_key().public(), &attach, &signature).unwrap_err();
    assert_eq!(refused, StatementRefused::DoesNotVerify);
    assert!(refused.to_string().contains("does not verify"), "{refused}");
}

#[test]
fn a_syncs_statement_of_another_store() {
    let origin = "https://cloud.example";
    let header = statement(
        &example(),
        &rfc_8032_key(),
        origin,
        1_796_000_000,
        Call::SyncToken,
        &[("store id", "test_atlas")],
    )
    .unwrap();
    let (time, nonce, signature) = parts(&header);
    let sync = |store: &str| Statement::Sync {
        origin: origin.to_string(),
        time: time.clone(),
        nonce: nonce.clone(),
        store: store.to_string(),
    };
    let key = rfc_8032_key().public();
    assert_eq!(
        check_statement(&example(), &key, &sync("test_atlas"), &signature),
        Ok(())
    );
    let refused = check_statement(&example(), &key, &sync("test_other"), &signature).unwrap_err();
    assert_eq!(refused, StatementRefused::DoesNotVerify);
    assert!(refused.to_string().contains("does not verify"), "{refused}");
}

#[test]
fn a_nonce_of_no_form() {
    let origin = "https://cloud.example";
    let header = header(
        &example(),
        &rfc_8032_key(),
        origin,
        1_796_000_000,
        &[0; 16],
        CONNECT,
        &[],
    );
    let (time, nonce, signature) = parts(&header);
    let connect = |nonce: &str| Statement::Connect {
        origin: origin.to_string(),
        time: time.clone(),
        nonce: nonce.to_string(),
    };
    let key = rfc_8032_key().public();
    assert_eq!(
        check_statement(&example(), &key, &connect(&nonce), &signature),
        Ok(())
    );
    for nonce in [
        "AAAAAAAAAAAAAAAAAAAA",
        "AAAAAAAAAAAAAAAAAAAAAAAA",
        "AAAAAAAAAAAAAAAAAAAA+A",
        "",
    ] {
        let refused = check_statement(&example(), &key, &connect(nonce), &signature).unwrap_err();
        assert!(
            matches!(refused, StatementRefused::Field { field: "nonce", .. }),
            "{nonce}: {refused:?}"
        );
        assert!(refused.to_string().contains("nonce"), "{refused}");
    }
}
