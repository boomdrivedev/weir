//! A tool answers its other asks on the socket that weir serves, and has
//! weir answer its asks on a connection of its own (store-serving, "A tool
//! answers its other asks on the same socket").

use serde_json::{json, Value};
use tokio::net::UnixStream;

use super::super::runtime;
use super::{after, code_of, numbered, put, Resident, Talk};
use crate::serve::{Answering, Asks, Caller, Connection, Writer};

/// The tests' tool.
struct Tool;

impl Asks for Tool {
    fn answer<'a>(
        &'a self,
        ask: &'a Value,
        caller: &'a Caller,
        mut lines: Writer<'a>,
    ) -> Answering<'a> {
        Box::pin(async move {
            match ask["ask"].as_str() {
                Some("status") => lines.write(&json!({"document": "well"})).await,
                Some("caller") => {
                    let hello = &caller.hello;
                    let line = json!({
                        "client": hello.client, "version": hello.version, "pid": caller.pid,
                    });
                    lines.write(&line).await
                }
                Some("count") => {
                    for line in 1..=3 {
                        lines.write(&json!({"line": line})).await?;
                    }
                    Ok(())
                }
                _ => panic!("the tool's own ask panics"),
            }
        })
    }
}

#[test]
fn a_tools_own_ask() {
    runtime().block_on(async {
        let resident = Resident::made(|serving| serving.asks(Tool)).await;
        let notes = resident.store("notes").await;
        put(&notes, &["n1"]).await;
        let mut caller = resident.caller().await;
        assert_eq!(
            caller.ask(json!({"ask": "status"})).await,
            json!({"document": "well"})
        );
        caller.say(after("notes_local", 0)).await;
        assert_eq!(caller.events().await.0, numbered(1, &["n1"]));
        // An answer of three lines, and what the tool knows of its caller.
        caller.say(json!({"ask": "count"})).await;
        for line in 1..=3 {
            assert_eq!(caller.hear().await, Some(json!({"line": line})));
        }
        assert_eq!(
            caller.ask(json!({"ask": "caller"})).await,
            json!({"client": "notes", "version": "1.2.0", "pid": std::process::id()})
        );
        resident.end().await;
    });
}

#[test]
fn a_tool_with_no_asks_of_its_own() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let notes = resident.store("notes").await;
        put(&notes, &["n1"]).await;
        let mut caller = resident.caller().await;
        assert_eq!(
            code_of(&caller.ask(json!({"ask": "status"})).await),
            "unread"
        );
        caller.say(after("notes_local", 0)).await;
        assert_eq!(caller.events().await.0, numbered(1, &["n1"]));
        resident.end().await;
    });
}

#[test]
fn a_tools_own_socket() {
    runtime().block_on(async {
        let resident = Resident::new().await;
        let notes = resident.store("notes").await;
        put(&notes, &["n1", "n2"]).await;
        let (own, other) = UnixStream::pair().unwrap();
        let mut lines = Connection::new(own).unwrap();
        let mut theirs = Talk::over(other);
        let mut caller = resident.caller().await;
        for ask in [
            after("notes_local", 0),
            after("other_local", 0),
            json!({"op": "none"}),
        ] {
            theirs.say(ask.clone()).await;
            let read = lines.next().await.unwrap();
            resident.serving.answer(&mut lines, &read).await.unwrap();
            caller.say(ask).await;
            loop {
                let line = caller.hear().await;
                assert_eq!(theirs.hear().await, line);
                if line.unwrap().get("event").is_none() {
                    break;
                }
            }
        }
        resident.end().await;
    });
}

#[test]
fn a_panic_in_a_tools_ask() {
    runtime().block_on(async {
        let resident = Resident::made(|serving| serving.asks(Tool)).await;
        let mut caller = resident.caller().await;
        let mut other = resident.caller().await;
        caller.say(json!({"ask": "panic"})).await;
        assert_eq!(caller.hear().await, None);
        for caller in [&mut other, &mut resident.caller().await] {
            assert_eq!(
                caller.ask(json!({"ask": "status"})).await,
                json!({"document": "well"})
            );
        }
        resident.end().await;
    });
}
