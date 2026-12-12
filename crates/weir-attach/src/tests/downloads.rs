//! An ask for downloads posts a store's files on its sync token, its body
//! of its schema, and weir reads the answer as each file asked, in the
//! order asked, fetching no file's bytes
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
use crate::downloads::file_downloads_within;
use crate::policy::Policy;
use crate::{
    write_attachment, CallError, Failure, FileDownload, FileDownloads, Origin, StoreFile, SyncToken,
};

/// The fingerprint of the five bytes `hello`.
const HELLO: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";

/// The fingerprint of no bytes.
const EMPTY: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

/// The end of the tests' sync token and of each download's URL.
const ENDS: &str = "2026-12-01T10:15:00Z";

/// A download's URL, presigned.
const URL: &str = "https://files.example/drives/d-1/files/2cf2?X-Amz-Signature=feedface";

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

/// The answer's file `fingerprint` of `size` bytes, not held.
fn not_held(fingerprint: &str, size: u64) -> Value {
    json!({"fingerprint": fingerprint, "size": size, "held": false})
}

/// The answer's file `hello`, held, with its download at `url`.
fn held(url: &str) -> Value {
    json!({
        "fingerprint": HELLO,
        "size": 5,
        "held": true,
        "url": url,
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

/// Asks `worker` for the downloads of `files` on `token`, under the
/// family's policy.
async fn ask_on(
    worker: &Worker,
    token: &SyncToken,
    files: &[StoreFile],
) -> Result<FileDownloads, CallError> {
    let host = host(worker);
    file_downloads_within(
        &host.path,
        token,
        files,
        &Halt::default(),
        LIMIT,
        &Policy::default(),
    )
    .await
}

/// Asks `worker` for the downloads of `files` on [`token`], under the
/// family's policy.
async fn ask(worker: &Worker, files: &[StoreFile]) -> Result<FileDownloads, CallError> {
    ask_on(worker, &token(), files).await
}

#[tokio::test]
async fn an_ask_for_two_downloads() {
    let worker = Worker::start(vec![answer(vec![not_held(HELLO, 5), not_held(EMPTY, 0)])]);
    let downloads = ask(&worker, &[hello(), empty()]).await.unwrap();
    assert_eq!(downloads.store(), "test_atlas");
    let requests = worker.requests();
    assert_eq!(requests.len(), 1);
    let request = &requests[0];
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, "/host/v1/file-downloads");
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
async fn downloads_asked_for_a_host_that_is_not_attached() {
    let worker = Worker::start(vec![answer(vec![not_held(HELLO, 5)])]);
    let scratch = tempfile::tempdir().unwrap();
    let path = scratch.path().join("host.toml");
    let error = file_downloads_within(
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
async fn a_file_given_for_download() {
    let worker = Worker::start(vec![answer(vec![held(URL)])]);
    let downloads = ask(&worker, &[hello()]).await.unwrap();
    let [FileDownload::Download(download)] = downloads.files() else {
        panic!("the file is not given for download: {downloads:?}");
    };
    assert_eq!(download.file(), &hello());
    assert_eq!(download.url(), URL);
    assert_eq!(download.ends(), ends());
}

#[tokio::test]
async fn a_file_not_held_for_download() {
    let worker = Worker::start(vec![answer(vec![not_held(HELLO, 5)])]);
    let downloads = ask(&worker, &[hello()]).await.unwrap();
    assert_eq!(downloads.files(), [FileDownload::NotHeld(hello())]);
    assert_eq!(downloads.files()[0].file(), &hello());
}

#[tokio::test]
async fn the_body_of_an_ask_for_downloads() {
    let worker = Worker::start(vec![answer(vec![not_held(HELLO, 5), not_held(EMPTY, 0)])]);
    ask(&worker, &[hello(), empty()]).await.unwrap();
    let body = worker.requests()[0].json();
    assert_eq!(check(Body::FileDownloadsRequest, &body), Ok(()), "{body}");
}

#[tokio::test]
async fn a_downloads_answer_of_another_form() {
    let worker = Worker::start(vec![answer(vec![json!({"fingerprint": HELLO, "size": 5})])]);
    let error = ask(&worker, &[hello()]).await.unwrap_err();
    assert!(
        matches!(error.failure(), Some(Failure::Unreadable(_))),
        "{error:?}"
    );
    let words = error.to_string();
    assert!(words.contains("the file downloads call"), "{words}");
}

#[tokio::test]
async fn the_asks_for_downloads_refused() {
    let upper = HELLO.replace("cf", "CF");
    let past = u64::try_from(i64::MAX).unwrap() + 1;
    let beyond = 9_007_199_254_740_992_u64;
    let cases: [(&str, Vec<StoreFile>, Vec<String>); 5] = [
        ("no file", Vec::new(), Vec::new()),
        (
            "Too many downloads asked",
            vec![hello(); 65],
            vec![HELLO.to_string(), "65".to_string()],
        ),
        (
            "A download's fingerprint in upper case asked",
            vec![StoreFile::new(&upper, 5)],
            vec![upper.clone(), "CF".to_string()],
        ),
        (
            "a size past what JavaScript holds",
            vec![StoreFile::new(HELLO, beyond)],
            vec![HELLO.to_string(), beyond.to_string()],
        ),
        (
            "a size past the version's integer",
            vec![StoreFile::new(HELLO, past)],
            vec![HELLO.to_string(), past.to_string()],
        ),
    ];
    for (case, files, values) in cases {
        let worker = Worker::start(vec![answer(vec![not_held(HELLO, 5)])]);
        let error = ask(&worker, &files).await.unwrap_err();
        assert!(matches!(error, CallError::Given(_)), "{case}: {error:?}");
        let words = format!("{error}\n{error:?}");
        assert!(
            words.contains("the file downloads call's body"),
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
async fn the_downloads_answers_refused() {
    let without = |field: &str| {
        let mut file = held(URL);
        file.as_object_mut().unwrap().remove(field);
        file
    };
    let mut not_held_with_url = not_held(HELLO, 5);
    not_held_with_url["url"] = json!(URL);
    let mut not_rfc_3339 = held(URL);
    not_rfc_3339["expires_at"] = json!("soon");
    let cases: [(&str, Vec<StoreFile>, Value, &str); 8] = [
        (
            "another store",
            vec![hello()],
            json!({"store": "test_boreas", "files": [not_held(HELLO, 5)]}),
            "downloads for the store test_boreas",
        ),
        (
            "another count of files",
            vec![hello(), empty()],
            json!({"store": "test_atlas", "files": [not_held(HELLO, 5)]}),
            "it answers 1 file, and the ask was for 2 files",
        ),
        (
            "Downloads answered in another order",
            vec![hello(), empty()],
            json!({"store": "test_atlas", "files": [not_held(EMPTY, 0), not_held(HELLO, 5)]}),
            "its file at /files/0 is e3b0",
        ),
        (
            "a file of another size",
            vec![hello()],
            json!({"store": "test_atlas", "files": [not_held(HELLO, 6)]}),
            "of 6 bytes, and the ask's file there is",
        ),
        (
            "A held file with no URL",
            vec![hello()],
            json!({"store": "test_atlas", "files": [without("url")]}),
            "is held and has no URL",
        ),
        (
            "a held file with no end",
            vec![hello()],
            json!({"store": "test_atlas", "files": [without("expires_at")]}),
            "is held and has no end",
        ),
        (
            "a file not held with a URL",
            vec![hello()],
            json!({"store": "test_atlas", "files": [not_held_with_url]}),
            "is not held and carries a URL",
        ),
        (
            "an end not in RFC 3339",
            vec![hello()],
            json!({"store": "test_atlas", "files": [not_rfc_3339]}),
            "`soon`, is not in RFC 3339",
        ),
    ];
    for (case, files, body, names) in cases {
        assert_eq!(check(Body::FileDownloadsAnswer, &body), Ok(()), "{case}");
        let worker = Worker::start(vec![Answer::Json(200, body)]);
        let error = ask(&worker, &files).await.unwrap_err();
        assert!(
            matches!(error.failure(), Some(Failure::Unreadable(_))),
            "{case}: {error:?}"
        );
        let words = error.to_string();
        for part in ["the file downloads call", names] {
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
async fn a_download_given_and_not_fetched() {
    let files = Worker::start(Vec::new());
    let url = format!(
        "{}/drives/d-1/files/{HELLO}?X-Amz-Signature=feedface",
        files.origin
    );
    let worker = Worker::start(vec![answer(vec![held(&url)])]);
    let downloads = ask(&worker, &[hello()]).await.unwrap();
    let [FileDownload::Download(download)] = downloads.files() else {
        panic!("the file is not given for download: {downloads:?}");
    };
    assert_eq!(download.url(), url);
    std::thread::sleep(std::time::Duration::from_millis(100));
    assert_eq!(
        files.connections(),
        0,
        "a connection reached the download's server"
    );
}

#[tokio::test]
async fn a_downloads_answers_debug_form() {
    let worker = Worker::start(vec![answer(vec![held(URL)])]);
    let downloads = ask(&worker, &[hello()]).await.unwrap();
    let debug = format!("{downloads:?} {:?}", downloads.files());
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
async fn a_refused_download_asks_error() {
    let worker = Worker::start(vec![Answer::Json(
        401,
        json!({"refused": "token", "words": "The sync token was not taken."}),
    )]);
    let error = ask_on(
        &worker,
        &SyncToken::new("bds1.secret", "test_atlas", ends()),
        &[hello()],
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
