//! A connection is one of a process of the resident's own user, its lines
//! are JSON objects of a bounded length, and its hello comes in time
//! (store-serving, "Only a process of the resident's own user is
//! answered", "An ask that does not read does nothing", "A connection
//! begins with a hello").

use std::io;
use std::time::Duration;

use serde_json::json;
use tokio::io::AsyncWriteExt;
use tokio::net::UnixStream;
use tokio::time::Instant;

use super::super::runtime;
use super::{about, code_of, Resident, Talk};
use crate::kit::{self, Setup};
use crate::serve::{Connection, Serving, HELLO_WITHIN, LONGEST_LINE, TAKEN_WITHIN};

#[test]
fn a_process_of_the_residents_user() {
    runtime().block_on(async {
        let (stream, other) = UnixStream::pair().unwrap();
        let mut lines = Connection::new(stream).expect("the test's own user");
        let mut caller = Talk::over(other);
        caller.say(json!({"hello": "notes/1.2.0"})).await;
        assert_eq!(lines.next().await, Some(json!({"hello": "notes/1.2.0"})));
        lines.write(&json!({"well": true})).await.unwrap();
        assert_eq!(caller.hear().await, Some(json!({"well": true})));
        drop(caller);
        assert_eq!(lines.next().await, None);
        assert!(lines.write(&json!({})).await.is_err());

        let resident = Resident::new().await;
        assert!(resident
            .stranger()
            .await
            .greet()
            .await
            .get("hello")
            .is_some());
        resident.end().await;
    });
}

#[test]
fn a_process_of_another_user() {
    runtime().block_on(async {
        let (stream, other) = UnixStream::pair().unwrap();
        let user = stream.peer_cred().unwrap().uid();
        let refusal = Connection::of_user(stream, user + 1).expect_err("another user");
        assert_eq!(refusal.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(Talk::over(other).hear().await, None);

        let resident = Resident::made(|mut serving| {
            serving.user += 1;
            serving
        })
        .await;
        assert_eq!(resident.stranger().await.hear().await, None);
        resident.end().await;
    });
}

#[test]
fn a_line_that_is_no_object() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        for line in ["not json", "", "[]", "3", "\"text\"", "{\"op\": "] {
            let mut caller = resident.caller().await;
            caller.send(line).await;
            let refusal = caller.hear().await.expect("a refusal");
            assert_eq!(code_of(&refusal), "unread", "{line}");
            assert_eq!(caller.hear().await, None, "{line}");
        }
        let mut caller = resident.caller().await;
        caller.0.get_mut().write_all(b"\xff\xfe\n").await.unwrap();
        assert_eq!(code_of(&caller.hear().await.unwrap()), "unread");
        assert_eq!(caller.hear().await, None);
        resident.end().await;
    });
}

#[test]
fn a_line_longer_than_the_longest() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        // The longest line itself reads, and is refused for its form alone.
        let mut caller = resident.caller().await;
        let ask = |length: usize| {
            let (start, end) = (r#"{"op":""#, r#""}"#);
            format!(
                "{start}{}{end}",
                "a".repeat(length - start.len() - end.len())
            )
        };
        caller.send(&ask(LONGEST_LINE)).await;
        let refusal = caller.hear().await.expect("a refusal");
        assert!(
            refusal["refused"]["why"].as_str().unwrap().contains("`op`"),
            "{refusal}"
        );

        let (read, mut write) = caller.0.into_inner().into_split();
        let long = ask(LONGEST_LINE + 1);
        let writing = tokio::spawn(async move {
            // The connection ends as the line is read, so its end may not go.
            let _ = write.write_all(long.as_bytes()).await;
            let _ = write.write_all(b"\n").await;
            write
        });
        let mut caller = Talk::over(tokio::io::join(read, tokio::io::sink()));
        let refusal = caller.hear().await.expect("a refusal");
        assert_eq!(code_of(&refusal), "unread");
        assert!(
            refusal["refused"]["why"]
                .as_str()
                .unwrap()
                .contains(&LONGEST_LINE.to_string()),
            "{refusal}"
        );
        assert_eq!(caller.hear().await, None);
        writing.await.unwrap();
        resident.end().await;
    });
}

#[test]
fn no_hello() {
    kit::run(Setup::default(), |kit| async move {
        let serving = Serving::new(about(), kit.tasks());
        let (own, other) = tokio::io::duplex(1024);
        let start = Instant::now();
        serving
            .converse(Connection::over(own, None), kit.tasks().token())
            .await;
        assert!(start.elapsed() >= HELLO_WITHIN);
        assert!(start.elapsed() < HELLO_WITHIN + Duration::from_secs(1));
        assert_eq!(Talk::over(other).hear().await, None);
    });
}

#[test]
fn a_line_that_the_caller_does_not_take() {
    kit::run(Setup::default(), |_| async move {
        let (own, _other) = tokio::io::duplex(16);
        let mut lines = Connection::over(own, None);
        let start = Instant::now();
        let refusal = lines
            .write(&json!({"text": "longer than the stream holds"}))
            .await
            .expect_err("nobody reads");
        assert_eq!(refusal.kind(), io::ErrorKind::TimedOut);
        assert!(start.elapsed() >= TAKEN_WITHIN);
        assert_eq!(lines.next().await, None);
    });
}
