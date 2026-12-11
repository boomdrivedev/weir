//! An ask for uploads posts a store's files on its sync token, its body of
//! its schema, and weir reads the answer as each file asked, in the order
//! asked, sending no file's bytes
//! (files-go-to-r2-by-presigned-url-and-logs-stay-on-the-host,
//! each-schema-the-cloud-reads-is-defined-in-the-cloud-and-published,
//! no-record-of-weirs-holds-a-secret).

use std::path::PathBuf;

use serde_json::{json, Value};
use time::format_description::well_known::Rfc3339;
use time::OffsetDateTime;
use weir_bounded::Halt;

use super::attachment::attached;
use super::calls::LIMIT;
use super::worker::{Answer, Worker};
use crate::bodies::{check, Body};
use crate::policy::Policy;
use crate::uploads::file_uploads_within;
use crate::{
    write_attachment, CallError, Failure, FileUpload, FileUploads, Origin, StoreFile, SyncToken,
};

/// The fingerprint of the five bytes `hello`.
const HELLO: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";

/// The fingerprint of no bytes.
const EMPTY: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

/// The SHA-256 of `hello` in base64, as its upload's header sends it.
const CHECKSUM: &str = "LPJNul+wow4m6DsqxbninhsWHlwfp0JecwQzYpOLmCQ=";

/// The end of the tests' sync token and of each upload's URL.
const ENDS: &str = "2026-12-01T10:15:00Z";

/// The sync token `bds1.abc` of the store `test_atlas`.
fn token() -> SyncToken {
    SyncToken::new("bds1.abc", "test_atlas", ends())
}

/// [`ENDS`] as a time.
fn ends() -> OffsetDateTime {
    OffsetDateTime::parse(ENDS, &Rfc3339).unwrap()
}

/// The file `hello`, of five bytes.
fn hello() -> StoreFile {
    StoreFile::new(HELLO, 5)
}

/// The empty file.
fn empty() -> StoreFile {
    StoreFile::new(EMPTY, 0)
}

/// The answer's file `fingerprint` of `size` bytes, held.
fn held(fingerprint: &str, size: u64) -> Value {
    json!({"fingerprint": fingerprint, "size": size, "held": true})
}

/// The answer's file `hello`, not held, with its upload at `url`.
fn not_held(url: &str) -> Value {
    json!({
        "fingerprint": HELLO,
        "size": 5,
        "held": false,
        "url": url,
        "headers": {"content-length": "5", "x-amz-checksum-sha256": CHECKSUM},
        "expires_at": ENDS
    })
}

/// A 200 answer of `files` for the store `test_atlas`.
fn answer(files: Vec<Value>) -> Answer {
    Answer::Json(200, json!({"store": "test_atlas", "files": files}))
}

/// A host attached to the cloud at `worker`'s origin, its `host.toml` in a
/// scratch folder. No key is stored for it: the ask reads none.
struct Host {
    _scratch: tempfile::TempDir,
    path: PathBuf,
}

fn host(worker: &Worker) -> Host {
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("host.toml");
    let mut attachment = attached();
    attachment.cloud_origin = Origin::read(&worker.origin).unwrap();
    write_attachment(&path, &attachment).unwrap();
    Host {
        _scratch: scratch,
        path,
    }
}

/// Asks `worker` for the uploads of `files` on [`token`], under the
/// family's policy.
async fn ask(worker: &Worker, files: &[StoreFile]) -> Result<FileUploads, CallError> {
    let host = host(worker);
    file_uploads_within(
        &host.path,
        &token(),
        files,
        &Halt::default(),
        LIMIT,
        &Policy::default(),
    )
    .await
}

#[tokio::test]
async fn an_ask_for_two_files() {
    let worker = Worker::start(vec![answer(vec![held(HELLO, 5), held(EMPTY, 0)])]);
    let uploads = ask(&worker, &[hello(), empty()]).await.unwrap();
    assert_eq!(uploads.store(), "test_atlas");
    let requests = worker.requests();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, "/host/v1/file-uploads");
    assert_eq!(request.header("authorization"), Some("Bearer bds1.abc"));
    assert_eq!(
        request.json(),
        json!({
            "store": "test_atlas",
            "files": [
                {"fingerprint": HELLO, "size": 5},
                {"fingerprint": EMPTY, "size": 0}
            ]
        })
    );
}

#[tokio::test]
async fn uploads_asked_for_a_host_that_is_not_attached() {
    let worker = Worker::start(vec![answer(vec![held(HELLO, 5)])]);
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("host.toml");
    let error = file_uploads_within(
        &path,
        &token(),
        &[hello()],
        &Halt::default(),
        LIMIT,
        &Policy::default(),
    )
    .await
    .unwrap_err();
    assert!(matches!(error, CallError::NotAttached(_)), "{error:?}");
    assert!(error.to_string().contains("not attached"), "{error}");
    std::thread::sleep(std::time::Duration::from_millis(50));
    assert_eq!(worker.connections(), 0, "a connection reached the Worker");
}

#[tokio::test]
async fn a_file_not_held() {
    let url = "https://files.example/drives/d-1/files/2cf2?X-Amz-Signature=feedface";
    let worker = Worker::start(vec![answer(vec![not_held(url)])]);
    let uploads = ask(&worker, &[hello()]).await.unwrap();
    let [FileUpload::Upload(upload)] = uploads.files() else {
        panic!("the file is not given as not held: {uploads:?}");
    };
    assert_eq!(upload.file(), &hello());
    assert_eq!(upload.url(), url);
    assert_eq!(
        upload.headers(),
        [("content-length", "5"), ("x-amz-checksum-sha256", CHECKSUM)]
    );
    assert_eq!(upload.ends(), ends());
}

#[tokio::test]
async fn a_file_held() {
    let worker = Worker::start(vec![answer(vec![held(HELLO, 5)])]);
    let uploads = ask(&worker, &[hello()]).await.unwrap();
    assert_eq!(uploads.files(), [FileUpload::Held(hello())]);
}

#[tokio::test]
async fn the_body_of_an_ask_for_uploads() {
    let worker = Worker::start(vec![answer(vec![held(HELLO, 5), held(EMPTY, 0)])]);
    ask(&worker, &[hello(), empty()]).await.unwrap();
    let body = worker.requests()[0].json();
    assert_eq!(check(Body::FileUploadsRequest, &body), Ok(()), "{body}");
}

#[tokio::test]
async fn an_uploads_answer_of_another_form() {
    let worker = Worker::start(vec![answer(vec![json!({"fingerprint": HELLO, "size": 5})])]);
    let error = ask(&worker, &[hello()]).await.unwrap_err();
    assert!(
        matches!(error.failure(), Some(Failure::Unreadable(_))),
        "{error:?}"
    );
    let words = error.to_string();
    assert!(words.contains("the file uploads call"), "{words}");
}

#[tokio::test]
async fn the_asks_for_uploads_refused() {
    let upper = HELLO.replace("cf", "CF");
    let past = u64::try_from(i64::MAX).unwrap() + 1;
    let beyond = 9_007_199_254_740_992_u64;
    let cases: [(&str, Vec<StoreFile>, Vec<String>); 5] = [
        ("no file", Vec::new(), Vec::new()),
        (
            "Too many files asked",
            vec![hello(); 65],
            vec![HELLO.to_string(), "65".to_string()],
        ),
        (
            "A fingerprint in upper case asked",
            vec![StoreFile::new(&upper, 5)],
            vec![upper.clone(), "CF".to_string()],
        ),
        (
            "a size past the version's integer",
            vec![StoreFile::new(HELLO, past)],
            vec![HELLO.to_string(), past.to_string()],
        ),
        (
            "A size past what JavaScript holds asked",
            vec![StoreFile::new(HELLO, beyond)],
            vec![HELLO.to_string(), beyond.to_string()],
        ),
    ];
    for (case, files, values) in cases {
        let worker = Worker::start(vec![answer(vec![held(HELLO, 5)])]);
        let error = ask(&worker, &files).await.unwrap_err();
        assert!(matches!(error, CallError::Given(_)), "{case}: {error:?}");
        let words = format!("{error}\n{error:?}");
        assert!(
            words.contains("the file uploads call's body"),
            "{case}: {words}"
        );
        for value in values
            .iter()
            .map(String::as_str)
            .chain(["test_atlas", "bds1.abc"])
        {
            assert!(!words.contains(value), "{case}: {words} holds {value}");
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
        assert_eq!(
            worker.connections(),
            0,
            "{case}: a connection reached the Worker"
        );
    }
}

#[tokio::test]
async fn the_uploads_answers_refused() {
    let url = "https://files.example/drives/d-1/files/2cf2?X-Amz-Signature=feedface";
    let without = |field: &str| {
        let mut file = not_held(url);
        file.as_object_mut().unwrap().remove(field);
        file
    };
    let mut held_with_url = held(HELLO, 5);
    held_with_url["url"] = json!(url);
    let mut not_rfc_3339 = not_held(url);
    not_rfc_3339["expires_at"] = json!("soon");
    let cases: [(&str, Vec<StoreFile>, Value, &str); 9] = [
        (
            "another store",
            vec![hello()],
            json!({"store": "test_boreas", "files": [held(HELLO, 5)]}),
            "the store test_boreas",
        ),
        (
            "another count of files",
            vec![hello(), empty()],
            json!({"store": "test_atlas", "files": [held(HELLO, 5)]}),
            "it answers 1 file, and the ask was for 2 files",
        ),
        (
            "Files answered in another order",
            vec![hello(), empty()],
            json!({"store": "test_atlas", "files": [held(EMPTY, 0), held(HELLO, 5)]}),
            "its file at /files/0 is e3b0",
        ),
        (
            "a file of another size",
            vec![hello()],
            json!({"store": "test_atlas", "files": [held(HELLO, 6)]}),
            "of 6 bytes, and the ask's file there is",
        ),
        (
            "A file not held with no URL",
            vec![hello()],
            json!({"store": "test_atlas", "files": [without("url")]}),
            "is not held and has no URL",
        ),
        (
            "a file not held with no headers",
            vec![hello()],
            json!({"store": "test_atlas", "files": [without("headers")]}),
            "is not held and has no headers",
        ),
        (
            "a file not held with no end",
            vec![hello()],
            json!({"store": "test_atlas", "files": [without("expires_at")]}),
            "is not held and has no end",
        ),
        (
            "a file held with a URL",
            vec![hello()],
            json!({"store": "test_atlas", "files": [held_with_url]}),
            "is held and carries a URL",
        ),
        (
            "an end not in RFC 3339",
            vec![hello()],
            json!({"store": "test_atlas", "files": [not_rfc_3339]}),
            "`soon`, is not in RFC 3339",
        ),
    ];
    for (case, files, body, names) in cases {
        assert_eq!(check(Body::FileUploadsAnswer, &body), Ok(()), "{case}");
        let worker = Worker::start(vec![Answer::Json(200, body)]);
        let error = ask(&worker, &files).await.unwrap_err();
        assert!(
            matches!(error.failure(), Some(Failure::Unreadable(_))),
            "{case}: {error:?}"
        );
        let words = error.to_string();
        for part in ["the file uploads call", names] {
            assert!(words.contains(part), "{case}: {words} names no {part}");
        }
        assert!(!words.contains("feedface"), "{case}: {words}");
        std::thread::sleep(std::time::Duration::from_millis(50));
        assert_eq!(
            worker.requests().len(),
            1,
            "{case}: the call was tried again"
        );
    }
}

#[tokio::test]
async fn an_upload_given_and_not_made() {
    let files = Worker::start(Vec::new());
    let url = format!(
        "{}/drives/d-1/files/{HELLO}?X-Amz-Signature=feedface",
        files.origin
    );
    let worker = Worker::start(vec![answer(vec![not_held(&url)])]);
    let uploads = ask(&worker, &[hello()]).await.unwrap();
    let [FileUpload::Upload(upload)] = uploads.files() else {
        panic!("the file is not given as not held: {uploads:?}");
    };
    assert_eq!(upload.url(), url);
    std::thread::sleep(std::time::Duration::from_millis(100));
    assert_eq!(
        files.connections(),
        0,
        "a connection reached the upload's server"
    );
}

#[tokio::test]
async fn an_uploads_answers_debug_form() {
    let url = "https://files.example/drives/d-1/files/2cf2?X-Amz-Signature=feedface";
    let worker = Worker::start(vec![answer(vec![not_held(url)])]);
    let uploads = ask(&worker, &[hello()]).await.unwrap();
    let debug = format!("{uploads:?} {:?}", uploads.files());
    for part in [HELLO, "test_atlas", "2026-12-01 10:15:00"] {
        assert!(debug.contains(part), "{debug} shows no {part}");
    }
    for part in [
        "feedface",
        "X-Amz-Signature",
        "files.example",
        "https",
        "/drives/",
    ] {
        assert!(!debug.contains(part), "{debug} shows {part}");
    }
}

#[tokio::test]
async fn a_refused_asks_error() {
    let worker = Worker::start(vec![Answer::Json(
        401,
        json!({"refused": "token", "words": "The sync token was not taken."}),
    )]);
    let host = host(&worker);
    let error = file_uploads_within(
        &host.path,
        &SyncToken::new("bds1.secret", "test_atlas", ends()),
        &[hello()],
        &Halt::default(),
        LIMIT,
        &Policy::default(),
    )
    .await
    .unwrap_err();
    assert_eq!(
        worker.requests()[0].header("authorization"),
        Some("Bearer bds1.secret")
    );
    let words = format!("{error}\n{error:?}");
    assert!(words.contains("`token`"), "{words}");
    for secret in ["secret", "bds1.", "Bearer"] {
        assert!(!words.contains(secret), "{words} holds {secret}");
    }
}
