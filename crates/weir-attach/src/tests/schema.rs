//! The calls' bodies, defined by the published schema of calls
//! `calls/host` at the commit weir pins, whose folder weir's shell names in
//! `WEIR_PUBLISHED_SCHEMAS`: each body of version 7, the version whose
//! bodies the crate sends and reads, is closed to unknown fields and
//! carries the limits that the Worker checks
//! (each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published).
//! The tests read the pinned copy, and fail outside weir's shell.

use std::ffi::OsString;
use std::path::PathBuf;

use serde_json::{json, Value};
use weir_bounded::Halt;
use weir_schema::{check_schema, read_schema, Form, Mark, Schema};

use super::calls::LIMIT;
use super::sign_in_calls::{attach_code, attach_code_answer, sign_in_answer};
use super::worker::Worker;
use crate::bodies::VERSION;
use crate::policy::Policy;
use crate::sign_in::{ask_attach_code, ask_sign_in_code};
use crate::Origin;

/// The variable that names the folder of the published schemas at the
/// commit weir pins.
const PUBLISHED: &str = "WEIR_PUBLISHED_SCHEMAS";

/// The folder of the calls' schema, `calls/host` of the published schemas
/// that `published` names, or why there is none, naming the variable.
fn calls_in(published: Option<OsString>) -> Result<PathBuf, String> {
    set_in(published, "calls/host")
}

/// The folder `set` of the published schemas that `published` names, or
/// why there is none, naming the variable.
fn set_in(published: Option<OsString>, set: &str) -> Result<PathBuf, String> {
    const SETS: &str =
        "weir's shell sets it to the folder of the published schemas at the commit weir pins";
    let Some(published) = published.filter(|published| !published.is_empty()) else {
        return Err(format!("{PUBLISHED} is not set: {SETS}"));
    };
    let folder = PathBuf::from(&published).join(set);
    if folder.is_dir() {
        Ok(folder)
    } else {
        Err(format!(
            "{PUBLISHED} names {}, which holds no {set}: {SETS}",
            PathBuf::from(published).display()
        ))
    }
}

/// The folder of the calls' schema in the pinned published copy.
pub(crate) fn folder() -> PathBuf {
    calls_in(std::env::var_os(PUBLISHED)).unwrap_or_else(|why| panic!("{why}"))
}

/// The folder of the sync calls' schema, `calls/sync`, in the pinned
/// published copy.
pub(crate) fn sync_folder() -> PathBuf {
    set_in(std::env::var_os(PUBLISHED), "calls/sync").unwrap_or_else(|why| panic!("{why}"))
}

/// The crate's call schemas, read and checked by weir's generator.
fn schema() -> Schema {
    let tree = read_schema(&folder()).unwrap();
    match check_schema(&tree, Form::Calls) {
        Ok(schema) => schema,
        Err(refusals) => panic!("the schema of calls is refused: {refusals:#?}"),
    }
}

/// Whether `instance` passes the JSON Schema of `body` at the version that
/// the crate writes, `VERSION`, read from the schema's files with the
/// shared definitions registered locally, so nothing is fetched.
fn takes(body: &str, instance: &Value) -> bool {
    let schema = schema();
    let version = schema
        .versions
        .iter()
        .find(|version| version.number == VERSION)
        .unwrap_or_else(|| panic!("the schema holds no version {VERSION}"));
    let registry = jsonschema::Registry::new()
        .add(
            format!("json-schema:///v{VERSION}/shared.schema.json"),
            version.shared.clone().unwrap(),
        )
        .unwrap()
        .prepare()
        .unwrap();
    let file = version
        .events
        .iter()
        .find(|file| file.name == body)
        .unwrap_or_else(|| panic!("version {VERSION} holds no body {body}"));
    jsonschema::options()
        .with_registry(&registry)
        .with_base_uri(format!("json-schema:///v{VERSION}/{body}.schema.json"))
        .build(&file.schema)
        .unwrap()
        .is_valid(instance)
}

#[test]
fn the_schema_read() {
    let schema = schema();
    assert_eq!(schema.form, Form::Calls);
    let numbers: Vec<u32> = schema.versions.iter().map(|v| v.number).collect();
    assert_eq!(numbers, [1, 2, 3, 4, 5, 6, 7]);
    let version = &schema.versions[6];
    let bodies: Vec<&str> = version.events.iter().map(|b| b.name.as_str()).collect();
    assert_eq!(
        bodies,
        [
            "AgentIdentityAnswer",
            "AgentIdentityRequest",
            "AttachAnswer",
            "AttachCodeAnswer",
            "AttachCodeRequest",
            "AttachRequest",
            "FileDownloadsAnswer",
            "FileDownloadsRequest",
            "FileUploadsAnswer",
            "FileUploadsRequest",
            "FollowReleasesAnswer",
            "FollowReleasesRequest",
            "ForgeTokenAnswer",
            "ForgeTokenRequest",
            "JoinAnswer",
            "JoinRequest",
            "LocalLedgerAnswer",
            "LocalLedgerRequest",
            "MachineKeyAnswer",
            "MachineKeyRequest",
            "MemberKeyAnswer",
            "MemberKeyRequest",
            "Refusal",
            "SignInCodeAnswer",
            "SignInCodeRequest",
            "SyncTokenAnswer",
            "SyncTokenRequest"
        ]
    );
    let shared = version.shared.as_ref().unwrap();
    let mut definitions: Vec<&String> = shared["$defs"].as_object().unwrap().keys().collect();
    definitions.sort();
    assert_eq!(
        definitions,
        [
            "channel",
            "credential",
            "digest",
            "drive",
            "envelope",
            "expires_at",
            "fingerprint",
            "follow",
            "lapses_at",
            "ledger_size",
            "local_entry",
            "member",
            "member_key",
            "repository",
            "revision",
            "sign_in_code",
            "sign_in_secret",
            "size",
            "sshsig",
            "store"
        ]
    );
    for body in &version.events {
        let examples = body.schema["examples"].as_array().unwrap();
        assert!(!examples.is_empty(), "{} gives no example", body.name);
        for example in examples {
            assert!(
                takes(&body.name, example),
                "{} refuses {example}",
                body.name
            );
        }
    }
}

#[test]
fn a_field_the_version_does_not_name() {
    let instance = json!({"repository": "example/app", "drive": "d-1"});
    assert!(!takes("ForgeTokenRequest", &instance));
    assert!(takes(
        "ForgeTokenRequest",
        &json!({"repository": "example/app"})
    ));
}

/// An attach's answer of the one drive `drive`.
fn attach_answer(drive: Value) -> Value {
    json!({
        "host": "hst-21fe31dfa154a261626bf854046fd227",
        "account": "acct-1",
        "drives": [drive]
    })
}

#[test]
fn a_drive_with_no_name() {
    let answer = attach_answer(json!({
        "id": "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        "stores": ["notes", "ledger"]
    }));
    assert!(takes("AttachAnswer", &answer));
}

#[test]
fn a_drive_with_no_stores() {
    let answer = attach_answer(json!({
        "id": "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        "name": "atlas"
    }));
    assert!(!takes("AttachAnswer", &answer));
    let answer = attach_answer(json!({
        "id": "7c9e6679-7425-40de-944b-e07fc1f90ae7",
        "name": "atlas",
        "stores": []
    }));
    assert!(takes("AttachAnswer", &answer));
}

#[test]
fn a_sync_token_with_no_registry() {
    let mut answer = json!({
        "token": "bds1.abc",
        "store": "test_atlas",
        "expires_at": "2026-12-01T10:15:00Z"
    });
    assert!(takes("SyncTokenAnswer", &answer));
    answer["registry"] = Value::Null;
    assert!(takes("SyncTokenAnswer", &answer));
}

#[test]
fn a_stores_name_in_upper_case() {
    let answer = |store: &str| {
        attach_answer(json!({
            "id": "7c9e6679-7425-40de-944b-e07fc1f90ae7",
            "name": "atlas",
            "stores": [store]
        }))
    };
    assert!(!takes("AttachAnswer", &answer("Notes")));
    assert!(takes("AttachAnswer", &answer("notes")));
}

#[test]
fn an_empty_machine() {
    let request = |machine: &str| {
        json!({
            "key": "11qYAYKxCrfVS_7TyWQHOg7hcvPapiMlrwIaaPcHURo",
            "machine": machine,
            "signature": "AAAA"
        })
    };
    assert!(!takes("AttachRequest", &request("")));
    assert!(!takes("AttachRequest", &request(&"m".repeat(256))));
    assert!(takes("AttachRequest", &request(&"m".repeat(255))));
}

#[test]
fn a_refusal_of_no_check() {
    let refusal = |refused: &str| json!({"refused": refused, "words": "Refused."});
    assert!(!takes("Refusal", &refusal("expired")));
    assert!(takes("Refusal", &refusal("lapsed")));
}

/// The fingerprint of the five bytes `hello`.
const HELLO: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";

/// An uploads answer of the one file `file`.
fn uploads_answer(file: Value) -> Value {
    json!({"store": "test_7c9e6679-7425-40de-944b-e07fc1f90ae7", "files": [file]})
}

/// An uploads request of `files`.
fn uploads_request(files: Vec<Value>) -> Value {
    json!({"store": "test_7c9e6679-7425-40de-944b-e07fc1f90ae7", "files": files})
}

/// A file of `size` bytes whose fingerprint is `fingerprint`, as a request
/// names it.
fn file(fingerprint: &str, size: i64) -> Value {
    json!({"fingerprint": fingerprint, "size": size})
}

#[test]
fn a_file_not_held() {
    let answer = uploads_answer(json!({
        "fingerprint": HELLO,
        "size": 5,
        "held": false,
        "url": "https://files.example/drives/d-1/files/2cf2?X-Amz-Signature=feedface",
        "headers": {
            "content-length": "5",
            "x-amz-checksum-sha256": "LPJNul+wow4m6DsqxbninhsWHlwfp0JecwQzYpOLmCQ="
        },
        "expires_at": "2026-12-01T10:15:00Z"
    }));
    assert!(takes("FileUploadsAnswer", &answer));
}

#[test]
fn a_file_held() {
    let answer = uploads_answer(json!({"fingerprint": HELLO, "size": 5, "held": true}));
    assert!(takes("FileUploadsAnswer", &answer));
}

#[test]
fn a_header_the_version_does_not_name() {
    let answer = |headers: Value| {
        uploads_answer(json!({
            "fingerprint": HELLO,
            "size": 5,
            "held": false,
            "url": "https://files.example/drives/d-1/files/2cf2",
            "headers": headers,
            "expires_at": "2026-12-01T10:15:00Z"
        }))
    };
    let named = json!({
        "content-length": "5",
        "x-amz-checksum-sha256": "LPJNul+wow4m6DsqxbninhsWHlwfp0JecwQzYpOLmCQ="
    });
    let mut unnamed = named.clone();
    unnamed["content-type"] = json!("application/octet-stream");
    assert!(!takes("FileUploadsAnswer", &answer(unnamed)));
    assert!(takes("FileUploadsAnswer", &answer(named)));
}

#[test]
fn a_fingerprint_in_upper_case() {
    let upper = HELLO.replace("cf", "CF");
    assert!(!takes(
        "FileUploadsRequest",
        &uploads_request(vec![file(&upper, 5)])
    ));
    assert!(takes(
        "FileUploadsRequest",
        &uploads_request(vec![file(HELLO, 5)])
    ));
}

#[test]
fn a_negative_size() {
    assert!(!takes(
        "FileUploadsRequest",
        &uploads_request(vec![file(HELLO, -1)])
    ));
    assert!(takes(
        "FileUploadsRequest",
        &uploads_request(vec![file(HELLO, 0)])
    ));
}

#[test]
fn a_size_past_what_javascript_holds() {
    assert!(!takes(
        "FileUploadsRequest",
        &uploads_request(vec![file(HELLO, 9_007_199_254_740_992)])
    ));
    assert!(takes(
        "FileUploadsRequest",
        &uploads_request(vec![file(HELLO, 9_007_199_254_740_991)])
    ));
}

#[test]
fn too_many_files() {
    let files = |count: usize| vec![file(HELLO, 5); count];
    assert!(!takes("FileUploadsRequest", &uploads_request(files(65))));
    assert!(takes("FileUploadsRequest", &uploads_request(files(64))));
}

#[test]
fn no_file() {
    assert!(!takes("FileUploadsRequest", &uploads_request(Vec::new())));
}

/// A downloads answer of the one file `file`.
fn downloads_answer(file: Value) -> Value {
    json!({"store": "test_7c9e6679-7425-40de-944b-e07fc1f90ae7", "files": [file]})
}

/// A downloads request of `files`.
fn downloads_request(files: Vec<Value>) -> Value {
    json!({"store": "test_7c9e6679-7425-40de-944b-e07fc1f90ae7", "files": files})
}

#[test]
fn a_downloads_answer_of_a_held_file() {
    let answer = downloads_answer(json!({
        "fingerprint": HELLO,
        "size": 5,
        "held": true,
        "url": "https://files.example/drives/d-1/files/2cf2?X-Amz-Signature=feedface",
        "expires_at": "2026-12-01T10:15:00Z"
    }));
    assert!(takes("FileDownloadsAnswer", &answer));
}

#[test]
fn a_downloads_answer_of_a_file_not_held() {
    let answer = downloads_answer(json!({"fingerprint": HELLO, "size": 5, "held": false}));
    assert!(takes("FileDownloadsAnswer", &answer));
}

#[test]
fn a_downloads_answer_with_headers() {
    let answer = downloads_answer(json!({
        "fingerprint": HELLO,
        "size": 5,
        "held": true,
        "url": "https://files.example/drives/d-1/files/2cf2?X-Amz-Signature=feedface",
        "headers": {"content-length": "5"},
        "expires_at": "2026-12-01T10:15:00Z"
    }));
    assert!(!takes("FileDownloadsAnswer", &answer));
}

#[test]
fn download_requests_of_another_form() {
    let upper = HELLO.replace("cf", "CF");
    let refused = [
        ("no file", Vec::new()),
        ("65 files", vec![file(HELLO, 5); 65]),
        ("a fingerprint in upper case", vec![file(&upper, 5)]),
        ("a size of -1", vec![file(HELLO, -1)]),
        (
            "a size of 9007199254740992",
            vec![file(HELLO, 9_007_199_254_740_992)],
        ),
    ];
    for (case, files) in refused {
        assert!(
            !takes("FileDownloadsRequest", &downloads_request(files)),
            "{case}"
        );
    }
    assert!(takes(
        "FileDownloadsRequest",
        &downloads_request(vec![file(HELLO, 5); 64])
    ));
}

#[test]
fn the_refusals_of_a_token_and_of_a_removed_host() {
    for refused in ["token", "removed"] {
        let refusal = json!({"refused": refused, "words": "Refused."});
        assert!(takes("Refusal", &refusal), "{refused}");
    }
}

#[test]
fn the_refusals_of_a_follows_read() {
    for refused in ["follow", "repository", "unreachable", "behind"] {
        let refusal = json!({"refused": refused, "words": "Refused."});
        assert!(takes("Refusal", &refusal), "{refused}");
    }
}

#[test]
fn the_refusals_of_a_drive_and_of_an_issuer() {
    for refused in ["drive", "issuer"] {
        let refusal = json!({"refused": refused, "words": "Refused."});
        assert!(takes("Refusal", &refusal), "{refused}");
    }
}

/// The published schema's first example of `body` at the version that the
/// crate writes, its repository `example/app`.
fn published(body: &str) -> Value {
    let schema = schema();
    let version = schema
        .versions
        .iter()
        .find(|version| version.number == VERSION)
        .unwrap();
    let file = version
        .events
        .iter()
        .find(|file| file.name == body)
        .unwrap_or_else(|| panic!("version {VERSION} holds no body {body}"));
    let mut example = file.schema["examples"][0].clone();
    example["repository"] = json!("example/app");
    example
}

#[test]
fn a_move_with_no_predecessor() {
    let mut answer = published("FollowReleasesAnswer");
    let component = &mut answer["components"][0];
    let first = component["moves"][0].clone();
    assert_eq!(first["predecessor"], Value::Null);
    component["moves"] = json!([first]);
    assert!(takes("FollowReleasesAnswer", &answer));
}

#[test]
fn a_version_with_no_notes_field() {
    let mut answer = published("FollowReleasesAnswer");
    answer["components"][0]["versions"] = json!([answer["components"][0]["versions"][1].clone()]);
    answer["components"][0]["versions"][0]["notes"] = Value::Null;
    assert!(takes("FollowReleasesAnswer", &answer));
    answer["components"][0]["versions"][0]
        .as_object_mut()
        .unwrap()
        .remove("notes");
    assert!(!takes("FollowReleasesAnswer", &answer));
}

#[test]
fn a_follows_id_in_upper_case() {
    let mut request = published("FollowReleasesRequest");
    request["follow"] = json!("3F2B8C1D-5E6A-4B7C-9D8E-0F1A2B3C4D5E");
    assert!(!takes("FollowReleasesRequest", &request));
    request["follow"] = json!("3f2b8c1d-5e6a-4b7c-9d8e-0f1a2b3c4d5e");
    assert!(takes("FollowReleasesRequest", &request));
}

#[test]
fn a_digest_of_another_form() {
    let mut answer = published("FollowReleasesAnswer");
    let head = &mut answer["components"][0]["head"]["digest"];
    let hex = head
        .as_str()
        .unwrap()
        .strip_prefix("sha256:")
        .unwrap()
        .to_string();
    assert_eq!(hex.len(), 64);
    *head = json!(hex);
    assert!(!takes("FollowReleasesAnswer", &answer));
}

#[test]
fn an_answer_with_no_policy_records() {
    let mut answer = published("FollowReleasesAnswer");
    answer
        .as_object_mut()
        .unwrap()
        .remove("policy_records")
        .unwrap();
    assert!(!takes("FollowReleasesAnswer", &answer));
    answer["policy_records"] = json!([]);
    assert!(takes("FollowReleasesAnswer", &answer));
}

#[test]
fn an_attach_code_of_another_form() {
    let answer = |code: Value| json!({"code": code, "lapses_at": "2026-12-18T10:14:30Z"});
    let short = json!("bda1.acct-1.code-1.short");
    assert!(!takes("AttachCodeAnswer", &answer(short)));
    assert!(takes("AttachCodeAnswer", &answer(Value::Null)));
    let whole = json!(attach_code("acct-1"));
    assert!(takes("AttachCodeAnswer", &answer(whole)));
}

#[tokio::test]
async fn the_bodies_of_the_two_sign_in_calls() {
    let worker = Worker::given(|origin| vec![sign_in_answer(origin), attach_code_answer(None)]);
    let origin = Origin::read(&worker.origin).unwrap();
    let (halt, policy) = (Halt::default(), Policy::default());
    let sign_in = ask_sign_in_code(&origin, "studio", &halt, LIMIT, &policy)
        .await
        .unwrap();
    ask_attach_code(&origin, &sign_in, &halt, LIMIT, &policy)
        .await
        .unwrap();
    let requests = worker.requests();
    assert_eq!(requests.len(), 2);
    assert!(takes("SignInCodeRequest", &requests[0].json()));
    assert!(takes("AttachCodeRequest", &requests[1].json()));
}

#[test]
fn the_committed_rust() {
    let rust = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/bodies");
    let outputs = weir_schema::Outputs {
        form: Form::Calls,
        rust: Some(&rust),
        typescript: None,
    };
    let differences = weir_schema::check(&folder(), &outputs).unwrap();
    let named: Vec<String> = differences.iter().map(ToString::to_string).collect();
    assert_eq!(
        named,
        Vec::<String>::new(),
        "`weir schema gen \"$WEIR_PUBLISHED_SCHEMAS/calls/host\" --calls --rust crates/weir-attach/src/bodies` writes it again"
    );
}

/// The Rust of the sync calls' bodies, `src/sync_bodies`, is what weir's
/// generator writes from `calls/sync` of the pinned copy, byte for byte
/// (each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published).
#[test]
fn the_committed_sync_rust() {
    let rust = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/sync_bodies");
    let outputs = weir_schema::Outputs {
        form: Form::Calls,
        rust: Some(&rust),
        typescript: None,
    };
    let differences = weir_schema::check(&sync_folder(), &outputs).unwrap();
    let named: Vec<String> = differences.iter().map(ToString::to_string).collect();
    assert_eq!(
        named,
        Vec::<String>::new(),
        "`weir schema gen \"$WEIR_PUBLISHED_SCHEMAS/calls/sync\" --calls --rust crates/weir-attach/src/sync_bodies` writes it again"
    );
}

/// The version of the sync calls that the crate reads is one that the
/// pinned copy marks stable, and no version of the copy is newer
/// (each-tool-offers-only-schema-versions-the-cloud-speaks).
#[test]
fn the_sync_version_is_stable() {
    let tree = read_schema(&sync_folder()).unwrap();
    let schema = match check_schema(&tree, Form::Calls) {
        Ok(schema) => schema,
        Err(refusals) => panic!("the schema of sync calls is refused: {refusals:#?}"),
    };
    let marks: Vec<(u32, Option<Mark>)> = schema
        .versions
        .iter()
        .map(|version| (version.number, version.mark))
        .collect();
    assert_eq!(crate::sync_bodies::VERSION, 1);
    assert_eq!(marks, [(1, Some(Mark::Stable))]);
    let bodies: Vec<&str> = schema.versions[0]
        .events
        .iter()
        .map(|body| body.name.as_str())
        .collect();
    assert_eq!(
        bodies,
        [
            "ConnectedHostsAnswer",
            "HostFacts",
            "LedgerSnapshot",
            "Refusal",
            "SnapshotAnswer"
        ]
    );
}

#[test]
fn the_published_folder_where_the_variable_names_none() {
    let unset = calls_in(None).unwrap_err();
    assert_eq!(
        unset,
        "WEIR_PUBLISHED_SCHEMAS is not set: weir's shell sets it to the folder of the published schemas at the commit weir pins"
    );
    let scratch = tempfile::tempdir().unwrap();
    let empty = calls_in(Some(scratch.path().into())).unwrap_err();
    assert_eq!(
        empty,
        format!(
            "WEIR_PUBLISHED_SCHEMAS names {}, which holds no calls/host: weir's shell sets it to the folder of the published schemas at the commit weir pins",
            scratch.path().display()
        )
    );
}

#[test]
fn the_version_written_is_stable() {
    let marks: Vec<(u32, Option<Mark>)> = schema()
        .versions
        .iter()
        .map(|version| (version.number, version.mark))
        .collect();
    assert_eq!(VERSION, 7);
    assert!(
        marks.contains(&(VERSION, Some(Mark::Stable))),
        "the pinned copy does not mark version {VERSION} stable: {marks:?}"
    );
    let newer: Vec<u32> = marks
        .iter()
        .map(|(number, _)| *number)
        .filter(|number| *number > VERSION)
        .collect();
    assert_eq!(
        newer,
        Vec::<u32>::new(),
        "the pinned copy holds a version newer than {VERSION}"
    );
}

#[test]
fn the_crates_folder() {
    let mut found = Vec::new();
    let mut folders = vec![PathBuf::from(env!("CARGO_MANIFEST_DIR"))];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let entry = entry.unwrap();
            let name = entry.file_name().to_string_lossy().into_owned();
            if entry.file_type().unwrap().is_dir() {
                if name == "schema" {
                    found.push(entry.path());
                }
                folders.push(entry.path());
            } else if name.ends_with(".schema.json") {
                found.push(entry.path());
            }
        }
    }
    assert!(
        found.is_empty(),
        "the crate holds a copy of a schema: {found:?}"
    );
}
