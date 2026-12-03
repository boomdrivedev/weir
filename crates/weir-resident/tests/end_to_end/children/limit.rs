//! The tool's limit holds its children: a start beyond it waits for a
//! child to end (resident-children).

use std::future::{poll_fn, Future};
use std::pin::pin;
use std::process::Stdio;
use std::task::Poll;

use tokio::io::AsyncWriteExt;
use weir_resident::kit::{self, Setup};

use crate::support::sh;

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
