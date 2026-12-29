//! The words of the cloud's heads, which the caller gives
//! (weir-attach-takes-the-calls-words-the-path-and-the-machine-from-its-caller,
//! weirs-test-code-names-no-tool-either), and the read of the cloud's
//! tree-head key at its origin.

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use weir_bounded::Halt;
use weir_tree::{HeadKey, HeadKeys};

use super::calls::LIMIT;
use super::worker::{Answer, Worker};
use crate::head_key::tree_head_keys_within;
use crate::policy::Policy;
use crate::{CallError, Failure, HeadWords, Origin};

/// The words of the tests' heads.
pub(crate) fn words() -> HeadWords {
    HeadWords::new("example.dev", "example").unwrap()
}

#[test]
fn the_words_of_the_tests() {
    let words = words();
    assert_eq!(words.domain(), "example.dev");
    assert_eq!(words.word(), "example");
    assert_eq!(
        words.origin("Ledger", "ledger_acct-1"),
        "example.dev/Ledger/ledger_acct-1"
    );
    assert_eq!(words.key_path(), "/.well-known/example/tree-head-key");
}

#[test]
fn a_word_of_no_form() {
    for (domain, word, named) in [
        ("example.dev/x", "example", "`example.dev/x` is no domain"),
        ("example+dev", "example", "`example+dev` is no domain"),
        ("example dev", "example", "`example dev` is no domain"),
        ("example\ndev", "example", "`example\\ndev` is no domain"),
        ("", "example", "`` is no domain"),
        ("example.dev", "Example", "`Example` is no word"),
        ("example.dev", "1example", "`1example` is no word"),
        ("example.dev", "ex_ample", "`ex_ample` is no word"),
        ("example.dev", "", "`` is no word"),
    ] {
        let error = HeadWords::new(domain, word).unwrap_err();
        assert!(matches!(error, CallError::Given(_)), "{error:?}");
        let words = error.to_string();
        assert!(words.starts_with(named), "{domain} {word}: {words}");
    }
    assert!(HeadWords::new("example.dev", "ex-ample-2").is_ok());
}

/// The served line of the cloud's local stage's vector key.
const LINE: &str = "AX8jjWR1nVV/kJTZiZ+he/POZnBVf/C63yeHFy4zT9Pi";

/// A 200 answer of `kind` with `body`.
fn served(kind: &str, body: &str) -> Answer {
    Answer::Raw(
        200,
        vec![("content-type".into(), kind.into())],
        body.as_bytes().to_vec(),
    )
}

/// Reads the key from `worker` with the tests' words, under the family's
/// policy and `halt`.
async fn read_with(worker: &Worker, halt: &Halt) -> Result<HeadKeys, CallError> {
    let origin = Origin::read(&worker.origin).unwrap();
    tree_head_keys_within(&origin, &words(), halt, LIMIT, &Policy::default()).await
}

/// Reads the key from `worker` with the tests' words, under the family's
/// policy.
async fn read(worker: &Worker) -> Result<HeadKeys, CallError> {
    read_with(worker, &Halt::default()).await
}

#[tokio::test]
async fn the_key_served() {
    let worker = Worker::start(vec![served("text/plain", &format!("{LINE}\n"))]);
    let key = read(&worker).await.unwrap();
    assert_eq!(key, HeadKeys::served(LINE).unwrap());
    let requests = worker.requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method, "GET");
    assert_eq!(requests[0].path, "/.well-known/example/tree-head-key");
    assert_eq!(requests[0].header("authorization"), None);
    // The line with no newline, and a type with its charset, read alike.
    let worker = Worker::start(vec![served("text/plain; charset=utf-8", LINE)]);
    assert_eq!(read(&worker).await.unwrap(), key);
}

#[tokio::test]
async fn a_key_served_as_json() {
    let worker = Worker::start(vec![served("application/json", &format!("\"{LINE}\""))]);
    let error = read(&worker).await.unwrap_err();
    assert!(
        matches!(error.failure(), Some(Failure::Unreadable(_))),
        "{error:?}"
    );
    let words = error.to_string();
    assert!(words.contains("the read of the tree-head key"), "{words}");
    assert!(words.contains("application/json"), "{words}");
    assert_eq!(worker.requests().len(), 1);
}

/// The served line of the key of the seed `seed`, 32 times one byte.
fn line_of(seed: u8) -> String {
    let key = ed25519_dalek::SigningKey::from_bytes(&[seed; 32]).verifying_key();
    STANDARD.encode([&[1u8][..], key.as_bytes()].concat())
}

#[tokio::test]
async fn two_keys_served() {
    let (current, earlier) = (line_of(9), line_of(7));
    let worker = Worker::start(vec![served(
        "text/plain",
        &format!("{current}\n{earlier}\n"),
    )]);
    let keys = read(&worker).await.unwrap();
    let of = |line: &str| HeadKey::served(line).unwrap();
    assert_eq!(keys.keys(), [of(&current), of(&earlier)]);
    assert_eq!(keys.current(), of(&current));
}

#[tokio::test]
async fn a_line_that_does_not_read() {
    for body in [
        format!("{LINE}\nno key\n"),
        format!("{LINE}\n\n"),
        format!("{LINE}\n\n{}\n", line_of(7)),
    ] {
        let worker = Worker::start(vec![served("text/plain", &body)]);
        let error = read(&worker).await.unwrap_err();
        assert!(
            matches!(error.failure(), Some(Failure::Unreadable(_))),
            "{error:?}"
        );
        assert!(error.to_string().contains("its line 2: "), "{error}");
        assert_eq!(worker.requests().len(), 1);
    }
}

#[tokio::test]
async fn a_key_of_31_bytes() {
    let short = STANDARD.encode([&[1u8][..], &[7; 31]].concat());
    let worker = Worker::start(vec![served("text/plain", &format!("{short}\n"))]);
    let error = read(&worker).await.unwrap_err();
    assert!(
        matches!(error.failure(), Some(Failure::Unreadable(_))),
        "{error:?}"
    );
    let words = error.to_string();
    assert!(words.contains("a key of 31 bytes"), "{words}");
}

#[tokio::test]
async fn no_key_at_the_address() {
    let worker = Worker::start(vec![Answer::Raw(404, Vec::new(), Vec::new())]);
    let error = read(&worker).await.unwrap_err();
    let words = error.to_string();
    assert!(words.contains("the read of the tree-head key"), "{words}");
    assert!(words.contains("404"), "{words}");
    assert!(!error.is_tried_again(), "{error:?}");
    assert_eq!(worker.requests().len(), 1, "the read was tried again");
}

#[tokio::test]
async fn a_halted_read_of_the_key() {
    let worker = Worker::start(vec![Answer::Silent]);
    let halt = Halt::default();
    halt.halt();
    let error = read_with(&worker, &halt).await.unwrap_err();
    assert_eq!(error.failure(), Some(&Failure::Halted));
    assert_eq!(
        error.to_string(),
        weir_bounded::halted("the read of the tree-head key", &worker.origin)
    );
    std::thread::sleep(std::time::Duration::from_millis(100));
    assert_eq!(worker.connections(), 0, "a connection reached the cloud");
}
