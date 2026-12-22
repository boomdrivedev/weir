//! The tool's limit holds its children: a start beyond it waits for a
//! child to end, inside the call's own limit (resident-children).

use std::future::{poll_fn, Future};
use std::io::ErrorKind;
use std::pin::pin;
use std::process::{Command, Stdio};
use std::task::Poll;
use std::time::Duration;

use tokio::io::AsyncWriteExt;
use weir_resident::children::{Call, Child, Children, Stopped};
use weir_resident::kit::{self, Setup};

use crate::support::{line, lines, sh};

#[test]
fn a_third_child_waits_for_one_of_two_to_end() {
    let setup = Setup {
        children: 2,
        ..Setup::default()
    };
    kit::run(setup, |kit| async move {
        let children = kit.children().await;
        let reader = || {
            let mut call = sh("reader", "read word; echo \"$word\"");
            call.command_mut().stdin(Stdio::piped());
            call
        };
        let mut first = children.start(reader()).await.unwrap();
        let mut second = children.start(reader()).await.unwrap();
        let mut third = pin!(children.start(reader()));
        let waits = poll_fn(|cx| Poll::Ready(third.as_mut().poll(cx).is_pending())).await;
        assert!(waits, "a third child started under a limit of two");
        let mut word = first.stdin().unwrap();
        word.write_all(b"milk\n").await.unwrap();
        drop(word);
        assert_eq!(first.wait().await.unwrap().status.code(), Some(0));
        let mut third = third.await.unwrap();
        for child in [&mut second, &mut third] {
            let mut word = child.stdin().unwrap();
            word.write_all(b"bread\n").await.unwrap();
            drop(word);
            assert_eq!(child.wait().await.unwrap().status.code(), Some(0));
        }
    });
}

/// The setup of a tool with a limit of one child.
fn one() -> Setup {
    Setup {
        children: 1,
        ..Setup::default()
    }
}

/// A child that takes the one place, begun, and runs until it is ended.
async fn holder(children: &Children) -> Child {
    let mut child = children
        .start(sh("holder", "echo ready; exec sleep 600"))
        .await
        .unwrap();
    assert_eq!(line(&mut lines(&mut child)).await, "ready");
    child
}

#[test]
fn a_start_that_finds_no_place_within_its_limit() {
    kit::run(one(), |kit| async move {
        let children = kit.children().await;
        let mut first = holder(&children).await;
        let ran = kit.state().join("ran");
        let mut touch = Command::new("touch");
        touch.arg(&ran);
        let call = Call::new("second", touch, Duration::from_secs(5));
        let mut second = pin!(children.start(call));
        let waits = poll_fn(|cx| Poll::Ready(second.as_mut().poll(cx).is_pending())).await;
        assert!(waits, "a second child started under a limit of one");
        tokio::time::advance(Duration::from_secs(5)).await;
        let refused = second.await.expect_err("the start fails at its limit");
        assert_eq!(refused.kind(), ErrorKind::TimedOut);
        let words = refused.to_string();
        assert!(words.contains("`second`"), "{words}");
        assert!(words.contains("5s"), "{words}");
        assert_eq!(*children.count().borrow(), 1);
        assert!(!ran.exists(), "the second child's program ran");
        first.end().await.unwrap();
    });
}

#[test]
fn a_wait_for_a_place_counts_inside_the_limit() {
    kit::run(one(), |kit| async move {
        let children = kit.children().await;
        let mut first = holder(&children).await;
        let mut sleep = Command::new("sleep");
        sleep.arg("600");
        let call = Call::new("second", sleep, Duration::from_secs(5));
        let mut second = pin!(children.start(call));
        let waits = poll_fn(|cx| Poll::Ready(second.as_mut().poll(cx).is_pending())).await;
        assert!(waits, "a second child started under a limit of one");
        tokio::time::advance(Duration::from_secs(3)).await;
        first.end().await.unwrap();
        let mut second = second.await.unwrap();
        tokio::time::advance(Duration::from_secs(2)).await;
        let exit = second.wait().await.unwrap();
        assert_eq!(exit.stopped, Some(Stopped::AtLimit));
        assert_eq!(kit.clock().elapsed(), Duration::from_secs(5));
    });
}
